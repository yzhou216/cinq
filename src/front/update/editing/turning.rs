// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Undoing and redoing changes to the show

use std::ops::ControlFlow;

use crate::{
    back::{Change, Command, CueId, Workspace},
    front::{App, Tab},
};

impl App {
    /// Applies `turn`, an undo or a redo, which sends one command for each
    /// change that it takes back or makes again, and counts those changes
    /// for the notice.  A turn that finds none leaves the count of the turn
    /// before, as it leaves that turn's notice.
    pub(in crate::front::update) fn counting(self, turn: impl FnOnce(Self) -> Self) -> Self {
        let earlier = self.notices.turns;
        let app = turn(Self {
            notices: self.notices.with_turns(0),
            ..self
        });
        let turns = if app.notices.turns == 0 {
            earlier
        } else {
            app.notices.turns
        };
        Self {
            notices: app.notices.with_turns(turns),
            ..app
        }
    }

    /// Undoes up to `count` changes, and stops quietly at the oldest.  An
    /// addition or a paste below a cue gives the selection back to that cue,
    /// as the cursor of Vim goes back to where the change was made.
    pub(in crate::front::update) fn undone(self, count: usize) -> Self {
        let lands = |change: &Change| {
            change
                .anchor()
                .or_else(|| change.cue())
                .or_else(|| change.standing(false))
        };
        self.turned(
            count,
            &Command::Undo,
            Workspace::undoable,
            lands,
            Self::undone_outputs,
        )
    }

    /// Redoes up to `count` changes, and stops quietly at the newest
    pub(in crate::front::update) fn redone(self, count: usize) -> Self {
        let lands = |change: &Change| change.cue().or_else(|| change.standing(true));
        self.turned(
            count,
            &Command::Redo,
            Workspace::redoable,
            lands,
            Self::redone_outputs,
        )
    }

    /// Sends `command` once for each of `count` changes that `next` finds,
    /// one at a time so that the selection follows the last of them, which
    /// `lands` tells the cue to select for, and the notice tells the last and
    /// how many there were.  A change to the outputs that the cue list shows
    /// no sign of is one that `in_outputs` takes over with the changes that
    /// remain, which shows the outputs, since the change would happen out of
    /// sight.
    fn turned(
        self,
        count: usize,
        command: &Command,
        next: fn(&Workspace) -> Option<&Change>,
        lands: fn(&Change) -> Option<CueId>,
        in_outputs: fn(Self, usize) -> Self,
    ) -> Self {
        let flow = (0..count).try_fold(self, |app, done| match next(&app.workspace) {
            Some(Change::Outputs { .. }) if app.editable() && !app.navigation.outputs_shown() => {
                let app = app.jumping(Self::showing_outputs);
                ControlFlow::Break(in_outputs(app, count - done))
            }
            Some(change) => {
                let cue = lands(change);
                // Light patch has no row to select, so its tab shows
                let tab = matches!(change, Change::Patched { .. }).then_some(Tab::Patch);
                ControlFlow::Continue(app.turned_cue_once(command, cue, tab))
            }
            None => ControlFlow::Break(app),
        });
        match flow {
            ControlFlow::Continue(app) | ControlFlow::Break(app) => app,
        }
    }

    /// Sends `command` for one change, and selects the cue `landing`, if any,
    /// in the `tab` that the change calls for, if it calls for one
    fn turned_cue_once(self, command: &Command, landing: Option<CueId>, tab: Option<Tab>) -> Self {
        let row = self.selected_row();
        let tab = tab.unwrap_or_else(|| self.navigation.tab());
        Self {
            navigation: self.navigation.with_tab(tab),
            ..self
        }
        .send(command.clone())
        .showing(landing, row)
    }
}
