// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Undoing and redoing changes while the outputs show
//!
//! A change to the outputs selects the output that it touched: one that it
//! brought back or added, one that it edited or moved, or the neighbor of one
//! that it took away, except that undoing an addition or a paste selects the
//! output that was selected when it was made.  A change to a cue would happen
//! out of sight, so that the cue list shows in place of the outputs, as a jump
//! that going back returns from, and the changes that remain go on there.
//! Show mode takes back no change but those of standby, which are out of
//! sight as well, so that undo and redo leave the outputs as they are there.

use std::ops::ControlFlow;

use crate::{
    back::{Change, Command, OutputId, Workspace},
    front::App,
};

impl App {
    /// Undoes up to `count` changes
    pub(in crate::front::update) fn undone_outputs(self, count: usize) -> Self {
        self.turned_in_outputs(
            count,
            &Command::Undo,
            Workspace::undoable,
            |change| change.output(false),
            Self::undone,
        )
    }

    /// Redoes up to `count` changes
    pub(in crate::front::update) fn redone_outputs(self, count: usize) -> Self {
        self.turned_in_outputs(
            count,
            &Command::Redo,
            Workspace::redoable,
            |change| change.output(true),
            Self::redone,
        )
    }

    /// Sends `command` once for each of `count` changes that `next` finds,
    /// one at a time so that the selection and the notice follow the last of
    /// them, which `lands` tells the output to select for, until one is no
    /// change to the outputs, where `in_cues` takes over for the changes that
    /// remain
    fn turned_in_outputs(
        self,
        count: usize,
        command: &Command,
        next: fn(&Workspace) -> Option<&Change>,
        lands: fn(&Change) -> Option<OutputId>,
        in_cues: fn(Self, usize) -> Self,
    ) -> Self {
        if !self.editable() {
            return self;
        }
        let flow = (0..count).try_fold(self, |app, done| match next(&app.workspace) {
            Some(change @ Change::Outputs { .. }) => {
                let output = lands(change);
                ControlFlow::Continue(app.turned_output_once(command, output))
            }
            Some(_) => {
                let app = app.jumping(Self::showing_cues);
                ControlFlow::Break(in_cues(app, count - done))
            }
            None => ControlFlow::Break(app),
        });
        match flow {
            ControlFlow::Continue(app) | ControlFlow::Break(app) => app,
        }
    }

    /// Sends `command` for one change to the outputs, and selects `output`,
    /// the output that it touched, or keeps the selection where there is none
    fn turned_output_once(self, command: &Command, output: Option<OutputId>) -> Self {
        let app = self.send(command.clone());
        let output = output.or(app.navigation.output());
        Self {
            navigation: app.navigation.with_output(output),
            ..app
        }
    }
}
