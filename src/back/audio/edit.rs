// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sound as its file's edit list plays it
//!
//! symphonia reads the edit list of an MP4 file and plays the whole track
//! regardless, with the silence that encoders put before the sound, or the
//! sound that a trim cut.  The part that the list plays is cut out of the
//! decoded sound as a slice, so that every time in the clip of a cue, its
//! loop, and the position of its sound counts from the start of that part,
//! as the times of the picture of a video do.

use std::{fs::File, io::Read, path::Path};

use kira::sound::{
    EndPosition, FromFileError, PlaybackPosition, Region, streaming::StreamingSoundData,
};

use super::channels::mp4;
use crate::back::edit::Cut;

/// Seconds of the shortest part that an edit list may leave, as kira cannot
/// play a sound of no frames
const SHORTEST: f64 = 0.001;

/// Opens the sound file at `path` as kira does, cut to the part that its
/// edit list plays where it has one that is read
pub(super) fn opened(path: &Path) -> Result<StreamingSoundData<FromFileError>, FromFileError> {
    StreamingSoundData::from_file(path).map(|data| {
        let total = data.duration().as_secs_f64();
        let part = cut(path)
            .map(|cut| {
                let start = cut.seconds(cut.start);
                (start, (start + cut.seconds(cut.length)).min(total))
            })
            .filter(|&(start, end)| end - start >= SHORTEST);
        match part {
            Some((start, end)) => data.slice(Region::from(start..end)),
            None => data,
        }
    })
}

/// Returns `data` cut to its first `end` seconds, from the start of a slice
/// that it already holds where it holds one, which leaves the times in the
/// cut as times in the slice
pub(super) fn truncated(
    data: StreamingSoundData<FromFileError>,
    end: f64,
) -> StreamingSoundData<FromFileError> {
    let (from, to) = data.slice.unwrap_or((0, data.num_frames()));
    let rate = data.num_frames() as f64 / data.duration().as_secs_f64();
    let last = from + ((end * rate).round() as usize).min(to - from);
    data.slice(Region {
        start: PlaybackPosition::Samples(from),
        end: EndPosition::Custom(PlaybackPosition::Samples(last)),
    })
}

/// Returns the cut that the edit list of the file at `path` makes of its
/// sound, or none where it has no list, is no MP4 file, or cannot be read
fn cut(path: &Path) -> Option<Cut> {
    let mut file = File::open(path).ok()?;
    let mut head = [0; 8];
    file.read_exact(&mut head).ok()?;
    (&head[4..] == b"ftyp").then_some(())?;
    mp4::cut(&mut file).ok()?
}
