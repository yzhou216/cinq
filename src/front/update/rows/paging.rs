// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Moving by half a page or a whole page, with the keys of Vim
//!
//! The update cannot tell how many rows the cue list shows, which depends
//! on the window and on how far the long names wrap, so a widget operation
//! measures the list as it is laid out, and the app keeps the measure for
//! the keys that follow at once.  The list then scrolls by the rows that the
//! selection moves, as Vim scrolls the window with its cursor, so that the
//! selection keeps its place on the screen.  The measure holds where each row
//! starts, which the list tells, so that the rows that a long name wraps count
//! for their own height, and a search finds the row at a place, whatever the
//! number of rows.  The help page scrolls by the same measure, in lines.

mod geometry;
pub(super) mod kept;
mod shape;
pub(in crate::front::update) mod viewport;

use iced::{Task, advanced::widget::operate, widget::operation};

use crate::front::{App, MAIN_SIZE, Message, Report, layout, message::Page};
#[cfg(test)]
pub(in crate::front::update) use geometry::rows;
pub(in crate::front::update) use geometry::{Landing, help_offset, landing};
use kept::Measured;
use viewport::{Shape, Viewport};

impl App {
    /// Scrolls the cue list by a page and moves the selection to where
    /// that puts it.  A count before the keys of a half page sets how many
    /// rows it moves, which the next half pages keep, as the count sets
    /// Vim's `'scroll'`, while a count before the keys of a whole page
    /// counts the pages.
    pub(in crate::front::update) fn paged(
        self,
        page: Page,
        count: Option<usize>,
    ) -> (Self, Task<Message>) {
        let scroll = self.scrolling(page, count);
        let (rows, current, from) = (self.row_count(), self.row(), self.spot());
        Self {
            navigation: self.navigation.with_scroll(scroll),
            ..self
        }
        .landing(
            move |row| Message::Report(Report::Landed { from, row }),
            move |shape| landing(page, count, scroll, shape, rows, current),
        )
    }

    /// Scrolls the help page by a page of the window it is open in.  The
    /// count of a half page sets its lines, shared with the cue list, and
    /// the count of a whole page is its pages.  The page is as tall as the
    /// main window while it is laid out too late to be measured, as it is
    /// when it has just opened.
    pub(in crate::front::update) fn help_paged(
        self,
        page: Page,
        count: Option<usize>,
    ) -> (Self, Task<Message>) {
        let scroll = self.scrolling(page, count);
        let by = move |view: f32| {
            operation::scroll_by(layout::HELP, help_offset(page, count, scroll, view))
        };
        let (shown, window) = self.help_heights();
        let task = if let Some(view) = shown {
            by(view)
        } else {
            let window = window.unwrap_or(MAIN_SIZE.height);
            operate(Viewport::of(layout::HELP))
                .collect()
                .then(move |shapes| by(shapes.first().map_or(window, |shape| shape.view)))
        };
        // The answer keeps the height in view
        let measure = operate(Viewport::of(layout::HELP))
            .map(|shape| Message::Report(Report::Measured(Measured::Help(shape.view))));
        (
            Self {
                navigation: self.navigation.with_scroll(scroll),
                ..self
            },
            task.chain(measure),
        )
    }

    /// Returns the rows of a half page once `count` is typed before the keys
    /// of `page`, the count of a whole page being no such setting
    fn scrolling(&self, page: Page, count: Option<usize>) -> Option<usize> {
        count
            .filter(|_| page.is_half())
            .or(self.navigation.scroll())
    }
}

/// Measures the scrollable `id`, which holds the rows, as it is laid out,
/// then scrolls it to where `land` puts it for that shape and reports the row
/// that `land` puts the selection on with the message that `arrive` makes.
/// The first page key after a mouse scroll measures first, and its selection
/// arrives with the next message.
fn measured(
    id: &'static str,
    arrive: impl Fn(usize) -> Message + Send + 'static,
    land: impl Fn(Shape) -> Option<Landing> + Send + 'static,
) -> Task<Message> {
    operate(Viewport::of(id)).then(move |shape| {
        land(shape).map_or_else(Task::none, |landing| {
            kept::scroll(id, landing.offset).chain(Task::done(arrive(landing.row)))
        })
    })
}
