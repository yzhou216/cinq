// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Warnings of the sidebar: a header that counts them and the first few,
//! each of which selects what it is about when pressed

mod sources;

use iced::{
    Element, Fill, Theme,
    widget::{column, text, text::Wrapping},
};

use super::super::{SPACING, button, warnings};
use crate::front::{App, Message};
pub(super) use sources::lines;

/// Most warnings that the sidebar lists, so that the Default device list
/// below them stays in view, the rest being counted in a line of their own
const WARNINGS: usize = 3;

/// A line of the list, which becomes an element only when it is shown, so
/// that the lines that are counted and left out cost no widget
pub(super) enum Line {
    /// Text in the color of a warning or a fault
    Plain(String, fn(&Theme) -> text::Style),
    /// Text that answers its message when pressed
    Press(String, Message),
}

impl Line {
    fn element(self) -> Element<'static, Message> {
        match self {
            Self::Plain(told, style) => text(told).style(style).into(),
            Self::Press(told, message) => pressing(told, message),
        }
    }
}

pub(super) fn header(app: &App) -> Element<'_, Message> {
    let count = warnings(app);
    text(format!("Warnings ({count})"))
        .style(if count > 0 {
            text::warning
        } else {
            text::default
        })
        .into()
}

pub(super) fn list(app: &App) -> Option<Element<'_, Message>> {
    let (shown, left) = limited(lines(app));
    let more: Option<Element<'static, Message>> =
        (left > 0).then(|| text(format!("and {left} more")).style(text::warning).into());
    (!shown.is_empty()).then(|| {
        column(shown.into_iter().map(Line::element).chain(more))
            .spacing(SPACING)
            .into()
    })
}

/// Returns a warning that `message` answers when it is pressed.  A word that
/// no space breaks, as the ID of a device is, breaks within itself rather than
/// being cut.
fn pressing(told: String, message: Message) -> Element<'static, Message> {
    button(text(told).wrapping(Wrapping::WordOrGlyph))
        .on_press(message)
        .width(Fill)
        .into()
}

/// Splits `warnings` into the first that the sidebar lists and how many it
/// leaves out, which is never exactly one, since the line that counts it
/// takes as much room as the warning does.  Only the first few are kept, and
/// the rest are counted in the same pass.
pub(super) fn limited<T>(warnings: impl IntoIterator<Item = T>) -> (Vec<T>, usize) {
    let mut warnings = warnings.into_iter();
    let head: Vec<T> = warnings.by_ref().take(WARNINGS + 1).collect();
    let total = head.len() + warnings.count();
    let shown = if total == WARNINGS + 1 {
        total
    } else {
        WARNINGS
    };
    (
        head.into_iter().take(shown).collect(),
        total.saturating_sub(shown),
    )
}
