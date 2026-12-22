// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Changes to the cue lists, which [`super::history`] records for undo

mod cue_edits;
mod grouping;
mod keeping;
mod numbering;
mod pasting;
mod removing;

use self::numbering::Numbers;
pub use self::pasting::{Losses, Names};
use super::{
    Workspace,
    history::{Change, Placed, Standby},
};
use crate::back::{CueId, Edit, Kind, Place};

impl Workspace {
    /// Puts `standby` on standby in a list without recording the move, as
    /// GO moves it
    pub(super) fn with_standby(self, list: usize, standby: Option<CueId>) -> Self {
        self.with_list(list, |cues| cues.with_standby(standby))
    }

    /// Moves standby as the operator asks, recording the move unless
    /// standby is there already
    pub(super) fn moved_standby(self, list: usize, cue: Option<CueId>) -> Self {
        let Some(before) = self.lists.get(list).map(|cues| cues.standby) else {
            return self;
        };
        let workspace = self.with_standby(list, cue);
        let moved = workspace.standby_since(list, before);
        if moved.before == moved.after {
            workspace
        } else {
            workspace.recorded(Change::Standby(moved))
        }
    }

    /// Adds cues with the next identities, each after the one before and
    /// numbered after the highest cue of any list, and records them as one
    /// change at the place of the first, with the standby of their list before
    /// and after, which the first of them can take.  Every cue takes the depth
    /// that a cue added at the place of the first takes, so that a row of
    /// groups lies side by side.  Once the identities have run out, no more
    /// cues are added.
    pub(super) fn added(self, list: usize, kind: Kind, at: Place, count: usize) -> Self {
        let ids = self.identities(count);
        let before = self.lists.get(list).and_then(|cues| cues.standby);
        let sends = self.new_sends().filter(|_| kind.plays_file());
        let numbers = Numbers::of(self.cues().map(|cue| cue.number.as_str()));
        let depth = self.lists.get(list).map_or(0, |cues| cues.depth_at(at));
        let (workspace, ..) =
            ids.iter()
                .fold((self, at, numbers), |(workspace, at, numbers), &id| {
                    let number = numbers.next();
                    let numbers = numbers.with_taken(&number);
                    let added = Self {
                        next_id: workspace.next_id + 1,
                        ..workspace
                            .with_list(list, |cues| cues.with_new_cue(id, number, kind, at, depth))
                    }
                    .changed(id, Edit::Sends(sends.clone()));
                    (added, Place::After(id), numbers)
                });
        let cues: Vec<Placed> = ids
            .iter()
            .filter_map(|&id| workspace.place_of(id))
            .collect();
        if cues.is_empty() {
            return workspace;
        }
        let standby = workspace.standby_since(list, before);
        workspace.recorded(Change::Added { cues, at, standby })
    }

    /// Returns the next `count` identities, as many of them as have not run
    /// out
    fn identities(&self, count: usize) -> Vec<CueId> {
        (self.next_id..)
            .take(count)
            .map_while(|id| u32::try_from(id).ok().map(CueId))
            .collect()
    }

    /// Returns the move of the standby of a list from `before` to where it
    /// is now
    fn standby_since(&self, list: usize, before: Option<CueId>) -> Standby {
        Standby {
            list,
            before,
            after: self.lists[list].standby,
        }
    }

    fn place_of(&self, id: CueId) -> Option<Placed> {
        self.lists.iter().enumerate().find_map(|(list, cues)| {
            cues.position(id).map(|index| Placed {
                list,
                index,
                cue: cues.cues[index].clone(),
            })
        })
    }
}
