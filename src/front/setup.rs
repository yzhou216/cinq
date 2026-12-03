// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways that the tests set up what the interface looks at and what the
//! operator has typed, which the interface itself never needs

use super::app::{App, Keyboard, Navigation, Typing};

impl App {
    /// Returns the state with the navigation that `change` makes of the one
    /// it has, which a test uses to set up where the interface looks
    pub(super) fn navigating(self, change: impl FnOnce(Navigation) -> Navigation) -> Self {
        Self {
            navigation: change(self.navigation),
            ..self
        }
    }

    /// Returns the state with the typing that `change` makes of the one it
    /// has, which a test uses to set up what the operator has typed
    pub(super) fn typing_changed(self, change: impl FnOnce(Typing) -> Typing) -> Self {
        Self {
            typing: change(self.typing),
            ..self
        }
    }
}

impl Navigation {
    /// Returns the navigation with `list` on screen and the selection as it
    /// was, which sets up a list apart from a cue
    pub(super) fn with_list(self, list: usize) -> Self {
        let selected = self.selected();
        self.in_list(list, selected)
    }
}

impl Typing {
    /// Returns the typing with `keyboard` as what has the keyboard
    pub(super) fn with_keyboard(self, keyboard: Keyboard) -> Self {
        self.with_keyboard_changed(|_| keyboard)
    }
}
