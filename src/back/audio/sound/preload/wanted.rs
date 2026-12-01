// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Part of a file that a run may start

use std::path::PathBuf;

use crate::back::Clip;

/// Part of a file that a run of an audio or video cue may start.  Two asks
/// are the same where they differ only in whether a devamp cue has let the
/// clip go on from its loop, since the sound made ready ahead plays either,
/// and its voice takes the loop away when the run reaches its last pass.
#[derive(Clone)]
pub(in crate::back::audio) struct Wanted {
    pub(in crate::back::audio) path: PathBuf,
    pub(in crate::back::audio) clip: Clip,
}

impl Wanted {
    /// Returns the ask for a sound that starts at the start of its clip
    pub(in crate::back::audio) fn new(path: PathBuf, clip: Clip) -> Self {
        Self { path, clip }
    }
}

impl PartialEq for Wanted {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path && self.clip.unreleased() == other.clip.unreleased()
    }
}
