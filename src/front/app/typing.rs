// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the operator has typed that no action has used yet, and the modes
//! that take the keys: the keys of a command so far, the text of a setting,
//! the search line and the search before it, hint mode, the help page, and
//! what has the keyboard
//!
//! The fields are private, so that the rule for how long half-typed input
//! lives is kept here: a command typed halfway and the text of a setting
//! survive only the messages that [`Typing::lingering`] lets them.

use super::Keyboard;
use crate::front::{
    keymap::Press,
    message::Setting,
    update::{Hints, Search, Searched},
};

#[derive(Default)]
pub(in crate::front) struct Typing {
    /// Keys of a command typed so far, such as a count or the `g` of `g g`
    keys: Vec<Press>,
    /// Text of a setting as the operator types it, which its field shows in
    /// place of the setting until the operator does anything else
    typed: Option<(Setting, String)>,
    search: Option<Search>,
    /// Text of the search accepted last, which the keys of the next and
    /// previous match look for
    searched: Searched,
    /// Field of the setting that the press of a mouse button fell in, until the
    /// next message, which tells a click inside the field being typed in from
    /// one that leaves it
    pressed_in: Option<Setting>,
    /// Labels of hint mode, while it is on
    hints: Option<Hints>,
    help: bool,
    /// What has the keyboard, which the status bar hints the keys of
    keyboard: Keyboard,
}

impl Typing {
    pub(in crate::front) fn keys(&self) -> &[Press] {
        &self.keys
    }

    pub(in crate::front) fn typed(&self) -> Option<&(Setting, String)> {
        self.typed.as_ref()
    }

    /// Returns whether the press that came last fell in the field that holds the
    /// text typed
    pub(in crate::front) fn pressed_in_typed(&self) -> bool {
        self.typed
            .as_ref()
            .zip(self.pressed_in)
            .is_some_and(|((typed, _), pressed)| *typed == pressed)
    }

    /// Returns whether the text typed is that of a field that waits until the
    /// operator leaves it
    pub(in crate::front) fn waiting(&self) -> bool {
        self.typed
            .as_ref()
            .is_some_and(|(setting, _)| setting.waits())
    }

    pub(in crate::front) fn search(&self) -> Option<&Search> {
        self.search.as_ref()
    }

    pub(in crate::front) fn searched(&self) -> &Searched {
        &self.searched
    }

    pub(in crate::front) fn hints(&self) -> Option<&Hints> {
        self.hints.as_ref()
    }

    pub(in crate::front) fn help(&self) -> bool {
        self.help
    }

    pub(in crate::front) fn keyboard(&self) -> &Keyboard {
        &self.keyboard
    }

    /// Returns the typing after a message, which drops the keys of a command
    /// typed halfway unless the message is one that `waiting` lets them wait
    /// through, and the text of a setting unless `kept`
    pub(in crate::front) fn lingering(self, waiting: bool, kept: bool) -> Self {
        Self {
            keys: if waiting { self.keys } else { Vec::new() },
            typed: self.typed.filter(|_| kept),
            ..self
        }
    }

    /// Returns the typing with the text of the fields that wait forgotten,
    /// since it applies once the operator leaves them
    pub(in crate::front) fn unwaiting(self) -> Self {
        Self {
            typed: self.typed.filter(|(setting, _)| !setting.waits()),
            ..self
        }
    }

    pub(in crate::front) fn with_pressed_in(self, pressed_in: Option<Setting>) -> Self {
        Self { pressed_in, ..self }
    }

    pub(in crate::front) fn with_keys(self, keys: Vec<Press>) -> Self {
        Self { keys, ..self }
    }

    pub(in crate::front) fn with_typed(self, typed: Option<(Setting, String)>) -> Self {
        Self { typed, ..self }
    }

    pub(in crate::front) fn with_search(self, search: Option<Search>) -> Self {
        Self { search, ..self }
    }

    /// Returns the typing with the search line as `change` leaves it, or
    /// with no line where none is open
    pub(in crate::front) fn with_search_changed(
        self,
        change: impl FnOnce(Search) -> Search,
    ) -> Self {
        Self {
            search: self.search.map(change),
            ..self
        }
    }

    pub(in crate::front) fn with_searched(self, searched: Searched) -> Self {
        Self { searched, ..self }
    }

    pub(in crate::front) fn with_hints(self, hints: Option<Hints>) -> Self {
        Self { hints, ..self }
    }

    pub(in crate::front) fn with_help(self, help: bool) -> Self {
        Self { help, ..self }
    }

    pub(in crate::front) fn with_help_toggled(self) -> Self {
        Self {
            help: !self.help,
            ..self
        }
    }

    /// Returns the typing with the keyboard as `update` leaves it
    pub(in crate::front) fn with_keyboard_changed(
        self,
        update: impl FnOnce(Keyboard) -> Keyboard,
    ) -> Self {
        Self {
            keyboard: update(self.keyboard),
            ..self
        }
    }

    /// Returns the typing with `keyboard` as what has the keyboard, which
    /// only a test needs to set up
    #[cfg(test)]
    pub(in crate::front) fn with_keyboard(self, keyboard: Keyboard) -> Self {
        Self { keyboard, ..self }
    }
}

#[cfg(test)]
mod tests;
