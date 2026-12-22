// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Messages that change the state and start no task, which [`App::handled`]
//! passes on once its families have declined them

mod held;
mod paneled;
mod sent;

use super::{App, Message};

impl App {
    /// Applies a message that only changes state
    ///
    /// The families of such messages try it in turn, this one first, which
    /// takes the file chosen for a cue, and the last leaves the state as it
    /// is for any other message.  A message that [`Self::handled`] takes up
    /// before it reaches here, such as a press of a mouse button that it
    /// moves by, falls through to that last family.
    pub(super) fn settled_by(self, message: Message) -> Self {
        match message {
            Message::FileChosen(show, ..) if show != self.show.id() => self,
            Message::FileChosen(_, id, path) => {
                let file = self.workspace.file_name_of(&path);
                self.with_file(id, file)
            }
            message => self.held_by(message),
        }
    }
}
