// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn keys_of_vi_cut_and_copy_over_a_motion_with_counts_on_both_sides() {
    let cut = typing(show(Some(CueId(2))), "d j");
    assert_eq!(rows(&cut), [1, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    assert!(cut.typing.keys().is_empty());
    let cut = typing(show(Some(CueId(2))), "2 d 3 j");
    assert_eq!(rows(&cut), [1, 9, 10, 11, 12]);
    let cut = typing(show(Some(CueId(5))), "d G");
    assert_eq!(rows(&cut), [1, 2, 3, 4]);
    let cut = typing(show(Some(CueId(5))), "d 3 G");
    assert_eq!(rows(&cut), [1, 2, 6, 7, 8, 9, 10, 11, 12]);
    let cut = typing(show(Some(CueId(5))), "d g g");
    assert_eq!(rows(&cut), (6..=12).collect::<Vec<_>>());
    let copied = typing(show(Some(CueId(5))), "y k");
    assert_eq!(copied.navigation.selected(), Some(CueId(4)));
    assert_eq!(rows(&copied).len(), 12);
}

#[test]
fn operator_typed_halfway_shows_in_the_keys_and_acts_only_when_complete() {
    let app = typing(show(Some(CueId(2))), "2 d");
    assert_eq!(app.typing.keys().len(), 2);
    let app = typing(app, "3");
    assert_eq!(app.typing.keys().len(), 3);
    assert_eq!(rows(&app).len(), 12);
    let app = typing(app, "j");
    assert!(app.typing.keys().is_empty());
    assert_eq!(rows(&app).len(), 12 - 7);
}

#[test]
fn operator_dropped_by_a_stray_key_cuts_nothing() {
    let app = typing(show(Some(CueId(2))), "d w j");
    assert_eq!(rows(&app).len(), 12);
    assert_eq!(app.navigation.selected(), Some(CueId(3)));
}

#[test]
fn help_page_ignores_an_operator_with_its_motion() {
    let app = helping(show(Some(CueId(2))));
    let app = typing(app, "d j");
    assert_eq!(rows(&app).len(), 12);
    assert_eq!(app.navigation.selected(), Some(CueId(2)));
}

#[test]
fn cutting_or_deleting_the_standby_cue_moves_standby_to_the_cue_that_takes_its_place() {
    let standby = |app: &App| app.workspace.lists()[0].standby;
    let first = || show(Some(CueId(1)));
    assert_eq!(standby(&first()), Some(CueId(1)));
    let cut = across(first(), Cut, Next, None);
    assert_eq!(standby(&cut), Some(CueId(3)));
    let deleted = across(first(), Delete, Next, None);
    assert_eq!(standby(&deleted), Some(CueId(3)));
    let one = first().handled(Message::Cut(1)).0;
    assert_eq!(standby(&one), Some(CueId(2)));
    let several = first().handled(Message::Delete(3)).0;
    assert_eq!(standby(&several), Some(CueId(4)));
    // Standby on the last cue has nothing below it to move to
    let last = show(Some(CueId(12)))
        .handled(Message::StandbySelected)
        .0
        .handled(Message::Cut(1))
        .0;
    assert_eq!(standby(&last), None);
}

#[test]
fn an_operator_typed_halfway_is_dropped_when_the_keyboard_goes_to_another_window_and_back() {
    let waiting = typing(show(Some(CueId(4))), "d");
    assert_eq!(waiting.typing.keys().len(), 1);
    let (back, _) = waiting.next(Message::Report(Report::WindowFocused(
        iced::window::Id::unique(),
    )));
    assert!(back.typing.keys().is_empty());
    assert_eq!(rows(&typing(back, "j")).len(), 12);
}
