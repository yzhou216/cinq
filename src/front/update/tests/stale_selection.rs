// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    output_editing::on,
    output_rows::{ALL, at},
    *,
};
use crate::front::keymap::Action;

#[test]
fn a_click_on_a_cue_that_is_gone_leaves_the_selection_alone() {
    let (clicked, _) = show(Some(CueId(4))).handled(Message::Select(CueId(999)));
    assert_eq!(clicked.navigation.selected(), Some(CueId(4)));
}

#[test]
fn flipping_a_group_that_is_gone_changes_nothing() {
    let (flipped, _) = show(Some(CueId(4))).handled(Message::FlipGroup(CueId(999)));
    assert_eq!(flipped.navigation.selected(), Some(CueId(4)));
    assert!(flipped.workspace.latest_change().is_none());
}

#[test]
fn a_refused_delete_of_every_output_leaves_the_selection_where_it_was() {
    let app = on(ALL.len());
    let (refused, _) = app.handled(Message::Across(Action::Delete, Action::First, None));
    assert_eq!(refused.workspace.outputs().len(), ALL.len());
    assert_eq!(at(&refused), ALL.len());
}
