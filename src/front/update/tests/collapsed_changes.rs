// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    collapsed::{closed, collapsed, selected},
    operators::rows,
    *,
};
use crate::back::Command;

fn in_sight(app: &App) -> bool {
    app.navigation
        .selected()
        .is_some_and(|id| app.current().groups().hiding(id).is_empty())
}

#[test]
fn paste_below_a_collapsed_group_leaves_it_closed_and_undo_goes_back_to_it() {
    let copied = typing(collapsed(7), "y y k");
    let pasted = typing(copied, "p");
    assert_eq!(rows(&pasted).len(), 9);
    assert_eq!(rows(&pasted)[..6], [1, 2, 3, 4, 5, 6]);
    assert!(closed(&pasted, 2) && in_sight(&pasted));
    let undone = typing(pasted, "u");
    assert_eq!(rows(&undone), [1, 2, 3, 4, 5, 6, 7, 8]);
    assert!(closed(&undone, 2));
    assert_eq!(selected(&undone), Some(2));
}

#[test]
fn undo_and_redo_of_deleting_a_collapsed_group_keep_it_closed_and_in_sight() {
    let deleted = typing(collapsed(2), "d d");
    assert_eq!(rows(&deleted), [1, 7, 8]);
    let undone = typing(deleted, "u");
    assert_eq!(rows(&undone), [1, 2, 3, 4, 5, 6, 7, 8]);
    assert!(closed(&undone, 2) && closed(&undone, 4) == closed(&collapsed(1), 4));
    assert!(in_sight(&undone));
    let redone = typing(undone, "Control+r");
    assert_eq!(rows(&redone), [1, 7, 8]);
    assert!(in_sight(&redone));
}

#[test]
fn go_on_a_collapsed_group_that_is_standby_leaves_the_selection_in_sight() {
    let standing = collapsed(2).send(Command::Standby {
        list: 0,
        cue: Some(CueId(2)),
    });
    let app = after(standing, [Message::Go]);
    assert!(in_sight(&app), "selected {:?}", selected(&app));
    assert!(closed(&app, 2));
}

#[test]
fn redo_of_an_indent_into_a_group_that_is_closed_again_opens_it() {
    let indented = typing(collapsed(7), "> >");
    assert_eq!(selected(&indented), Some(7));
    let undone = typing(indented, "u");
    let shut = typing(typing(undone, "k"), "z c");
    assert_eq!(selected(&shut), Some(2));
    assert!(closed(&shut, 2));
    let redone = typing(shut, "Control+r");
    assert!(in_sight(&redone), "selected {:?}", selected(&redone));
}

#[test]
fn pasting_a_cut_collapsed_group_selects_a_row_in_sight() {
    let cut = typing(collapsed(2), "x");
    assert_eq!(rows(&cut), [1, 7, 8]);
    let pasted = typing(cut, "p");
    assert_eq!(rows(&pasted).len(), 8);
    assert!(in_sight(&pasted), "selected {:?}", selected(&pasted));
}

#[test]
fn deleting_the_cue_above_a_collapsed_group_selects_the_group() {
    let app = typing(collapsed(1), "d d");
    assert_eq!(selected(&app), Some(2));
    assert!(closed(&app, 2) && in_sight(&app));
}
