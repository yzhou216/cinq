// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Channels and edit list of the first audio track of an MP4 or QuickTime file
//!
//! Boxes lie one after another, and the one that describes the tracks, the
//! movie box, usually follows the sound, so that it is found by skipping the
//! boxes before it rather than by reading the start of the file.

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    iter,
};

use crate::back::edit::Cut;

/// Largest movie box that is read, which is far above any that describes
/// tracks
const MOVIE: u64 = 16 * 1024 * 1024;

/// Boxes at the top of the file that are looked past for the movie box
const TOP: usize = 1024;

/// A box of a kind with its content and the bytes that follow it
type Boxed<'a> = (&'a [u8], &'a [u8], &'a [u8]);

/// Returns the channels of the first audio track of the file, or none where
/// it holds no movie box or track of sound
pub(super) fn channels(file: &mut File) -> io::Result<Option<u16>> {
    Ok(movie(file)?.and_then(|movie| {
        boxes(&movie)
            .filter(|&(kind, _)| kind == b"trak")
            .find_map(|(_, track)| audio_channels(track))
    }))
}

/// Returns the cut that the edit list of the first audio track of the file
/// makes, or none where the file holds no such list or one that is not read
pub(in crate::back::audio) fn cut(file: &mut File) -> io::Result<Option<Cut>> {
    Ok(movie(file)?.and_then(|movie| {
        let track = boxes(&movie)
            .filter(|&(kind, _)| kind == b"trak")
            .map(|(_, track)| track)
            .find(|&track| audio_channels(track).is_some())?;
        let media = child(track, b"mdia")?;
        Cut::read(
            child(&movie, b"mvhd")?,
            child(media, b"mdhd")?,
            child(child(track, b"edts")?, b"elst")?,
        )
    }))
}

/// Returns the content of the movie box of `file`, found by skipping the
/// boxes that come before it
fn movie(file: &mut File) -> io::Result<Option<Vec<u8>>> {
    let length = file.metadata()?.len();
    let mut at = 0_u64;
    for _ in 0..TOP {
        // Nothing is left to read, as after a box that claims more than the
        // file holds
        if at >= length {
            return Ok(None);
        }
        file.seek(SeekFrom::Start(at))?;
        let mut header = Vec::new();
        file.by_ref().take(16).read_to_end(&mut header)?;
        let Some((start, total)) = extent(&header, length.saturating_sub(at)) else {
            return Ok(None);
        };
        if header.get(4..8) == Some(b"moov".as_slice()) {
            return (total <= MOVIE)
                .then(|| content(file, at + start, total - start))
                .transpose();
        }
        at = at.saturating_add(total);
    }
    Ok(None)
}

/// Returns the `length` bytes of `file` that start at `at`, or those that
/// remain
fn content(file: &mut File, at: u64, length: u64) -> io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(at))?;
    let mut content = Vec::new();
    file.by_ref().take(length).read_to_end(&mut content)?;
    Ok(content)
}

/// Returns the bytes of the header and of the whole of a box whose header is
/// at the start of `header`, where `rest` bytes of the file remain
fn extent(header: &[u8], rest: u64) -> Option<(u64, u64)> {
    header.get(4..8)?;
    let size = u64::from(u32::from_be_bytes(header.get(..4)?.try_into().ok()?));
    let (start, total) = match size {
        // The box runs to the end of the file
        0 => (8, rest),
        // The size does not fit 32 bits and follows the kind
        1 => (16, u64::from_be_bytes(header.get(8..16)?.try_into().ok()?)),
        size => (8, size),
    };
    (total >= start).then_some((start, total))
}

/// Returns the box at the start of `data`
fn split(data: &[u8]) -> Option<Boxed<'_>> {
    let (start, total) = extent(
        data.get(..16).unwrap_or(data),
        u64::try_from(data.len()).ok()?,
    )?;
    let (start, total) = (usize::try_from(start).ok()?, usize::try_from(total).ok()?);
    Some((data.get(4..8)?, data.get(start..total)?, data.get(total..)?))
}

/// Returns the kinds and contents of the boxes that `data` holds
fn boxes(data: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    iter::successors(split(data), |&(_, _, rest)| split(rest))
        .map(|(kind, content, _)| (kind, content))
}

/// Returns the content of the first box of `kind` in `data`
fn child<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(data)
        .find(|&(found, _)| found == kind)
        .map(|(_, content)| content)
}

/// Returns the channels that the first description of the sound of `track`
/// names, or none for a track that does not hold sound.  AAC names its
/// channels here as PCM does, so AAC of more than two is refused as holding
/// more than two channels.
fn audio_channels(track: &[u8]) -> Option<u16> {
    let media = child(track, b"mdia")?;
    // The type of the handler follows the version, the flags, and 4 bytes
    (child(media, b"hdlr")?.get(8..12)? == b"soun").then_some(())?;
    let table = child(child(child(media, b"minf")?, b"stbl")?, b"stsd")?;
    // The descriptions follow the version, the flags, and their count
    let (_, entry, _) = split(table.get(8..)?)?;
    // After 8 bytes of reserved and the index of the data come the version of
    // the description, which QuickTime sets to 2 where it counts the channels
    // in 4 bytes of their own after 32 bytes of other fields
    match u16::from_be_bytes(entry.get(8..10)?.try_into().ok()?) {
        2 => u16::try_from(u32::from_be_bytes(entry.get(40..44)?.try_into().ok()?)).ok(),
        _ => Some(u16::from_be_bytes(entry.get(16..18)?.try_into().ok()?)),
    }
}
