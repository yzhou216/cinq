// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrolling the sidebar to the list that shows
//!
//! The lists lie at the top of a sidebar that scrolls when the window is low,
//! so a switch of list, by a key or by a jump to a cue of another list, can
//! leave the filled radio out of view.  The operation finds the entry that the
//! sidebar marks as current and scrolls to show it, as little as it can.

use iced::{Task, advanced::widget::operate};

use super::super::rows::scroll::Locate;
use crate::front::{App, layout, stepping::reveal};

impl App {
    /// Returns what the sidebar shows as current, which is a list or the
    /// outputs
    pub(in crate::front::update) fn shown_list(&self) -> (usize, bool) {
        (self.navigation.list(), self.navigation.outputs_shown())
    }
}

pub(in crate::front::update) fn reveal_current_list<T: Send + 'static>() -> Task<T> {
    operate(current()).discard()
}

fn current() -> Locate {
    Locate::new(layout::SIDEBAR_SCROLL, layout::CURRENT_LIST, showing_gap)
}

/// Returns where the sidebar scrolls to in order to show the current list,
/// where the gap of the column on each side keeps the whole radio in sight
fn showing_gap(top: f32, height: f32, scrolled: f32, view: f32) -> Option<f32> {
    reveal(
        top - layout::SPACING,
        top + height + layout::SPACING,
        scrolled,
        view,
    )
}

#[cfg(test)]
mod tests;
