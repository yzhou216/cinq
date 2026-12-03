// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways for tests to look at the sounds that a preloader has made

use super::Preloader;
use crate::back::{CueId, audio::patch::Key};

impl Preloader {
    /// Returns whether every sound asked for `cue` is made, and some is, so
    /// that a run starts it on all its devices without waiting
    pub(in crate::back::audio) fn ready(&self, cue: CueId) -> bool {
        self.ready.keys().any(|(ready, _)| *ready == cue)
            && !self.asked.keys().any(|(asked, _)| *asked == cue)
    }

    /// Returns whether a sound is made ready for `cue` on `device`
    pub(in crate::back::audio) fn ready_on(&self, cue: CueId, device: &Key) -> bool {
        self.ready.contains_key(&(cue, device.clone()))
    }

    /// Returns whether what was made ready for `cue` is a failure
    pub(in crate::back::audio) fn failed(&self, cue: CueId) -> bool {
        self.ready
            .iter()
            .any(|((ready, _), (_, sound))| *ready == cue && sound.is_err())
    }
}
