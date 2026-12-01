// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn motion_that_cannot_move_does_nothing() {
    let first = show(Some(CueId(1)));
    let last = show(Some(CueId(12)));
    [(first, Previous), (last, Next)]
        .into_iter()
        .for_each(|(app, motion)| {
            let selected = app.navigation.selected();
            let app = across(across(app, Cut, motion, None), Copy, motion, Some(3));
            assert_eq!(rows(&app).len(), 12);
            assert_eq!(app.navigation.selected(), selected);
            assert!(app.workspace.latest_change().is_none());
            assert!(pasted(app).is_empty(), "the clipboard stayed empty");
        });
}

#[test]
fn no_selection_does_nothing() {
    let none = across(show(None), Cut, Next, None);
    assert_eq!(rows(&none).len(), 12);
    let none = across(show(None), Copy, Next, None);
    assert!(pasted(none).is_empty());
}

#[test]
fn show_mode_lets_copying_over_a_motion_act() {
    let copied = across(locked(show(Some(CueId(4)))), Copy, Previous, Some(2));
    assert_eq!(copied.navigation.selected(), Some(CueId(2)));
    assert_eq!(rows(&copied).len(), 12);
    assert!(copied.workspace.latest_change().is_none());
    assert_eq!(pasted(copied), ["2", "3", "4"]);
}

#[test]
fn keys_of_vi_copy_over_a_motion_in_show_mode_but_cut_nothing() {
    let cut = typing(locked(show(Some(CueId(4)))), "d j");
    assert_eq!(rows(&cut).len(), 12);
    assert_eq!(cut.navigation.selected(), Some(CueId(4)));
    assert!(cut.typing.keys().is_empty());
    let copied = typing(cut, "y G");
    assert_eq!(rows(&copied).len(), 12);
    assert_eq!(
        pasted(copied),
        ["4", "5", "6", "7", "8", "9", "10", "11", "12"]
    );
}
