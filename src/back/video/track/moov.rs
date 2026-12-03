// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tracks of an MP4 file, read from its moov box without decoding what
//! cinq does not use
//!
//! mp4-atom refuses a box that holds a box it cannot read, so that decoding
//! the moov box whole refuses a file whose tags are damaged, though video
//! cues play without them.  The boxes inside the moov box are walked by
//! their headers instead, and only the tracks are decoded, except those of
//! sound, whose handler is enough to know that the file holds sound.

use std::{
    collections::BTreeSet,
    io::{Cursor, Read, Seek, SeekFrom},
    iter,
    num::NonZeroU32,
    ops::Range,
};

use mp4_atom::{Atom, Avcc, Codec, FourCC, Hdlr, Header, Mdia, Moov, Mvhd, ReadFrom, Trak};

use crate::back::edit::decoded;

/// Handler of the tracks that hold sound
const SOUND: FourCC = FourCC::new(b"soun");

/// Box of a movie whose samples lie in fragments after the moov box
const MVEX: FourCC = FourCC::new(b"mvex");

/// Most bytes that a moov box may hold, far above that of any real file,
/// whose index of an hours-long video takes a few megabytes
const LIMIT: u64 = 256 << 20;

#[cfg(test)]
mod tests;

/// What cinq reads of the moov box of a file
#[derive(Default)]
pub(super) struct Movie {
    /// H.264 track that is enabled, else any, with the lowest identity of
    /// them, with its configuration
    pub(super) video: Option<(Trak, Avcc)>,
    pub(super) sound: bool,
    /// Whether the samples lie in fragments, which the tables here do not list
    pub(super) fragmented: bool,
    /// Units of time a second that the lengths of the edits of its tracks
    /// count, or none where the movie header cannot be read or counts none
    pub(super) timescale: Option<NonZeroU32>,
    /// Whether a track that cannot be read may have held the picture
    pub(super) lost: bool,
    /// What was skipped because it cannot be read, as the words that say so
    pub(super) skipped: BTreeSet<String>,
}

/// Reads the moov box of the MP4 file in `file`, which is `length` bytes
/// long, or returns none when the file holds none that fits in it.
pub(super) fn read<R: Read + Seek>(file: &mut R, length: u64) -> Option<Movie> {
    let (_, body) = boxes(&mut *file, 0, length).find(|(kind, _)| *kind == Moov::KIND)?;
    // A box past the limit is damaged or crafted, and reading it whole would
    // allocate as much as the file holds
    (body.end - body.start <= LIMIT).then_some(())?;
    file.seek(SeekFrom::Start(body.start)).ok()?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take(body.end - body.start)
        .read_to_end(&mut bytes)
        .ok()?;
    let timescale = inside(&bytes, Mvhd::KIND)
        .and_then(|body| decoded::<Mvhd>(body).ok())
        .and_then(|movie| NonZeroU32::new(movie.timescale));
    let movie = children(&bytes)
        .filter(|(kind, _)| *kind == Trak::KIND)
        .fold(
            Movie {
                timescale,
                ..Movie::default()
            },
            |movie, (_, trak)| movie.with(trak),
        );
    Some(Movie {
        fragmented: inside(&bytes, MVEX).is_some(),
        ..movie
    })
}

/// Returns the configuration of H.264 that the description of `trak` holds,
/// which makes the track one of H.264, whether its samples carry the
/// parameter sets in their own bytes, as `avc3` allows, or not
fn avcc(trak: &Trak) -> Option<&Avcc> {
    trak.mdia
        .minf
        .stbl
        .stsd
        .codecs
        .iter()
        .find_map(|codec| match codec {
            Codec::Avc1(avc) => Some(&avc.avcc),
            Codec::Avc3(avc) => Some(&avc.avcc),
            _ => None,
        })
}

impl Movie {
    /// Returns the movie once the track whose bytes after its header are
    /// `trak` is in it
    fn with(self, trak: &[u8]) -> Self {
        if handler(trak) == Some(SOUND) {
            return Self {
                sound: true,
                ..self
            };
        }
        match decoded::<Trak>(trak) {
            Ok(trak) => Self {
                video: self
                    .video
                    .into_iter()
                    .chain(avcc(&trak).cloned().map(|avc| (trak, avc)))
                    .min_by_key(|(trak, _)| (!trak.tkhd.enabled, trak.tkhd.track_id)),
                ..self
            },
            Err(error) => Self {
                lost: true,
                skipped: self
                    .skipped
                    .into_iter()
                    .chain([format!("skipped a track, which cannot be read: {error}")])
                    .collect(),
                ..self
            },
        }
    }
}

/// Returns the handler of the track whose bytes after its header are
/// `trak`, which names its kind of media, found without decoding the rest
/// of the track
fn handler(trak: &[u8]) -> Option<FourCC> {
    let hdlr = inside(inside(trak, Mdia::KIND)?, Hdlr::KIND)?;
    // Version and flags and a reserved word come before the handler
    let handler = hdlr.get(8..12)?.try_into().ok()?;
    Some(FourCC::new(handler))
}

/// Returns the bytes after the header of the first box of `kind` in `bytes`
fn inside(bytes: &[u8], kind: FourCC) -> Option<&[u8]> {
    children(bytes)
        .find(|(found, _)| *found == kind)
        .map(|(_, body)| body)
}

/// Returns the type and the bytes after the header of each box that lies one
/// after another in `bytes`, walked as [`boxes`] does
fn children(bytes: &[u8]) -> impl Iterator<Item = (FourCC, &[u8])> {
    let end = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    boxes(Cursor::new(bytes), 0, end).filter_map(move |(kind, body)| {
        let (start, last) = (
            usize::try_from(body.start).ok()?,
            usize::try_from(body.end).ok()?,
        );
        Some((kind, bytes.get(start..last)?))
    })
}

/// Returns the type and the body, after its header, of each box that lies
/// one after another between the offsets `from` and `end` of `file`.  A box
/// that claims no bytes runs to `end`.  The walk stops at a box that runs
/// past `end`, so that no body lies outside, and every box starts after the
/// one before it, so that a file whose boxes lead in circles ends too.
fn boxes<R: Read + Seek>(
    mut file: R,
    from: u64,
    end: u64,
) -> impl Iterator<Item = (FourCC, Range<u64>)> {
    let mut next = from;
    iter::from_fn(move || {
        file.seek(SeekFrom::Start(next)).ok()?;
        let header = Option::<Header>::read_from(&mut file).ok()??;
        let start = file.stream_position().ok()?;
        let last = match header.size {
            Some(size) => start.checked_add(u64::try_from(size).ok()?)?,
            None => end,
        };
        (start..=end).contains(&last).then_some(())?;
        next = last;
        Some((header.kind, start..last))
    })
}
