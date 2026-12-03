// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Navigation;
use crate::{
    back::{CueId, CueList, Workspace},
    testing::audio,
};

fn two_lists() -> Workspace {
    Workspace::new(vec![
        CueList::new("Main", vec![audio(1), audio(2)]),
        CueList::new("Preshow", vec![audio(20)]),
    ])
}

#[test]
fn selection_in_another_list_is_not_selected_here() {
    let workspace = two_lists();
    let navigation = Navigation::default().with_selected(Some(CueId(20)));
    assert_eq!(
        (navigation.selected(), navigation.selected_here(&workspace)),
        (Some(CueId(20)), None)
    );
}

#[test]
fn selecting_a_cue_shows_the_list_that_holds_it() {
    let workspace = two_lists();
    let navigation = Navigation::default().with_selection(CueId(20), &workspace);
    assert_eq!(
        (navigation.list(), navigation.selected_here(&workspace)),
        (1, Some(CueId(20)))
    );
}

#[test]
fn selecting_a_cue_that_is_gone_keeps_the_list() {
    let workspace = two_lists();
    let navigation = Navigation::default()
        .in_list(1, None)
        .with_selection(CueId(99), &workspace);
    assert_eq!(
        (navigation.list(), navigation.selected_here(&workspace)),
        (1, None)
    );
}

#[test]
fn list_stays_within_the_lists_that_are_left() {
    let on_second = Navigation::default().in_list(1, None);
    assert_eq!(on_second.clamped(1).list(), 0);
    assert_eq!(Navigation::default().in_list(1, None).clamped(2).list(), 1);
    assert_eq!(Navigation::default().in_list(1, None).clamped(0).list(), 0);
}

#[test]
fn switching_list_takes_the_selection_along() {
    let workspace = two_lists();
    let navigation = Navigation::default()
        .with_selected(Some(CueId(1)))
        .in_list(1, Some(CueId(20)));
    assert_eq!(
        (navigation.list(), navigation.selected_here(&workspace)),
        (1, Some(CueId(20)))
    );
}
