// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod keys;
mod motions;

use super::*;
use crate::front::keymap::Action::{self, Copy, Cut, Delete, First, Last, Next, Previous};

pub(super) fn rows(app: &App) -> Vec<u32> {
    crate::testing::ids(&app.workspace)
}

pub(super) fn across(app: App, operator: Action, motion: Action, count: Option<usize>) -> App {
    app.handled(Message::Across(operator, motion, count)).0
}

/// Leaves show mode, deletes every cue, then pastes the clipboard and
/// returns the numbers of the cues pasted, which keep their numbers since no
/// other cue holds them
fn pasted(app: App) -> Vec<String> {
    let app = after(
        app,
        [
            Message::ShowMode(false),
            Message::Select(CueId(1)),
            Message::Delete(12),
            Message::Paste(Place::After, 1),
        ],
    );
    app.workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| cue.number.clone())
        .collect()
}

#[test]
fn cutting_down_takes_the_rows_in_one_change_and_fills_the_clipboard_in_order() {
    let app = across(show(Some(CueId(4))), Cut, Next, Some(2));
    assert_eq!(rows(&app), [1, 2, 3, 7, 8, 9, 10, 11, 12]);
    // Cue that took the place of the first row cut
    assert_eq!(app.navigation.selected(), Some(CueId(7)));
    let undone = across(show(Some(CueId(4))), Cut, Next, Some(2)).handled(Message::Undo(1));
    assert_eq!(rows(&undone.0), (1..=12).collect::<Vec<_>>());
    assert_eq!(pasted(app), ["4", "5", "6"]);
}

#[test]
fn cutting_up_takes_the_rows_above_and_selects_the_cue_that_takes_their_place() {
    let app = across(show(Some(CueId(4))), Cut, Previous, Some(2));
    assert_eq!(rows(&app), [1, 5, 6, 7, 8, 9, 10, 11, 12]);
    assert_eq!(app.navigation.selected(), Some(CueId(5)));
    assert_eq!(pasted(app), ["2", "3", "4"]);
}

#[test]
fn cutting_to_the_last_cue_leaves_the_selection_on_the_new_last_one() {
    let app = across(show(Some(CueId(10))), Cut, Last, None);
    assert_eq!(rows(&app), (1..=9).collect::<Vec<_>>());
    assert_eq!(app.navigation.selected(), Some(CueId(9)));
    assert_eq!(pasted(app), ["10", "11", "12"]);
}

#[test]
fn cutting_to_the_first_cue_or_the_row_counted_goes_either_way() {
    let app = across(show(Some(CueId(3))), Cut, First, None);
    assert_eq!(rows(&app), (4..=12).collect::<Vec<_>>());
    assert_eq!(app.navigation.selected(), Some(CueId(4)));
    // Row 2 is above the selection on row 5, and row 8 below it
    let up = across(show(Some(CueId(5))), Cut, First, Some(2));
    assert_eq!(rows(&up), [1, 6, 7, 8, 9, 10, 11, 12]);
    let down = across(show(Some(CueId(5))), Cut, Last, Some(8));
    assert_eq!(rows(&down), [1, 2, 3, 4, 9, 10, 11, 12]);
    assert_eq!(down.navigation.selected(), Some(CueId(9)));
}

#[test]
fn copying_down_leaves_the_show_and_the_selection_alone() {
    let app = across(show(Some(CueId(4))), Copy, Next, Some(2));
    assert_eq!(rows(&app), (1..=12).collect::<Vec<_>>());
    assert_eq!(app.navigation.selected(), Some(CueId(4)));
    assert!(app.workspace.latest_change().is_none());
    assert_eq!(pasted(app), ["4", "5", "6"]);
}

#[test]
fn copying_up_selects_the_first_row_copied_as_vim_does() {
    let app = across(show(Some(CueId(4))), Copy, Previous, Some(2));
    assert_eq!(app.navigation.selected(), Some(CueId(2)));
    assert_eq!(rows(&app).len(), 12);
    assert_eq!(pasted(app), ["2", "3", "4"]);
    let to_first = across(show(Some(CueId(3))), Copy, First, None);
    assert_eq!(to_first.navigation.selected(), Some(CueId(1)));
}

#[test]
fn deleting_over_a_motion_leaves_the_clipboard_alone() {
    let copied = across(show(Some(CueId(2))), Copy, Next, None);
    let app = across(
        copied.handled(Message::Select(CueId(6))).0,
        Delete,
        Next,
        Some(1),
    );
    assert_eq!(rows(&app), [1, 2, 3, 4, 5, 8, 9, 10, 11, 12]);
    assert_eq!(pasted(app), ["2", "3"]);
}
