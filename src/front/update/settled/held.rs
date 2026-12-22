// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Messages that report a menu and its highlight, or a click

use super::super::{App, Message};
use crate::front::app::Keyboard;

impl App {
    /// Applies a message that reports a menu or its highlight, or a click,
    /// and passes any other on to [`Self::sent_by`]
    pub(super) fn held_by(self, message: Message) -> Self {
        match message {
            // Menu reports where its highlight rests right after it opens, so
            // that a flag left by another menu, or by a list that left the
            // view while open, never lights the sidebar
            Message::MenuOpen(open) => self.with_keyboard(|keyboard| keyboard.with_menu(open)),
            Message::DefaultHighlighted(highlighted) => {
                self.with_keyboard(|keyboard| keyboard.with_default_highlighted(highlighted))
            }
            // Click on blank space would leave the search line open with no
            // way to close it but Panic, and any click leaves hint mode.  A
            // press may begin a drag of the scroll bar, which no later
            // message reports.
            Message::Clicked => self.without_search().without_hints().scrolled_away(),
            message => self.sent_by(message),
        }
    }

    fn with_keyboard(self, update: impl FnOnce(Keyboard) -> Keyboard) -> Self {
        Self {
            typing: self.typing.with_keyboard_changed(update),
            ..self
        }
    }
}
