// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What decides how a row of the State column reads besides the cue itself

use std::collections::{BTreeSet, HashSet};

use crate::back::{
    Active, CueId, Destination, Groups, IdMap, InstrumentId, OutputId, Problem, Workspace,
};

/// Empty set that [`Look::default`] points at, as a reference to a new one
/// would not outlive the call
static NONE: BTreeSet<Destination> = BTreeSet::new();

/// Circumstances of a row that tell its State column what to say
#[derive(Clone, Copy)]
pub(in crate::front::view::cue_table) struct Look<'a> {
    pub(super) next: bool,
    pub(super) selected: bool,
    pub(super) hidden: Option<Problem<'a>>,
    /// Groups of the list of the row, which find what the row targets and
    /// holds without a scan of every cue
    pub(super) groups: Option<&'a Groups<'a>>,
    /// Instruments of the patch for the light cues, which a row without them
    /// checks by reading the patch itself
    pub(super) patched: Option<&'a HashSet<InstrumentId>>,
    /// Place in the running cues of the first run of each cue that runs, which
    /// a row without it finds by a scan of them all
    pub(super) running: Option<&'a IdMap<usize>>,
    pub(super) failing: &'a [OutputId],
    pub(super) unreached: &'a BTreeSet<Destination>,
}

impl Default for Look<'_> {
    fn default() -> Self {
        Self {
            next: false,
            selected: false,
            hidden: None,
            groups: None,
            patched: None,
            running: None,
            failing: &[],
            unreached: &NONE,
        }
    }
}

impl<'a> Look<'a> {
    pub(in crate::front::view::cue_table) fn with_next(self, next: bool) -> Self {
        Self { next, ..self }
    }

    /// Returns the look of a row that is `selected`, where red turns lighter
    pub(in crate::front::view::cue_table) fn with_selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }

    pub(in crate::front::view::cue_table) fn with_hidden(
        self,
        hidden: Option<Problem<'a>>,
    ) -> Self {
        Self { hidden, ..self }
    }

    pub(in crate::front::view::cue_table) fn with_groups(self, groups: &'a Groups<'a>) -> Self {
        Self {
            groups: Some(groups),
            ..self
        }
    }

    pub(in crate::front::view::cue_table) fn with_patched(
        self,
        patched: &'a HashSet<InstrumentId>,
    ) -> Self {
        Self {
            patched: Some(patched),
            ..self
        }
    }

    pub(in crate::front::view::cue_table) fn with_running(self, running: &'a IdMap<usize>) -> Self {
        Self {
            running: Some(running),
            ..self
        }
    }

    /// Returns the first run of the cue `id` in `workspace`, where it is
    pub(super) fn active_of<'w>(&self, workspace: &'w Workspace, id: CueId) -> Option<&'w Active> {
        self.running.map_or_else(
            || workspace.active_of(id),
            |running| {
                running
                    .get(&id)
                    .and_then(|&place| workspace.active().get(place))
            },
        )
    }

    pub(in crate::front::view::cue_table) fn with_failing(self, failing: &'a [OutputId]) -> Self {
        Self { failing, ..self }
    }

    pub(in crate::front::view::cue_table) fn with_unreached(
        self,
        unreached: &'a BTreeSet<Destination>,
    ) -> Self {
        Self { unreached, ..self }
    }
}
