// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the interface is looking: the cue list on screen, the selected cue,
//! whether the outputs show in place of the cues, and the inspector page
//!
//! The fields are private, so that the rules that tie them to the show are
//! kept here: the list on screen exists, and the selection counts for the
//! list on screen only where that list holds the cue.

use crate::{
    back::{CueId, CueList, OutputId, Workspace},
    front::message::Tab,
};

#[derive(Default)]
pub(in crate::front) struct Navigation {
    list: usize,
    /// Cue shown in the inspector, which can be one of another list than the
    /// one on screen
    selected: Option<CueId>,
    /// Whether the outputs of the show show in place of the cue list
    outputs_shown: bool,
    /// Output that the inspector shows while the outputs show
    output: Option<OutputId>,
    tab: Tab,
    /// Rows that a half page moves in the cue list, once a count has set them
    scroll: Option<usize>,
}

impl Navigation {
    /// Returns the number of the cue list on screen, or the one that shows
    /// when the outputs give way to the cues
    pub(in crate::front) fn list(&self) -> usize {
        self.list
    }

    /// Returns the selected cue, even where it is not in the list on screen,
    /// which [`Navigation::selected_here`] leaves out
    pub(in crate::front) fn selected(&self) -> Option<CueId> {
        self.selected
    }

    pub(in crate::front) fn outputs_shown(&self) -> bool {
        self.outputs_shown
    }

    pub(in crate::front) fn output(&self) -> Option<OutputId> {
        self.output
    }

    pub(in crate::front) fn tab(&self) -> Tab {
        self.tab
    }

    pub(in crate::front) fn scroll(&self) -> Option<usize> {
        self.scroll
    }

    /// Returns the list on screen of `workspace`, which the clamping after
    /// each command keeps there
    pub(in crate::front) fn current<'a>(&self, workspace: &'a Workspace) -> &'a CueList {
        &workspace.lists()[self.list]
    }

    /// Returns the place of the selected cue among all the cues of the list
    /// on screen
    pub(in crate::front) fn selected_index(&self, workspace: &Workspace) -> Option<usize> {
        self.selected
            .and_then(|id| self.current(workspace).position(id))
    }

    /// Returns the selected cue where the list on screen holds it
    pub(in crate::front) fn selected_here(&self, workspace: &Workspace) -> Option<CueId> {
        self.selected
            .filter(|_| self.selected_index(workspace).is_some())
    }

    /// Returns the row that shows the selected cue, counted from zero among
    /// the rows that the table shows, which is the row of the collapsed group
    /// that holds the cue where one does
    pub(in crate::front) fn selected_row(&self, workspace: &Workspace) -> Option<usize> {
        let groups = self.current(workspace).groups();
        let standing = *groups.shown_as().get(self.selected_index(workspace)?)?;
        groups.shown().binary_search(&standing).ok()
    }

    /// Returns the navigation with the list on screen kept within `lists`
    /// lists, whose number undo and bringing back unsaved changes can change
    pub(in crate::front) fn clamped(self, lists: usize) -> Self {
        Self {
            list: self.list.min(lists.saturating_sub(1)),
            ..self
        }
    }

    /// Returns the navigation with `list` on screen and `selected` selected
    /// in it, which go together since a cue of another list is no selection
    /// of this one
    pub(in crate::front) fn in_list(self, list: usize, selected: Option<CueId>) -> Self {
        Self {
            list,
            selected,
            ..self
        }
    }

    /// Returns the navigation with cue `id` selected, on the list that holds
    /// it, or on the list on screen where `workspace` has no such cue
    pub(in crate::front) fn with_selection(self, id: CueId, workspace: &Workspace) -> Self {
        Self {
            list: workspace.list_of(id).unwrap_or(self.list),
            selected: Some(id),
            ..self
        }
    }

    /// Returns the navigation with `list` on screen and the selection as it
    /// was, which only a test needs to set up a list apart from a cue
    #[cfg(test)]
    pub(in crate::front) fn with_list(self, list: usize) -> Self {
        Self { list, ..self }
    }

    /// Returns the navigation with `selected` selected among the cues of the
    /// list on screen, or nothing selected
    pub(in crate::front) fn with_selected(self, selected: Option<CueId>) -> Self {
        Self { selected, ..self }
    }

    pub(in crate::front) fn with_outputs_shown(self, outputs_shown: bool) -> Self {
        Self {
            outputs_shown,
            ..self
        }
    }

    pub(in crate::front) fn with_output(self, output: Option<OutputId>) -> Self {
        Self { output, ..self }
    }

    pub(in crate::front) fn with_tab(self, tab: Tab) -> Self {
        Self { tab, ..self }
    }

    pub(in crate::front) fn with_scroll(self, scroll: Option<usize>) -> Self {
        Self { scroll, ..self }
    }
}

#[cfg(test)]
mod tests;
