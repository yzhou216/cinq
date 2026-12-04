// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry of a message into the update, [`App::next`], and what surrounds the
//! handling of it: deciding what a message of any kind does to a command
//! typed halfway, and handing commands to the back end

mod halfway;

use std::time::Instant;

use iced::Task;

use super::{editing::Stopping, focus::reveal_current_list};
use crate::{
    back::Command,
    front::{App, Message, Notices, Report, app::Held},
};
pub(super) use halfway::passive;

impl App {
    pub(super) fn with_task(
        self,
        task: impl FnOnce(&Self) -> Task<Message>,
    ) -> (Self, Task<Message>) {
        let task = task(&self);
        (self, task)
    }

    /// Hands a command to the back end, and takes in the revision of the show
    /// after a command that can change the cues.
    /// The list on screen stays within the lists, whose number undo and
    /// bringing back unsaved changes can change.
    pub(super) fn send(self, command: Command) -> Self {
        match command {
            Command::Go { .. } | Command::Start(_) => self.caught_up(Instant::now()),
            _ => self,
        }
        .delivered(command)
    }

    fn delivered(self, command: Command) -> Self {
        let changes = command.changes_text();
        let turns =
            self.notices.turns + usize::from(matches!(command, Command::Undo | Command::Redo));
        let stopping = Stopping::of(&command, &self.workspace);
        let workspace = self.workspace.apply(command);
        let app = Self {
            navigation: self.navigation.clamped(workspace.lists().len()),
            notices: Notices {
                stopped: stopping.stopped(&self.notices.stopped, &workspace),
                turns,
                ..self.notices
            },
            workspace,
            ..self
        };
        if changes { app.with_revision() } else { app }
    }

    pub(super) fn send_all(self, commands: impl IntoIterator<Item = Command>) -> Self {
        commands.into_iter().fold(self, Self::send)
    }

    /// Applies a message, after anything other than typing drops what the
    /// operator left half done.  A command typed halfway goes, so that a stray
    /// `d` cannot wait through a click and an edit to delete a cue.  Text
    /// typed into a field applies once it is left or at any
    /// click outside it, before the message acts, so that GO fires a cue at the
    /// level typed and no key after a click opens a device.  A link that failed to
    /// open is forgotten once its help page closes.
    pub(super) fn next(self, message: Message) -> (Self, Task<Message>) {
        let halfway = self.halfway(&message);
        // Field that the keyboard leaves takes its rejected text with it, so
        // that the status bar tells the reason, which the field no longer does
        let unapplied = halfway.applies_text().then(|| self.unapplied()).flatten();
        let ended = self.ends_run(&message);
        let settled = if halfway.applies_text() {
            self.settled()
        } else {
            self
        };
        let app = if ended {
            settled.send(Command::EndRun)
        } else {
            settled
        };
        // A key sequence waits through nothing that moves the keyboard to
        // another window, as one that another program took and gave back
        let waiting =
            halfway.typing() && !matches!(message, Message::Report(Report::WindowFocused(_)));
        let typing = if waiting {
            app.typing
        } else {
            app.typing.with_keys(Vec::new())
        };
        let typing = if halfway.applies_text() {
            typing.with_typed(None)
        } else {
            typing
        };
        let app = Self {
            typing: typing.with_pressed_in(match message {
                Message::ClickedIn(setting) => Some(setting),
                _ => None,
            }),
            notices: app.notices.while_typing(halfway.typing()),
            ..app
        };
        let shown = app.shown_list();
        let place = app.place();
        let (app, task) = app.handled(message);
        let task = Task::batch([task, app.leaving(place)]);
        let (app, task) = app.revealing_list(shown, task);
        let app = Self {
            problems: app.problems.with_link_while(app.typing.help()),
            notices: app.notices.preferring_unapplied(unapplied),
            ..app
        };
        (app, task)
    }

    /// Returns whether `message` ends the run of edits to the text of a
    /// field.  Field that the keyboard enters or leaves does, after the text
    /// that waited has applied, so that each visit makes a change of its own
    /// to undo, as each stay in insert mode does in Vim.
    fn ends_run(&self, message: &Message) -> bool {
        matches!(message, Message::Focus(_) | Message::Clicked)
            || (matches!(
                message,
                Message::Report(Report::Held(Held { any: false, .. }))
            ) && self.typing.keyboard().held.any)
    }

    /// Returns the state and `task`, followed by showing the list that the
    /// message switched to, if it did
    fn revealing_list(self, shown: (usize, bool), task: Task<Message>) -> (Self, Task<Message>) {
        if self.shown_list() == shown {
            return (self, task);
        }
        // Cues and outputs have registers of their own, so a copy notice no longer fits
        let clipped = self
            .notices
            .clipped
            .clone()
            .filter(|_| self.navigation.outputs_shown() == shown.1);
        let notices = self.notices.with_clipped(clipped);
        (Self { notices, ..self }, task.chain(reveal_current_list()))
    }
}
