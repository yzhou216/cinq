// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry of a message into the update, [`App::next`], and what surrounds the
//! handling of it: deciding what a message of any kind does to a command
//! typed halfway, and handing commands to the back end

use std::time::Instant;

use iced::Task;

use super::{editing::Stopping, focus::reveal_current_list};
use crate::{
    back::Command,
    front::{App, Message, Notices, Report, app::Held},
};

/// Returns whether `message` reports something that happened without the
/// operator, which changes nothing that the operator was in the middle of,
/// and moves no keyboard but for a window taking it, which drops the keys
/// typed halfway
pub(super) fn passive(message: &Message) -> bool {
    match message {
        // Keys typed halfway went by the bindings before, so a new
        // configuration drops them, as an operator's message does
        Message::Report(Report::Reconfigured(_)) => false,
        Message::Report(_) | Message::ChooserClosed => true,
        _ => false,
    }
}

impl App {
    /// Returns whether `message` is a command that changes nothing, as one
    /// for a cue number that no cue has does, which interrupts nothing that
    /// the operator was doing, as a passive message does
    fn aimless(&self, message: &Message) -> bool {
        matches!(message, Message::Remote(_, remote) if self.ignored(remote).is_some())
    }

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
        let passive = passive(&message) || self.aimless(&message);
        let typing = passive || matches!(message, Message::Typed { .. });
        let clicked = matches!(message, Message::Clicked | Message::Wheeled);
        // Typing into a field keeps its text, which the operator leaves with
        // anything else, Enter included, but for a command from the network
        // that moves neither the selection nor the keyboard
        let in_field = matches!(message, Message::SettingTyped(..) | Message::ClickedIn(..))
            || matches!(&message, Message::Remote(_, remote) if remote.leaves_field_alone());
        // Click in the field being typed in, as to mend a typo, leaves nothing
        let inside = clicked && self.typing.pressed_in_typed();
        let kept = passive || clicked || in_field;
        // Field that the keyboard enters or leaves ends the run of edits to its
        // text, after the text that waited has applied, so that each visit makes
        // a change of its own to undo, as each stay in insert mode does in Vim
        let ends = matches!(message, Message::Focus(_) | Message::Clicked)
            || (matches!(
                message,
                Message::Report(Report::Held(Held { any: false, .. }))
            ) && self.typing.keyboard().held.any);
        // Field that the keyboard leaves takes its rejected text with it, so
        // that the status bar tells the reason, which the field no longer does
        let leaves = !kept || (clicked && !inside && self.typing.typed().is_some());
        let unapplied = leaves.then(|| self.unapplied()).flatten();
        let settled = if passive || in_field || inside {
            self
        } else {
            self.settled()
        };
        let app = if ends {
            settled.send(Command::EndRun)
        } else {
            settled
        };
        // A key sequence waits through nothing that moves the keyboard to
        // another window, as one that another program took and gave back
        let waiting = typing && !matches!(message, Message::Report(Report::WindowFocused(_)));
        let app = Self {
            typing: app
                .typing
                .lingering(waiting, kept)
                .with_pressed_in(match message {
                    Message::ClickedIn(setting) => Some(setting),
                    _ => None,
                }),
            notices: app.notices.while_typing(typing),
            ..app
        };
        let shown = app.shown_list();
        let place = app.place();
        let (app, task) = app.handled(message);
        let task = Task::batch([task, app.leaving(place)]);
        let (app, task) = if app.shown_list() == shown {
            (app, task)
        } else {
            // Cues and outputs have registers of their own, so a copy notice no longer fits
            let clipped = app
                .notices
                .clipped
                .clone()
                .filter(|_| app.navigation.outputs_shown() == shown.1);
            let notices = app.notices.with_clipped(clipped);
            (Self { notices, ..app }, task.chain(reveal_current_list()))
        };
        let app = Self {
            problems: app.problems.with_link_while(app.typing.help()),
            notices: app.notices.preferring_unapplied(unapplied),
            ..app
        };
        (app, task)
    }
}
