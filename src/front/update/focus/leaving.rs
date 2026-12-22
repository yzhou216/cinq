// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Taking the keyboard from a field when the place in view changes
//!
//! A field has no cue of its own: iced keeps its state by its place in the
//! window, so that the same field of the next cue would keep the keyboard, and
//! what is typed there would edit that cue.  [`App::next`] asks here after
//! every message, whatever its family, so that no path can miss it.

use iced::Task;

use super::unfocus;
use crate::front::{App, Message, Spot, update::ShowId};

/// Place in view, which tells a show from another, since cue identities
/// restart at one in each show
#[derive(Clone, Copy)]
pub(in crate::front::update) struct Place {
    show: ShowId,
    spot: Spot,
    searching: bool,
}

impl Place {
    /// Returns whether a field of the cue at `self` would be a field of
    /// another cue at `now`.  The search line has no cue, and keeps the
    /// keyboard while the selection follows its text.
    fn left(self, now: Self) -> bool {
        (self.show, self.spot) != (now.show, now.spot) && !(self.searching && now.searching)
    }
}

impl App {
    pub(in crate::front::update) fn place(&self) -> Place {
        Place {
            show: self.show.id(),
            spot: self.spot(),
            searching: self.typing.search().is_some(),
        }
    }

    /// Returns the task that takes the keyboard from the field that has it,
    /// if the place in view is no longer `from`, which [`App::place`] gave
    /// before the message
    pub(in crate::front::update) fn leaving(&self, from: Place) -> Task<Message> {
        if from.left(self.place()) {
            unfocus()
        } else {
            Task::none()
        }
    }
}
