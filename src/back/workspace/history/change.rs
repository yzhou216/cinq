// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a change to the show records, which is only what it touched

mod queries;
mod standby;

use std::mem;

pub use standby::Standby;

use crate::back::{
    Cue, CueId, CueList, Edit, Instrument, Output, OutputEdit, OutputId, PatchEdit, Place,
};

#[derive(Debug, Clone)]
pub enum Change {
    /// Cues added at a place, with the places they took in order, and the
    /// standby of their list before and after, which the first of them can
    /// take.  The place is where the first of them went.
    Added {
        cues: Vec<Placed>,
        at: Place,
        standby: Standby,
    },
    /// Cues pasted at a place, recorded as an addition is
    Pasted {
        cues: Vec<Placed>,
        at: Place,
        standby: Standby,
    },
    /// Cues deleted, with the places they had in order, the standby of each
    /// list they left, and whether they were cut to the clipboard
    Deleted {
        cues: Vec<Placed>,
        standby: Vec<Standby>,
        cut: bool,
    },
    /// Cue moved within its list, from one place to another
    Moved { cue: CueId, from: usize, to: usize },
    /// Cues moved into groups or out of them, or a cue moved with the cues
    /// that it holds where depths change, with the order and depths of the
    /// cues of the rows of their list from `at` on, before and after.  Where
    /// `moved` is set the change was a move up or down, which moves of one
    /// cue in a row make one change of, and `deeper` tells whether the cue
    /// came to lie deeper.  The rows are those of the whole list while the
    /// change is the latest, which another can still join, and the history
    /// keeps only those from the first that the change altered to the last
    /// once no other can.
    Regrouped {
        list: usize,
        cues: Vec<CueId>,
        deeper: bool,
        moved: bool,
        at: usize,
        before: Vec<(CueId, u8)>,
        after: Vec<(CueId, u8)>,
    },
    /// One setting of a cue edited, with the edit that takes it back and
    /// the edit that makes it again.  Where the edit was of a level and a
    /// cue was running, `unfollowed` is what that run did not follow of it.
    Edited {
        cue: CueId,
        undo: Edit,
        redo: Edit,
        unfollowed: Option<Unfollowed>,
    },
    /// Standby of a list moved by the operator
    Standby(Standby),
    /// Cue lists, outputs, and light patch kept from before put in place of
    /// those of the show, with those before and after
    Restored { before: Kept, after: Kept },
    /// Outputs added, deleted, moved, or edited, with all of them before
    /// and after.  The `setting` is the output and the setting that an edit
    /// changed, by which edits of one setting in a row make one change.  The
    /// `anchor` is the output that was selected when outputs were added,
    /// pasted, or moved, which undo selects again, as Vim's undo returns the
    /// cursor to where the change was made.  Where an output moved it is the
    /// output that moved, which two neighbors that swap do not tell by
    /// themselves.
    Outputs {
        before: Vec<Output>,
        after: Vec<Output>,
        setting: Option<(OutputId, mem::Discriminant<OutputEdit>)>,
        cut: bool,
        pasted: bool,
        anchor: Option<OutputId>,
    },
    /// Light patch edited, with the patch before and after
    Patched {
        edit: PatchEdit,
        before: Vec<Instrument>,
        after: Vec<Instrument>,
    },
}

/// Part of a level change that one run of a cue did not follow, which undo
/// and redo leave out of the move of that run and of no other, since a run
/// that fired later has left nothing out
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unfollowed {
    pub run: u32,
    pub by: f32,
}

impl Unfollowed {
    /// Returns the dB that undo or redo leave out of the move of `run`
    pub fn slack(unfollowed: Option<Self>, run: u32) -> f32 {
        unfollowed
            .filter(|unfollowed| unfollowed.run == run)
            .map_or(0.0, |unfollowed| unfollowed.by)
    }

    /// Returns what redo leaves out where undo leaves out `self`
    pub fn redone(self) -> Self {
        Self {
            by: -self.by,
            ..self
        }
    }

    /// Returns what two edits in a row left out: what the second left out,
    /// added to what the first left out of the same run.  A run that the
    /// second edit did not find is not the run that undo will find.
    pub fn joined(last: Option<Self>, next: Option<Self>) -> Option<Self> {
        next.map(|next| match last {
            Some(last) if last.run == next.run => Self {
                by: last.by + next.by,
                ..next
            },
            _ => next,
        })
    }
}

/// Cue lists, outputs, and light patch of a show as they were or became
#[derive(Debug, Clone)]
pub struct Kept {
    pub lists: Vec<CueList>,
    pub outputs: Vec<Output>,
    pub patch: Vec<Instrument>,
}

#[derive(Debug, Clone)]
pub struct Placed {
    pub list: usize,
    pub index: usize,
    pub cue: Cue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    Done,
    Undone,
    Redone,
}
