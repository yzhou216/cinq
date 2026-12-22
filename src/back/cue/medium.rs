// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Medium of the file that a cue plays or shows

/// Medium of the file that a cue plays or shows, which decides how the file
/// is read and which files the chooser offers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Medium {
    /// Sound file, which an audio cue plays
    Sound,
    /// Video file, which a video cue plays with its sound
    Video,
    /// Picture file, which a picture cue shows until something stops it
    Picture,
}

impl Medium {
    /// Returns the endings of the names of the files of this medium that
    /// cinq reads
    pub fn endings(self) -> &'static [&'static str] {
        match self {
            // As the features of kira in `Cargo.toml` decide
            Medium::Sound => &["flac", "m4a", "mp3", "ogg", "wav"],
            // As MP4, `QuickTime`, and iTunes name them
            Medium::Video => &["m4v", "mov", "mp4"],
            // As PNG and JPEG name them
            Medium::Picture => &["jpeg", "jpg", "png"],
        }
    }

    /// Returns whether a file of this medium plays for a time, as a sound
    /// or a video does, rather than shows until something stops it, as a
    /// picture does
    pub(super) fn plays(self) -> bool {
        match self {
            Medium::Sound | Medium::Video => true,
            Medium::Picture => false,
        }
    }
}
