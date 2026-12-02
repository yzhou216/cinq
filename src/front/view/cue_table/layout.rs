// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How the cues of a list lie in groups and which rows show, worked out once
//! for a view

use std::{cell::OnceCell, collections::HashSet, ops::Range};

use strum::VariantArray;

use super::{INDENT, columns::Column};
use crate::back::{Cue, CueId, CueList, Groups, IdMap, InstrumentId, Kind, Workspace};

/// What every row of a view looks up, found once for all of them
pub(super) struct Known {
    /// Instruments of the patch, which the light cues of the view are checked
    /// against, so that the patch is read once rather than once per cue
    pub(super) patched: HashSet<InstrumentId>,
    /// Place in the running cues of the first run of each cue that runs, so
    /// that a row finds its run without a scan of them all
    pub(super) running: IdMap<usize>,
    /// Text of every cue in each column, which [`Column::texts`] keeps
    pub(super) texts: [OnceCell<Vec<String>>; Column::VARIANTS.len()],
}

impl Known {
    pub(super) fn of(workspace: &Workspace) -> Self {
        Self {
            patched: workspace.patched_ids(),
            // Reversed, so that the first run of a cue is the one kept
            running: workspace
                .active()
                .iter()
                .enumerate()
                .rev()
                .map(|(place, active)| (active.id, place))
                .collect(),
            texts: std::array::from_fn(|_| OnceCell::new()),
        }
    }
}

pub(super) struct Layout<'a> {
    pub(super) groups: Groups<'a>,
    shown: Vec<usize>,
    standing: Vec<usize>,
    next: Option<CueId>,
    gutter: usize,
    known: Known,
}

impl<'a> Layout<'a> {
    pub(super) fn of(workspace: &Workspace, list: &'a CueList) -> Self {
        let groups = list.groups();
        let standing = groups.shown_as();
        let next = list
            .standby
            .and_then(|id| groups.position(id))
            .and_then(|row| list.cues.get(standing[row]))
            .map(|cue| cue.id);
        // Only a list that holds a group needs the mark, so that the names of
        // the others lie where they always did
        let gutter = if list.cues.iter().any(|cue| cue.kind == Kind::Group) {
            INDENT
        } else {
            0
        };
        Self {
            shown: groups.shown(),
            groups,
            standing,
            next,
            gutter,
            known: Known::of(workspace),
        }
    }

    pub(super) fn known(&self) -> &Known {
        &self.known
    }

    pub(super) fn rows(&self) -> Vec<&'a Cue> {
        self.rows_in(0..self.count())
    }

    /// Returns the rows shown, each with its place in the list, where the
    /// texts of the columns lie
    pub(super) fn numbered(&self) -> Vec<(usize, &'a Cue)> {
        let cues = &self.groups.list().cues;
        self.shown.iter().map(|&row| (row, &cues[row])).collect()
    }

    pub(super) fn count(&self) -> usize {
        self.shown.len()
    }

    /// Returns the rows shown in `range`, which lies within the rows shown
    pub(super) fn rows_in(&self, range: Range<usize>) -> Vec<&'a Cue> {
        let cues = &self.groups.list().cues;
        self.shown[range].iter().map(|&row| &cues[row]).collect()
    }

    /// Returns the position among the rows shown of the row that stands for
    /// the cue `id`, which is its own unless a collapsed group hides it
    pub(super) fn row_of(&self, id: CueId) -> Option<usize> {
        let row = self.groups.position(id)?;
        self.shown.binary_search(&self.standing[row]).ok()
    }

    /// Returns whether the row of `cue` stands for the standby cue, which GO
    /// fires next
    pub(super) fn is_next(&self, cue: &Cue) -> bool {
        self.next == Some(cue.id)
    }

    /// Returns the columns of the font that a name leaves free before it for
    /// the mark of a group, which are none in a list that holds no group
    pub(super) fn gutter(&self) -> usize {
        self.gutter
    }

    pub(super) fn depth(&self, cue: &Cue) -> u8 {
        self.groups
            .position(cue.id)
            .map_or(0, |row| self.groups.depths()[row])
    }
}

#[cfg(test)]
mod tests;
