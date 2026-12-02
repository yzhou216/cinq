// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Taking the keyboard from a field when the place in view changes
//!
//! A field has no cue of its own: iced keeps its state by its place in the
//! window, so that the same field of the next cue would keep the keyboard, and
//! what is typed there would edit that cue.  Every change that can select
//! another cue asks here, so that none misses it.

use iced::Task;

use super::unfocus;
use crate::front::{App, Message, Spot};

impl App {
    /// Returns the task that takes the keyboard from the field that has it,
    /// if the place in view is no longer `from`, which [`App::spot`] gave
    /// before the change
    pub(in crate::front::update) fn leaving(&self, from: Spot) -> Task<Message> {
        if self.spot() == from {
            Task::none()
        } else {
            unfocus()
        }
    }

    /// Runs `change`, and takes the keyboard from the field that has it if
    /// the change moved the place in view
    pub(in crate::front::update) fn unfocusing(
        self,
        change: impl FnOnce(Self) -> (Self, Task<Message>),
    ) -> (Self, Task<Message>) {
        let from = self.spot();
        let (app, task) = change(self);
        let leaving = app.leaving(from);
        (app, Task::batch([task, leaving]))
    }
}
