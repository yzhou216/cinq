// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Changes to the show, which undo takes back and redo makes again
//!
//! Every change that the operator makes to the show is recorded.  Playback
//! is not, since what has been heard cannot be taken back.  A [`Change`]
//! records only what it touched, so taking it back leaves alone whatever
//! happened since, such as playback and the files that loaded.  Standby
//! goes back only where nothing has moved it in the meantime, and once GO
//! moves standby on, the earlier moves of that standby are forgotten, those
//! that adding a cue made among them, so that neither undo nor redo sends
//! GO back to a cue that has played.  Bringing back kept lists is the
//! exception: its undo and redo put whole lists in place, standby included.
//! Edits of one setting of one cue in a row, such as the keys typed into a
//! field, make one change, as do moves of one cue in a row.

mod change;
mod joining;
mod undo;

pub use change::{Change, Kept, Placed, Standby, Turn, Unfollowed};

#[derive(Debug, Clone, Default)]
pub(super) struct History {
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    /// Way that the latest change went, while undo or redo still holds it
    turn: Option<Turn>,
    /// Whether the run of edits in a row has ended, so that the next edit
    /// makes a change of its own
    ended: bool,
    /// Serial that the newest state of the show received, from which the
    /// next state takes the one after
    issued: u64,
    /// Serial of the show where no change is left to undo, which is zero
    /// until the history is forgotten
    base: u64,
}

/// Change with the serial of the show that it leaves, which names the show
/// as it stands after the change, so that undo and redo bring back the same
/// serial that the show had, and the same show has one serial only
#[derive(Debug, Clone)]
struct Entry {
    change: Change,
    state: u64,
}

impl Entry {
    /// Returns the entry as the history keeps it once no change can join it
    fn compacted(self) -> Self {
        Self {
            change: self.change.compacted(),
            ..self
        }
    }
}

impl History {
    /// Returns the serial of the show as it stands, which is zero before
    /// the first change, and which a move of standby leaves as it was, since
    /// the file leaves standby out
    pub(super) fn state(&self) -> u64 {
        self.undo.last().map_or(self.base, |entry| entry.state)
    }

    /// Returns the history without a change to undo or redo, for a show
    /// whose names of files no longer mean what they did where the changes
    /// were made.  The show keeps its serial, so that it stays as saved or
    /// as unsaved as it was.
    pub(super) fn forgotten(self) -> Self {
        Self {
            base: self.state(),
            undo: Vec::new(),
            redo: Vec::new(),
            turn: None,
            ended: false,
            issued: self.issued,
        }
    }

    /// Returns the history with a change made, after which redo has nothing
    /// to make again.  A move of standby, which edits no show, leaves redo
    /// the edits to make again, as GO does, and drops only the moves of that
    /// standby, which it takes the place of.
    fn recorded(self, change: Change) -> Self {
        let issued = self.issued + 1;
        let redo = match &change {
            Change::Standby(moved) => self
                .redo
                .into_iter()
                .filter(|entry| !entry.change.moves_standby_of(moved.list))
                .collect(),
            _ => Vec::new(),
        };
        let mut undo = self.undo;
        let latest = undo.pop_if(|last| {
            !self.ended && self.turn == Some(Turn::Done) && last.change.takes(&change)
        });
        let change = match latest {
            Some(latest) => latest.change.then(change),
            None => change,
        };
        let state = if change.edits_show() {
            issued
        } else {
            undo.last().map_or(self.base, |entry| entry.state)
        };
        // Changes in a row that end where they began leave nothing to undo
        let kept = Some(change)
            .filter(|change| !change.changes_nothing())
            .map(|change| Entry { change, state });
        let turn = kept.as_ref().map(|_| Turn::Done);
        if kept.is_some() {
            // Change below the new one is joined by no other
            let below = undo.pop().map(Entry::compacted);
            undo.extend(below);
        }
        undo.extend(kept);
        Self {
            turn,
            undo,
            redo,
            ended: false,
            issued,
            ..self
        }
    }

    fn closed(self) -> Self {
        Self {
            ended: true,
            ..self
        }
    }

    fn latest(&self) -> Option<(Turn, &Change)> {
        match self.turn? {
            Turn::Undone => self.redo.last().map(|entry| (Turn::Undone, &entry.change)),
            turn => self.undo.last().map(|entry| (turn, &entry.change)),
        }
    }

    fn undoing(self) -> (Self, Option<Change>) {
        let (undo, redo, change) = moved(self.undo, self.redo);
        let turn = change.as_ref().map_or(self.turn, |_| Some(Turn::Undone));
        (
            Self {
                undo,
                redo,
                turn,
                ended: false,
                ..self
            },
            change,
        )
    }

    fn redoing(self) -> (Self, Option<Change>) {
        let (redo, undo, change) = moved(self.redo, self.undo);
        let turn = change.as_ref().map_or(self.turn, |_| Some(Turn::Redone));
        (
            Self {
                undo,
                redo,
                turn,
                ended: false,
                ..self
            },
            change,
        )
    }

    fn without_moves_of(self, list: usize) -> Self {
        let turn = match self.latest() {
            Some((_, change)) if change.moves_standby_of(list) => None,
            _ => self.turn,
        };
        let kept = |entries: Vec<Entry>| -> Vec<Entry> {
            entries
                .into_iter()
                .filter(|entry| !entry.change.moves_standby_of(list))
                .map(|entry| Entry {
                    change: entry.change.keeping_standby_of(list),
                    state: entry.state,
                })
                .collect()
        };
        Self {
            undo: kept(self.undo),
            redo: kept(self.redo),
            turn,
            ended: self.ended,
            ..self
        }
    }
}

/// Returns the stacks with the latest entry of `from` moved onto `to`, and
/// the change of that entry, which no other change joins from then on
fn moved(mut from: Vec<Entry>, mut to: Vec<Entry>) -> (Vec<Entry>, Vec<Entry>, Option<Change>) {
    let entry = from.pop().map(Entry::compacted);
    let change = entry.as_ref().map(|entry| entry.change.clone());
    to.extend(entry);
    (from, to, change)
}
