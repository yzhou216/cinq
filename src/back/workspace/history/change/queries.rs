// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a change tells about itself, and how it changes for a list

use super::Change;
use crate::back::{CueId, Place};

impl Change {
    pub fn cue(&self) -> Option<CueId> {
        match self {
            Change::Added { cues, .. }
            | Change::Pasted { cues, .. }
            | Change::Deleted { cues, .. } => cues.first().map(|placed| placed.cue.id),
            Change::Moved { cue, .. } | Change::Edited { cue, .. } => Some(*cue),
            Change::Regrouped { cues, .. } => cues.first().copied(),
            Change::Standby(_)
            | Change::Restored { .. }
            | Change::Outputs { .. }
            | Change::Patched { .. } => None,
        }
    }

    /// Returns the cue that standby is on once a move of standby is taken
    /// back, or made again where `redone` is set, which the view follows
    pub fn standing(&self, redone: bool) -> Option<CueId> {
        match self {
            Change::Standby(standby) if redone => standby.after,
            Change::Standby(standby) => standby.before,
            _ => None,
        }
    }

    /// Returns the cue that an addition or a paste went next to, if it did,
    /// which undo returns the selection to, as Vim's undo returns the cursor
    /// to where the change was made, whether the cues went below it or above
    /// it, where the selection was on the last of them
    pub fn anchor(&self) -> Option<CueId> {
        match self {
            Change::Added {
                at: Place::After(cue) | Place::Before(cue),
                ..
            }
            | Change::Pasted {
                at: Place::After(cue) | Place::Before(cue),
                ..
            } => Some(*cue),
            _ => None,
        }
    }

    /// Returns the change without the move of the standby of `list` that
    /// adding a cue made, so that redo puts no cue that has played back
    /// on standby
    pub(in crate::back::workspace::history) fn keeping_standby_of(self, list: usize) -> Self {
        match self {
            Self::Added { cues, at, standby } if standby.list == list => Self::Added {
                cues,
                at,
                standby: standby.unmoved(),
            },
            Self::Pasted { cues, at, standby } if standby.list == list => Self::Pasted {
                cues,
                at,
                standby: standby.unmoved(),
            },
            change => change,
        }
    }

    /// Returns whether the change alters what a show file holds, which a
    /// move of standby does not
    pub(in crate::back::workspace::history) fn edits_show(&self) -> bool {
        !matches!(self, Change::Standby(_))
    }

    pub(in crate::back::workspace::history) fn moves_standby_of(&self, list: usize) -> bool {
        matches!(self, Change::Standby(standby) if standby.list == list)
    }

    /// Returns the depth that `arrangement` gives `cue`, where it holds it
    pub fn depth_in(arrangement: &[(CueId, u8)], cue: CueId) -> Option<u8> {
        arrangement
            .iter()
            .find_map(|&(id, depth)| (id == cue).then_some(depth))
    }
}
