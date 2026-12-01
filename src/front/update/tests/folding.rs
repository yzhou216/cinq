// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    collapsed::{closed, collapsed, folded, selected},
    *,
};
use crate::front::message::Fold;

/// Returns the show with every group open and cue `id` selected
fn open(id: u32) -> App {
    after(
        folded(collapsed(1), Fold::OpenAll),
        [Message::Select(CueId(id))],
    )
}

#[test]
fn closing_from_a_cue_closes_the_group_that_holds_it_and_selects_the_group() {
    let app = folded(open(5), Fold::Close);
    assert!(closed(&app, 4) && !closed(&app, 2));
    assert_eq!(selected(&app), Some(4));
}

#[test]
fn closing_an_open_group_closes_that_group() {
    let app = folded(open(4), Fold::Close);
    assert!(closed(&app, 4) && !closed(&app, 2));
    assert_eq!(selected(&app), Some(4));
}

#[test]
fn closing_a_closed_group_closes_the_group_around_it() {
    let app = folded(folded(open(4), Fold::Close), Fold::Close);
    assert!(closed(&app, 2) && closed(&app, 4));
    assert_eq!(selected(&app), Some(2));
}

#[test]
fn closing_a_cue_outside_every_group_changes_nothing() {
    let app = folded(open(1), Fold::Close);
    assert!(!closed(&app, 2) && !closed(&app, 4));
    assert_eq!(selected(&app), Some(1));
}

#[test]
fn opening_a_cue_or_an_open_group_changes_nothing() {
    let cue = folded(open(5), Fold::Open);
    let group = folded(open(2), Fold::Open);
    assert!(!closed(&cue, 2) && !closed(&cue, 4));
    assert!(!closed(&group, 2) && !closed(&group, 4));
    assert_eq!((selected(&cue), selected(&group)), (Some(5), Some(2)));
}

#[test]
fn toggling_closes_an_open_group_and_opens_a_closed_one() {
    let shut = folded(open(4), Fold::Toggle);
    assert!(closed(&shut, 4));
    let again = folded(shut, Fold::Toggle);
    assert!(!closed(&again, 4));
    assert_eq!(selected(&again), Some(4));
}

#[test]
fn flipping_a_group_collapses_an_open_one_and_expands_a_closed_one() {
    let shut = after(open(1), [Message::FlipGroup(CueId(4))]);
    assert!(closed(&shut, 4) && !closed(&shut, 2));
    let again = after(shut, [Message::FlipGroup(CueId(4))]);
    assert!(!closed(&again, 4));
}

#[test]
fn flipping_a_group_that_holds_the_selection_moves_it_to_the_group() {
    let app = after(open(5), [Message::FlipGroup(CueId(2))]);
    assert!(closed(&app, 2));
    assert_eq!(selected(&app), Some(2));
}

#[test]
fn flipping_a_cue_that_is_no_group_changes_nothing() {
    let app = after(open(1), [Message::FlipGroup(CueId(3))]);
    assert!(!closed(&app, 2) && !closed(&app, 4));
    assert_eq!(selected(&app), Some(1));
}
