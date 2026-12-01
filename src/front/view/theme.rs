// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Colors of modus-vivendi, the dark theme of the Modus themes for Emacs
//!
//! Every value below is a named color of modus-vivendi, which keeps the
//! background pure black.  Every color is opaque, and the theme assigns them
//! to the roles that iced's own widget styles draw with, so the widgets keep
//! their default look.  The roles carry the meanings common to interfaces:
//! blue marks what comes next or is chosen, green what runs, yellow what
//! needs a look, and red what failed or stops everything.
//!
//! The exceptions are [`button`], since iced draws disabled buttons half
//! transparent, so buttons get a style of their own, which [`go`] and
//! [`panic`](fn@panic) paint green and red, [`field`], since iced has no
//! style for a field that holds a mistake and draws the border of a field
//! that has the keyboard no thicker than any other, [`line()`], which drops
//! the border of the search line so that it fits the status bar, and
//! [`LINK`], [`SELECTION`], [`HINT_BACKGROUND`], and [`HINT_TEXT`], since
//! iced has no role for links, for the selected row of a table, or for the
//! labels of hint mode.  On that row the blue, green, and red state words
//! read at 4.5:1 and not at 7:1, since no blue, green, or red of
//! modus-vivendi reaches 7:1 there, and the words carry the meaning, so that
//! the color is never the only sign.

mod palette;
mod styles;
#[cfg(test)]
mod tests;

pub use palette::modus_vivendi;
pub(super) use palette::{BLUE_COOLER, HINT_BACKGROUND, HINT_TEXT, LINK, PALETTE, SELECTION};
pub(super) use styles::{
    FOCUS_WIDTH, button, danger, field, focused, go, go_without_cues, line, panic,
};
