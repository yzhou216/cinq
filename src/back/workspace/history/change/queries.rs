// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a change tells about itself, and how it changes for a list

use super::Change;
use crate::back::{CueId, Output, OutputId, Place, output_moved_between};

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

    /// Returns the output that a change to the outputs touched once it is
    /// taken back, or made again where `redone` is set, which the interface
    /// selects.  An output that the outputs lacked before comes first, then,
    /// where outputs that were added went away, the anchor that was selected
    /// when they were, as Vim's undo returns the cursor to where the change
    /// was made, then the neighbor of the first output that went away, then
    /// the first that differs, and then the one that moved, which is the
    /// anchor where two fit.
    pub fn output(&self, redone: bool) -> Option<OutputId> {
        let Change::Outputs {
            before,
            after,
            anchor,
            ..
        } = self
        else {
            return None;
        };
        let (was, now) = if redone {
            (before, after)
        } else {
            (after, before)
        };
        let absent = |from: &[Output], of: &[Output]| {
            from.iter()
                .position(|output| of.iter().all(|other| other.id != output.id))
        };
        if let Some(row) = absent(now, was) {
            return Some(now[row].id);
        }
        if let Some(row) = absent(was, now) {
            let anchored = anchor.filter(|id| now.iter().any(|output| output.id == *id));
            return anchored.or_else(|| now.get(row).or(now.last()).map(|output| output.id));
        }
        let differs = now
            .iter()
            .zip(was)
            .find(|(now, was)| now.id == was.id && now != was);
        if let Some((now, _)) = differs {
            return Some(now.id);
        }
        output_moved_between(was, now, *anchor).map(|output| output.id)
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
