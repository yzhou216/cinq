// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which player made ready ahead a run may take

use std::path::PathBuf;

use crate::back::{Cue, Shown, Stamp};

/// What a player decodes, which one made ready ahead has to match for a
/// run to take it
pub(super) struct Showing {
    pub(super) path: PathBuf,
    pub(super) shown: Shown,
    /// Stamp of the file as its cue last read it, which changes once the
    /// media watch has found the file replaced
    pub(super) seen: Option<Stamp>,
}

impl Showing {
    pub(super) fn of(cue: &Cue, path: PathBuf, shown: Shown) -> Self {
        Self {
            path,
            shown,
            seen: cue.seen,
        }
    }

    /// Returns whether a player made ready for `self` decodes `other` as
    /// well, which it does when the two differ in no more than a devamp cue
    /// letting the clip go on, as one in the pre-wait of the run does, since
    /// the player moves on to the new clip once it is taken.  A player of a
    /// file that has been replaced since goes, so that the next sync makes
    /// it anew from the file as it is.
    pub(super) fn matches(&self, other: &Self) -> bool {
        let unreleased = |shown| match shown {
            Shown::Clip(clip) => Shown::Clip(clip.unreleased()),
            Shown::Still => Shown::Still,
        };
        self.path == other.path
            && self.seen == other.seen
            && unreleased(self.shown) == unreleased(other.shown)
    }
}
