// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Making the kept measure out of date, and the heights of the help page

use super::Measures;
use crate::front::App;

impl App {
    /// Returns the state with the kept measure of the rows out of date, and
    /// the answers to the measures asked for before it too
    pub(in crate::front::update) fn remeasured(self) -> Self {
        self.with_measures(|measures| Measures {
            rows: None,
            serial: measures.serial.wrapping_add(1),
            moved: false,
            ..measures
        })
    }

    /// Returns the state once the mouse may have scrolled the rows, which
    /// leaves the measure kept out of date until a landing measures again,
    /// and the answers to the measures asked for before it too
    pub(in crate::front::update) fn scrolled_away(self) -> Self {
        self.with_measures(|measures| Measures {
            moved: true,
            serial: measures.serial.wrapping_add(1),
            ..measures
        })
    }

    /// Returns whether a turn of the wheel tells anything new, which it
    /// does not once the measure is out of date, unless hint mode shows
    /// labels that it must leave
    pub(in crate::front::update) fn watching_wheel(&self) -> bool {
        !self.measures.moved || self.typing.hints().is_some()
    }

    /// Returns whether the rows are in view with no measure kept that fits
    /// them, which the next drawing of the main window measures
    pub(in crate::front::update) fn unmeasured(&self) -> bool {
        self.main.is_some()
            && !self.typing.help()
            && !self
                .measures
                .rows
                .as_ref()
                .is_some_and(|kept| self.fits(kept))
    }

    pub(in crate::front::update) fn with_help_measure(self, view: f32) -> Self {
        self.with_measures(|measures| Measures {
            help: Some(view),
            ..measures
        })
    }

    /// Returns the height of the help page in view, and the height of the main
    /// window, each as far as it is known
    pub(in crate::front::update) fn help_heights(&self) -> (Option<f32>, Option<f32>) {
        (self.measures.help, self.measures.window)
    }

    /// Returns the state with the height of the main window it changed to,
    /// and no measure kept
    pub(in crate::front::update) fn with_window_height(self, height: f32) -> Self {
        self.remeasured().with_measures(|measures| Measures {
            window: Some(height),
            help: None,
            ..measures
        })
    }
}
