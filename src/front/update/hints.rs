// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hint mode: every place that a click acts on bears a label of letters, and
//! typing a label acts as the click would
//!
//! The app keeps the labels and the letters typed, and draws the labels in one
//! layer over the window.  A letter that no label continues is ignored, so
//! that a slip never runs the letters after it as commands, while any key that
//! is no letter leaves the mode and does nothing else, apart from the keys of
//! GO and Panic, which act as everywhere and leave the mode, and Backspace,
//! which takes a letter back, or leaves the mode where none is typed, since
//! the key of the mode is a letter of the labels in the vi keymap.  A click
//! leaves it too, and so do a turn of the wheel, a resize of the window, a
//! start or an end of a run of the Active list, and a warning that comes or
//! goes, since the labels would no longer lie on their places.

mod labels;
mod typing;

use iced::Task;

use super::App;
use crate::{
    back::CueId,
    front::{Message, Report, app::Hints, message::Site, view::hint, warnings::warnings},
};
use labels::labels;

/// What the sidebar holds above the places that hint mode labels, which
/// decides where those places lie
#[derive(Debug, PartialEq)]
pub struct Above {
    active: Vec<CueId>,
    warnings: usize,
}

impl App {
    /// Turns hint mode on, which waits for the places that the widgets found,
    /// or turns it off
    pub(super) fn hinting(self) -> (Self, Task<Message>) {
        if self.typing.hints().is_some() {
            return (self.without_hints(), Task::none());
        }
        (
            Self {
                typing: self.typing.with_hints(Some(Hints::default())),
                ..self
            },
            hint::places().map(|places| Message::Report(Report::Hinted(places))),
        )
    }

    /// Gives the places that the widgets found a label each, unless hint mode
    /// went off while they were found
    pub(super) fn hinted(self, places: Vec<Site>) -> Self {
        if self.typing.hints().is_none() || places.is_empty() {
            return self.without_hints();
        }
        Self {
            typing: self.typing.with_hints(Some(Hints::of(
                labels(places.len()).into_iter().zip(places).collect(),
            ))),
            ..self
        }
    }

    pub(super) fn without_hints(self) -> Self {
        Self {
            typing: self.typing.with_hints(None),
            ..self
        }
    }

    /// Returns what the sidebar holds above the places that hint mode labels:
    /// the cues of the Active list, in its order, and the number of warnings,
    /// which move those places when a run starts or ends or a warning comes
    /// or goes
    pub(super) fn above_places(&self) -> Above {
        Above {
            active: self
                .workspace
                .active()
                .iter()
                .map(|active| active.id)
                .collect(),
            warnings: warnings(self),
        }
    }

    /// Turns hint mode off unless the sidebar still holds what it held
    /// `before`, which is nothing to compare when the mode was off, since the
    /// places below an entry that came or went lie elsewhere than the labels
    /// do
    pub(super) fn hints_after(self, before: Option<&Above>) -> Self {
        match before {
            Some(before) if self.typing.hints().is_some() && self.above_places() != *before => {
                self.without_hints()
            }
            _ => self,
        }
    }
}
