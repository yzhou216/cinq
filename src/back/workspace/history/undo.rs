// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Undo and redo on a workspace, which take changes back and make them
//! again without recording them as new changes

use super::{Change, Entry, Placed, Standby, Turn, Unfollowed};
use crate::back::workspace::Workspace;

impl Workspace {
    /// Returns the change that undo takes back next.  Show mode, which
    /// locks the cues, leaves only moves of standby to undo.
    pub fn undoable(&self) -> Option<&Change> {
        self.allowed(&self.history.undo)
    }

    /// Returns the change that redo makes again next, which show mode
    /// limits as it does undo
    pub fn redoable(&self) -> Option<&Change> {
        self.allowed(&self.history.redo)
    }

    /// Returns the way the latest change to the show went, with the change
    /// that undo or redo acts on now
    pub fn latest_change(&self) -> Option<(Turn, &Change)> {
        self.history.latest()
    }

    pub(in crate::back::workspace) fn undone(self) -> Self {
        if self.undoable().is_none() {
            return self;
        }
        let (history, change) = self.history.undoing();
        change
            .into_iter()
            .fold(Self { history, ..self }, Self::reverted)
    }

    pub(in crate::back::workspace) fn redone(self) -> Self {
        if self.redoable().is_none() {
            return self;
        }
        let (history, change) = self.history.redoing();
        change
            .into_iter()
            .fold(Self { history, ..self }, Self::remade)
    }

    pub(in crate::back::workspace) fn recorded(self, change: Change) -> Self {
        Self {
            history: self.history.recorded(change),
            ..self
        }
    }

    /// Returns the workspace with the run of edits in a row ended, so that the
    /// next edit of the same setting is a change of its own
    pub(in crate::back::workspace) fn run_ended(self) -> Self {
        Self {
            history: self.history.closed(),
            ..self
        }
    }

    /// Returns the workspace after GO has moved the standby of a list on,
    /// so that undo no longer moves it back
    pub(in crate::back::workspace) fn played_from(self, list: usize) -> Self {
        Self {
            history: self.history.without_moves_of(list),
            ..self
        }
    }

    fn allowed<'a>(&self, entries: &'a [Entry]) -> Option<&'a Change> {
        entries
            .last()
            .map(|entry| &entry.change)
            .filter(|change| !self.show_mode || matches!(change, Change::Standby(_)))
    }

    fn reverted(self, change: Change) -> Self {
        match change {
            Change::Added { cues, standby, .. } | Change::Pasted { cues, standby, .. } => self
                .with_standby_moved(standby.reversed())
                .removed(cues.iter().map(|placed| placed.cue.id)),
            Change::Deleted { cues, standby, .. } => {
                let restored = cues.into_iter().fold(self, Self::with_placed);
                standby
                    .into_iter()
                    .map(Standby::reversed)
                    .fold(restored, Self::with_standby_moved)
            }
            Change::Moved { cue, from, .. } => self.with_cue_moved(cue, from),
            Change::Regrouped {
                list, at, before, ..
            } => self.with_arrangement(list, at, &before),
            Change::Edited {
                cue,
                undo,
                unfollowed,
                ..
            } => self.changed_by(cue, undo, unfollowed),
            Change::Standby(standby) => self.with_standby_moved(standby.reversed()),
            Change::Restored { before, .. } => self.with_kept(before),
            Change::Outputs { before, .. } => self.with_outputs(before),
            Change::Patched { before, .. } => self.with_patch(before),
        }
    }

    fn remade(self, change: Change) -> Self {
        match change {
            Change::Added { cues, standby, .. } | Change::Pasted { cues, standby, .. } => cues
                .into_iter()
                .fold(self, Self::with_placed)
                .with_standby_moved(standby),
            Change::Deleted { cues, .. } => self.removed(cues.iter().map(|placed| placed.cue.id)),
            Change::Moved { cue, to, .. } => self.with_cue_moved(cue, to),
            Change::Regrouped {
                list, at, after, ..
            } => self.with_arrangement(list, at, &after),
            Change::Edited {
                cue,
                redo,
                unfollowed,
                ..
            } => self.changed_by(cue, redo, unfollowed.map(Unfollowed::redone)),
            Change::Standby(standby) => self.with_standby_moved(standby),
            Change::Restored { after, .. } => self.with_kept(after),
            Change::Outputs { after, .. } => self.with_outputs(after),
            Change::Patched { after, .. } => self.with_patch(after),
        }
    }

    fn with_placed(self, placed: Placed) -> Self {
        self.with_list(placed.list, |cues| {
            cues.with_cue_at(placed.index, placed.cue)
        })
    }

    /// Moves the standby of a list as `standby` describes, unless something
    /// has moved it since
    fn with_standby_moved(self, standby: Standby) -> Self {
        self.with_list(standby.list, |cues| {
            if cues.standby == standby.before {
                cues.with_standby(standby.after)
            } else {
                cues
            }
        })
    }
}
