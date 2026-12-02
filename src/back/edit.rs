// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The part of a track that its edit list plays
//!
//! Encoders write an edit list to skip what a decoder needs before the first
//! picture or sound, and a stream-copy trim, as `ffmpeg -ss -c copy` makes,
//! writes one to cut the pictures and sound that lie before its first
//! keyframe.  The list is read for the common case, one edit that plays the
//! media at its own rate.  The picture and the sound of a file both take
//! their own cut, so that they stay together.

use mp4_atom::{Atom, DecodeAtom, Elst, Error, FixedPoint, Header, Mdhd, Mvhd};

/// Part of the media of a track that plays, in units of its timescale
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back) struct Cut {
    /// Time in the media at which the part starts
    pub(in crate::back) start: u64,
    /// How long the part lasts, which is the largest number for a part that
    /// has no length of its own and runs to the end of the media
    pub(in crate::back) length: u64,
    /// Units of time a second in the media
    timescale: u32,
}

impl Cut {
    /// Returns the cut that `elst` makes of a track whose media counts
    /// `media_scale` units a second, in a movie that counts `movie_scale`,
    /// the units of the lengths of the edits.  Only a list of one edit that
    /// plays its media at its own rate is read.  Lists of other edits, an
    /// empty one that delays the start among them, edits at other rates,
    /// and edits that hold a frame leave the whole media to play, as before
    /// the lists were read, since no sound could follow them.
    pub(in crate::back) fn of(elst: &Elst, movie_scale: u32, media_scale: u32) -> Option<Self> {
        let [edit] = elst.entries.as_slice() else {
            return None;
        };
        (edit.media_rate == FixedPoint::from(1_i16) && movie_scale > 0 && media_scale > 0)
            .then_some(())?;
        let length = match edit.segment_duration {
            0 => u64::MAX,
            duration => u64::try_from(
                u128::from(duration) * u128::from(media_scale) / u128::from(movie_scale),
            )
            .unwrap_or(u64::MAX),
        };
        Some(Self {
            start: edit.media_time?,
            length,
            timescale: media_scale,
        })
    }

    /// Returns the cut that the boxes of a track make, from the bytes after
    /// the headers of the movie header, the media header, and the edit list
    pub(in crate::back) fn read(movie: &[u8], media: &[u8], edits: &[u8]) -> Option<Self> {
        let movie = decoded::<Mvhd>(movie).ok()?;
        let media = decoded::<Mdhd>(media).ok()?;
        Self::of(
            &decoded::<Elst>(edits).ok()?,
            movie.timescale,
            media.timescale,
        )
    }

    /// Returns the seconds that `units` of the media last
    pub(in crate::back) fn seconds(&self, units: u64) -> f64 {
        units as f64 / f64::from(self.timescale)
    }
}

/// Decodes the box of type `T` whose bytes after its header are `bytes`
pub(in crate::back) fn decoded<T: Atom>(bytes: &[u8]) -> Result<T, Error> {
    let header = Header {
        kind: T::KIND,
        size: Some(bytes.len()),
    };
    T::decode_atom(&header, &mut &bytes[..])
}
