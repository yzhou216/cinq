// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrolling the rows so that the selected row stays in view, along
//! with a few rows around it
//!
//! The list measures the selected row as it is laid out, so a row that a
//! long name wraps onto two lines scrolls into view as surely as any other.
//! Measuring and scrolling happen in one operation, which iced carries out
//! before it draws the next frame.

use iced::{
    Rectangle, Task, Vector,
    advanced::widget::{
        Id, operate,
        operation::{Operation, Outcome, Scrollable, scrollable},
    },
    widget::operation::{self, AbsoluteOffset, RelativeOffset},
};

use crate::front::{App, Message, layout, stepping::reveal};

/// Rows that the cue list keeps in view above and below the selected cue,
/// as far as the list has room, so that the cues next to it stay in sight,
/// such as those that come next as GO moves the selection down the list
const MARGIN_ROWS: f32 = 3.0;

impl App {
    /// The first cue snaps the list back to its start, as the window opened
    /// it, since the row itself begins a separator below the start.  A cue
    /// that a collapsed group hides comes out of it first, since the
    /// selection is never hidden.
    pub(in crate::front::update) fn revealed(self) -> (Self, Task<Message>) {
        // Scrolling moves the list away from the shape kept
        let app = self.with_selection_unhidden().remeasured();
        let (id, row) = (app.scrollable(), app.row());
        let task = match row {
            Some(0) => operation::snap_to(id, RelativeOffset::START),
            Some(_) => operate(Locate::new(id, layout::SELECTED, showing_selected)).discard(),
            None => Task::none(),
        };
        let measure = app.measure_rows();
        (app, task.chain(measure))
    }

    /// Applies `change`, and brings the selection into view only if the
    /// change moved it, so that a change that leaves the selection where it
    /// was leaves the list where it was too
    pub(in crate::front::update) fn revealing_a_move(
        self,
        change: impl FnOnce(Self) -> Self,
    ) -> (Self, Task<Message>) {
        let selected = self.navigation.selected();
        let app = change(self);
        if app.navigation.selected() == selected {
            (app, Task::none())
        } else {
            app.revealed()
        }
    }
}

/// Operation that finds a scrollable and a container by identity, and
/// scrolls the scrollable to the offset that `offset` chooses to show the
/// container.  `offset` takes the top and height of the container within
/// the content, how far the content has scrolled, and the height in view.
pub(in crate::front::update) struct Locate {
    scrollable: &'static str,
    container: &'static str,
    offset: fn(f32, f32, f32, f32) -> Option<f32>,
    /// Top of the list content, how far the list has scrolled, and the
    /// height of the part in view
    list: Option<(f32, f32, f32)>,
    target: Option<Rectangle>,
}

impl Locate {
    pub(in crate::front::update) fn new(
        scrollable: &'static str,
        container: &'static str,
        offset: fn(f32, f32, f32, f32) -> Option<f32>,
    ) -> Self {
        Self {
            scrollable,
            container,
            offset,
            list: None,
            target: None,
        }
    }
}

impl Operation for Locate {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        if id == Some(&Id::new(self.scrollable)) {
            self.list = Some((content_bounds.y, translation.y, bounds.height));
        }
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new(self.container)) {
            self.target = Some(bounds);
        }
    }

    fn finish(&self) -> Outcome<()> {
        let (Some((origin, scrolled, height)), Some(target)) = (self.list, self.target) else {
            return Outcome::None;
        };
        let offset = (self.offset)(target.y - origin, target.height, scrolled, height);
        scrolled_to(self.scrollable, offset)
    }
}

/// Returns where the rows scroll to in order to show the selected row and
/// its margin of rows
pub(in crate::front::update) fn showing_selected(
    top: f32,
    row: f32,
    scrolled: f32,
    height: f32,
) -> Option<f32> {
    let margin = (MARGIN_ROWS * row).min(((height - row) / 2.0).max(0.0));
    let span = Span {
        top,
        height: row,
        margin,
    };
    scrolling_to(span, scrolled, height)
}

/// Returns the operation that scrolls the scrollable to `offset`, or to its
/// start when `offset` lies above it, and that does nothing without an offset
pub(in crate::front::update) fn scrolled_to(
    scrollable: &'static str,
    offset: Option<f32>,
) -> Outcome<()> {
    offset.map_or(Outcome::None, |offset| {
        let to = AbsoluteOffset {
            x: None,
            y: Some(offset.max(0.0)),
        };
        Outcome::Chain(Box::new(scrollable::scroll_to(Id::new(scrollable), to)))
    })
}

/// Selected row, and the margin that the list keeps above and below it
#[derive(Clone, Copy)]
pub(in crate::front::update) struct Span {
    pub(in crate::front::update) top: f32,
    pub(in crate::front::update) height: f32,
    pub(in crate::front::update) margin: f32,
}

/// Returns where the rows scroll to in order to show the row of `span`
/// and its margin: as little as it can, but to the middle of the view when
/// the row lies far outside it, and `None` when it is in view.  The rule is
/// the one of Vim's `update_topline` and `scroll_cursor_bot` (src/move.c,
/// `:help scroll-cursor`), read in rows of the view with the margin as
/// `scrolloff`.  Above the view, a row centers once its top, less the margin,
/// lies half the view less one row above the top of the view, and at least
/// two rows.  Below it, the row centers once its bottom lies more than half
/// the view plus a row past the bottom of the view, whatever the margin.
pub(in crate::front::update) fn scrolling_to(
    span: Span,
    scrolled: f32,
    height: f32,
) -> Option<f32> {
    let Span {
        top,
        height: row,
        margin,
    } = span;
    let (top, bottom) = (top - margin, top + row + margin);
    let half = ((height / row / 2.0).floor() - 1.0).max(2.0) * row;
    let far_above = scrolled - top >= half;
    let far_below = bottom - margin - (scrolled + height) > height / 2.0 + row;
    // Centering a row taller than the view would hide both its ends
    if (far_above || far_below) && row <= height {
        Some((top + bottom - height) / 2.0)
    } else {
        reveal(top, bottom, scrolled, height)
    }
}
