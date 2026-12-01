// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a sound file tells without decoding its sound

use std::path::Path;

use kira::sound::{FromFileError, streaming::StreamingSoundData};

use super::channels;
use crate::back::failure::unreadable;

/// Frames that the streaming decoder of kira reads ahead of where its sound
/// plays, which is the size of its buffer of decoded frames
const READ_AHEAD: f64 = 16_384.0;

/// What a sound file tells without decoding its sound
#[derive(Debug, Clone, Copy)]
pub(in crate::back) struct Probed {
    /// Seconds that the sound plays
    pub duration: f32,
    /// Seconds of the sound that the decoder reads ahead of where it plays,
    /// which are more for a file whose rate is lower
    pub ahead: f32,
}

/// Reads how long the sound of a file plays, or why it cannot be played.
/// This opens the file and reads its format without decoding the sound.
pub(in crate::back) fn probe(file: &Path) -> Result<Probed, String> {
    // Read first, so that no decoder of kira is made for a file that it
    // would spin on
    let channels = channels::of(file).map_err(unreadable)?;
    if channels.is_some_and(|count| count > 2) {
        return Err("holds more than two channels".to_owned());
    }
    let data = StreamingSoundData::from_file(file).map_err(reason)?;
    let duration = data.duration().as_secs_f64();
    Ok(Probed {
        duration: duration as f32,
        ahead: (READ_AHEAD * duration / data.num_frames().max(1) as f64) as f32,
    })
}

/// Reason of a file that no decoder of sound reads
pub(in crate::back) const NOT_SOUND: &str = "not a sound file that cinq can play";

/// Tells why a file cannot be played, in words of cinq's own where the
/// decoder fails, since its errors name the library and the stage, as
/// `unsupported feature: core (probe)` does
pub(super) fn reason(error: FromFileError) -> String {
    match error {
        FromFileError::IoError(error) => unreadable(error),
        _ => NOT_SOUND.to_owned(),
    }
}
