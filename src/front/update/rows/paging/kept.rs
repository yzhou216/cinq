// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The last measures of the rows in the main window and of the help page
//!
//! Measuring goes through the widget tree and so comes back a frame late.
//! Page keys that follow one another within that frame would each read the
//! list as it was before the earlier ones scrolled it, and move less than
//! their step.  The app therefore keeps what the latest measure found, lets
//! a landing use it at once and update it with where it scrolled to, and
//! measures again to correct it.  The first drawing of the window measures
//! the list, as does the first drawing after each change that makes the
//! measure out of date, such as a resize, so that a key finds one kept.  A
//! key that still finds nothing kept measures the list first.
//!
//! The wheel and the scroll bar move the list with no message that could
//! measure it, and measuring after each notch would rebuild the whole
//! window twice more for it.  Such a move only marks the measure kept as
//! moved away from, so that the next key measures the list first, as it
//! does when nothing is kept, and no earlier answer replaces the measure.

mod landing;
mod staleness;

use iced::{
    Task,
    widget::operation::{self, AbsoluteOffset},
};

use super::viewport::Shape;
use crate::front::{App, Message, update::Rows};

/// What a measure found, which the answer to it brings back
#[derive(Debug, Clone)]
pub enum Measured {
    /// Shape of the rows, as the measure numbered `serial` found it, for
    /// the rows and the number of them that it held
    Rows {
        serial: u64,
        rows: Rows,
        count: usize,
        shape: Shape,
    },
    /// Height of the help page in view
    Help(f32),
}

/// What the app keeps of the latest measures
#[derive(Debug, Default, Clone, Copy)]
pub struct Measures {
    rows: Option<Kept>,
    /// Height of the part of the help page in view
    help: Option<f32>,
    /// Height of the main window, to take the help page as tall as it
    /// while no measure of it is kept
    window: Option<f32>,
    /// Number of the latest measure that was asked for, which the answers
    /// to earlier ones fall short of
    serial: u64,
    /// Whether the mouse may have scrolled the rows since the measure kept
    moved: bool,
}

impl Measures {
    #[cfg(test)]
    pub(in crate::front::update) fn serial(self) -> u64 {
        self.serial
    }
}

/// Shape of the rows that were measured, for the rows and the number of them
/// that they held, since other rows or a change in their number makes the
/// measure out of date
#[derive(Debug, Clone, Copy)]
struct Kept {
    rows: Rows,
    count: usize,
    shape: Shape,
}

impl App {
    /// Returns whether a measure holds for the rows in view now
    fn fits(&self, kept: Kept) -> bool {
        (kept.rows, kept.count) == (self.rows(), self.row_count())
    }

    fn with_measures(self, change: impl FnOnce(Measures) -> Measures) -> Self {
        Self {
            measures: change(self.measures),
            ..self
        }
    }
}

pub(super) fn scroll(id: &'static str, offset: f32) -> Task<Message> {
    operation::scroll_to(
        id,
        AbsoluteOffset {
            x: None,
            y: Some(offset),
        },
    )
}
