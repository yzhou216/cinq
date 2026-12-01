// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Help page, which lists every action that has a key and fills the window
//!
//! The keys of the next and previous cue scroll it, and those of the first
//! and last cue go to its top and its bottom.

mod notes;
mod table;
#[cfg(test)]
mod tests;
mod texts;

use iced::{
    Element, Fill,
    widget::{column, container, responsive, scrollable, text},
};
use notes::{bottom, top};
use table::{bindings, names_fit};

use super::{HELP, SPACING, cue_table::SCROLL_BAR};
use crate::front::{App, Message};

/// Widest that the paragraphs of the page grow, so that their lines stay easy to
/// read in a window that the page fills
const WIDTH: f32 = 960.0;

/// Widest that the table of keys grows, which is wider than the paragraphs
/// since its descriptions wrap in half of that, but not so wide that a key
/// lies far from its name in a window that the page fills
const TABLE_WIDTH: f32 = 1.5 * WIDTH;

pub(super) fn view(app: &App) -> Element<'_, Message> {
    responsive(move |window| page(app, window.width)).into()
}

fn page(app: &App, window: f32) -> Element<'_, Message> {
    let keymap = &app.config.keymap;
    let room = (window - 2.0 * SPACING - SCROLL_BAR).min(TABLE_WIDTH);
    let bindings = container(bindings(keymap, names_fit(keymap, room)))
        .width(Fill)
        .max_width(TABLE_WIDTH);
    let page = column![prose(top(keymap)), bindings, prose(bottom(app))].spacing(SPACING);
    let scrolling = scrollable(page)
        .id(HELP)
        .spacing(0)
        .width(Fill)
        .height(Fill);
    // Below the page rather than on it, so that it is in view however far
    // the page has scrolled from the link
    let problem = app
        .problems
        .link
        .as_deref()
        .map(|why| container(text(why)).max_width(WIDTH).into());
    let parts = column![scrolling].extend(problem).spacing(SPACING);
    container(parts).padding(SPACING).into()
}

fn prose<'a>(part: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(part).width(Fill).max_width(WIDTH).into()
}
