// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Table of the actions that have a key, with its width rules

use iced::{
    Element, Fill,
    widget::{table, text},
};
use unicode_width::UnicodeWidthStr;

use super::super::{char_width, cue_table::CELL_SPACE, widest};
use crate::front::{
    Message,
    keymap::{Action, Keymap},
};

/// Space above and below the text of each row of the table, closer than in
/// the cue list, so that the page fits the window without scrolling
const ROW_GAP: f32 = 2.0;

/// Columns that the descriptions keep beside the keys and the names in the
/// configuration file, so that most of them wrap to two lines or fewer
const DESCRIPTION_ROOM: f32 = 40.0;

/// Returns the table of the actions that have a key, with the names that the
/// configuration file gives them where `names` is set
pub(super) fn bindings(keymap: &Keymap, names: bool) -> Element<'_, Message> {
    let keys = table::column(text("Keys"), |action: Action| text(keymap.listed(action)));
    let actions =
        table::column(text("Action"), |action: Action| text(action.description())).width(Fill);
    let named = table::column(text("Name in config.toml"), |action: Action| {
        text(action.name())
    });
    table::table(
        [keys, actions].into_iter().chain(names.then_some(named)),
        bound(keymap),
    )
    .padding_y(ROW_GAP)
    .into()
}

/// Returns whether a table in `room` pixels keeps its column of names in
/// the configuration file, which it does while the descriptions keep
/// [`DESCRIPTION_ROOM`] columns beside it and the keys, and cinq(5) lists the
/// names for any window that is too narrow
pub(super) fn names_fit(keymap: &Keymap, room: f32) -> bool {
    let widest = |title: &str, text: &dyn Fn(Action) -> String| {
        widest(bound(keymap).into_iter().map(text)).max(title.width())
    };
    let columns = widest("Keys", &|action| keymap.listed(action))
        + widest("Name in config.toml", &|action| action.name().to_owned());
    (columns as f32 + DESCRIPTION_ROOM) * char_width() + 3.0 * CELL_SPACE <= room
}

/// Returns the actions that the keymap binds to a key, in the order of the
/// page, since a row with no key would only crowd the page
pub(super) fn bound(keymap: &Keymap) -> Vec<Action> {
    Action::listed()
        .filter(|&action| keymap.key(action).is_some())
        .collect()
}
