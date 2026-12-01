// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Deleting of cues, and moving of a cue to a place, as undo and redo do

use std::collections::HashSet;

use itertools::Itertools;

use super::super::{
    Workspace,
    history::{Change, Placed},
};
use crate::back::CueId;

impl Workspace {
    /// Deletes cues as one change, with the places they had and where
    /// standby was before and after, and whether they were cut.  A group
    /// goes with every cue that it holds, which undo brings back as well.
    pub(in crate::back::workspace) fn deleted(self, ids: &[CueId], cut: bool) -> Self {
        // Cues in the order of their places, which is the order undo puts
        // them back in
        let cues: Vec<Placed> = self
            .lists
            .iter()
            .flat_map(|list| list.with_members(ids))
            .unique()
            .filter_map(|id| self.place_of(id))
            .sorted_by_key(|placed| (placed.list, placed.index))
            .collect();
        if cues.is_empty() {
            return self;
        }
        // Standby of each list that loses a cue, before it does
        let before: Vec<(usize, Option<CueId>)> = cues
            .iter()
            .map(|placed| placed.list)
            .dedup()
            .map(|list| (list, self.lists[list].standby))
            .collect();
        let workspace = self.removed(cues.iter().map(|placed| placed.cue.id));
        let standby = before
            .into_iter()
            .map(|(list, before)| workspace.standby_since(list, before))
            .collect();
        workspace.recorded(Change::Deleted { cues, standby, cut })
    }

    /// Moves a cue to the place `to` in its list without recording the
    /// move, as undo and redo move it
    pub(in crate::back::workspace) fn with_cue_moved(self, id: CueId, to: usize) -> Self {
        self.with_list_of(id, |cues| cues.with_moved(id, to))
    }

    /// Removes cues from their lists and stops those that are running,
    /// without recording a change, as undo and redo remove them
    pub(in crate::back::workspace) fn removed(self, ids: impl IntoIterator<Item = CueId>) -> Self {
        let ids: Vec<CueId> = ids.into_iter().collect();
        let gone: HashSet<CueId> = ids.iter().copied().collect();
        let workspace = Self {
            lists: self
                .lists
                .into_iter()
                .map(|list| list.without(&gone))
                .collect(),
            ..self
        };
        ids.into_iter().fold(workspace, Self::stopped)
    }
}
