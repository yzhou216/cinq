// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Revisions of the show, which tell whether it stands as it did without
//! writing it out
//!
//! The history names each show that its changes lead to, so that undo and
//! redo return to the name that the show had.  Collapsing a group is no
//! change in the history, since it is a way to look at a list, but the file
//! holds it, so the revision names the groups that are collapsed as well.

use super::Workspace;
use crate::back::{CueId, Kind};

/// Name of the show as it stands, which two shows share only when the same
/// changes led to them
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Revision {
    state: u64,
    folds: u64,
}

impl Workspace {
    /// Returns the revision of the show, which a change to what its file
    /// holds alters, and which undo and redo return to the one that the show
    /// had.  Playback and moves of standby leave it alone.
    pub fn revision(&self) -> Revision {
        Revision {
            state: self.history.state(),
            folds: self
                .cues()
                .filter(|cue| cue.kind == Kind::Group && cue.collapsed)
                .map(|cue| scattered(cue.id))
                .fold(0, u64::wrapping_add),
        }
    }
}

impl Revision {
    /// Returns the revision with the groups that are collapsed left out,
    /// which two shows share where the same changes led to them, however
    /// their groups are collapsed, so that what their cues hold is the same
    pub fn without_folds(self) -> Self {
        Self { folds: 0, ..self }
    }
}

/// Returns a number for `id` that no sum of the numbers of other identities
/// repeats in practice, as the finalizer of SplitMix64 makes it
fn scattered(id: CueId) -> u64 {
    let mixed = (u64::from(id.0) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}
