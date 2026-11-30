// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::keyboard::{Key, key::Named};

use super::{one_list, press};
use crate::{
    back::{Cue, CueId, Kind},
    front::{App, Message, view},
};

pub(super) fn show(selected: Option<CueId>) -> App {
    let cue =
        |id: u32, number: &str, name: &str| Cue::new(CueId(id), number, Kind::Fade, name).build();
    let cues = vec![
        cue(1, "1", "Storm opening"),
        cue(2, "2", "Rain loop"),
        cue(3, "3", "Thunder"),
        cue(4, "4", "Storm end"),
        cue(5, "A5", "Wind"),
    ];
    one_list(cues, selected)
}

pub(super) fn opening(app: App, backward: bool) -> App {
    app.handled(Message::Search { backward }).0
}

fn opened_with(selected: Option<CueId>, backward: bool) -> App {
    opening(show(selected), backward)
}

pub(super) fn opened(selected: u32) -> App {
    opened_with(Some(CueId(selected)), false)
}

pub(super) fn opened_backward(selected: u32) -> App {
    opened_with(Some(CueId(selected)), true)
}

pub(super) fn typed(app: App, text: &str) -> App {
    app.handled(Message::Searching(text.to_owned())).0
}

fn warned(app: &App) -> bool {
    app.typing.search().is_some_and(|search| search.warned)
}

pub(super) fn landed(app: App) -> Option<u32> {
    app.navigation.selected().map(|cue| cue.0)
}

pub(super) fn searched(app: App, text: &str) -> App {
    typed(app, text).handled(Message::SearchAccepted).0
}

#[test]
fn search_selects_the_first_cue_below_the_selection_that_holds_the_text() {
    assert_eq!(landed(typed(opened(2), "storm")), Some(4));
    // Number counts, and wrapping goes back to the top
    assert_eq!(landed(typed(opened(1), "a5")), Some(5));
    assert_eq!(landed(typed(opened(5), "storm")), Some(1));
    assert_eq!(landed(typed(opened(5), "ra")), Some(2));
}

#[test]
fn search_goes_on_past_the_selection_and_ends_on_it_last_as_in_vim() {
    assert_eq!(landed(typed(opened(4), "STORM")), Some(1));
    assert_eq!(landed(typed(opened(1), "storm")), Some(4));
    // Selection alone holds it, so the search comes back to it
    assert_eq!(landed(typed(opened(5), "wind")), Some(5));
}

#[test]
fn search_up_the_list_selects_the_first_cue_above_the_selection_that_holds_the_text() {
    assert_eq!(landed(typed(opened_backward(4), "storm")), Some(1));
    assert_eq!(landed(typed(opened_backward(1), "storm")), Some(4));
    assert_eq!(landed(typed(opened_backward(3), "o")), Some(2));
    assert_eq!(landed(typed(opened_backward(5), "wind")), Some(5));
    assert!(
        opened_backward(2)
            .typing
            .search()
            .is_some_and(|s| s.backward)
    );
}

#[test]
fn search_looks_from_where_it_began_with_each_key_typed() {
    let typing = typed(opened(2), "t");
    assert_eq!(typing.navigation.selected(), Some(CueId(3)));
    let typing = typed(typing, "th");
    assert_eq!(typing.navigation.selected(), Some(CueId(3)));
    // Deleting a character searches again from the start, not from the match
    let typing = typed(typing, "t");
    assert_eq!(typing.navigation.selected(), Some(CueId(3)));
    let typing = typed(typing, "");
    assert_eq!(typing.navigation.selected(), Some(CueId(2)));
    assert!(typing.typing.search().is_some());
}

#[test]
fn enter_accepts_the_search_and_closes_the_line() {
    let (accepted, _) = typed(opened(2), "storm").handled(Message::SearchAccepted);
    assert!(accepted.typing.search().is_none());
    assert_eq!(
        (
            accepted.navigation.selected(),
            accepted.typing.searched().text.as_str()
        ),
        (Some(CueId(4)), "storm")
    );
    assert!(!accepted.typing.searched().backward);
    let (backward, _) = typed(opened_backward(2), "storm").handled(Message::SearchAccepted);
    assert!(backward.typing.searched().backward);
}

#[test]
fn backspace_on_an_empty_line_closes_it_and_gives_the_selection_back() {
    let typing = typed(opened(2), "w");
    assert_eq!(typing.navigation.selected(), Some(CueId(5)));
    let (closed, _) = typed(typing, "").handled(Message::Searching(String::new()));
    assert!(closed.typing.search().is_none());
    assert_eq!(closed.navigation.selected(), Some(CueId(2)));
    assert_eq!(closed.typing.searched().text, "");
}

#[test]
fn escape_closes_the_line_and_gives_the_selection_back() {
    let typing = typed(opened(2), "wind");
    assert_eq!(typing.navigation.selected(), Some(CueId(5)));
    let (closed, _) = typing.typed(press(Key::Named(Named::Escape)), false);
    assert!(closed.typing.search().is_none());
    assert_eq!(closed.navigation.selected(), Some(CueId(2)));
    assert_eq!(closed.typing.searched().text, "");
}

#[test]
fn escape_without_a_search_leaves_the_selection_alone() {
    let (panicked, _) = show(Some(CueId(3))).typed(press(Key::Named(Named::Escape)), false);
    assert_eq!(panicked.navigation.selected(), Some(CueId(3)));
    let (panicked, _) = show(None).typed(press(Key::Named(Named::Escape)), false);
    assert_eq!(panicked.navigation.selected(), None);
}

#[test]
fn search_with_no_match_leaves_the_selection_where_it_began_and_tells_so() {
    let typing = typed(opened(2), "w");
    assert_eq!(typing.navigation.selected(), Some(CueId(5)));
    let missed = typed(typing, "wz");
    assert_eq!(missed.navigation.selected(), Some(CueId(2)));
    assert!(warned(&missed));
    let (settled, _) = missed.handled(Message::SearchSettled);
    assert!(!warned(&settled));
    assert!(settled.typing.search().is_some());
    // Enter keeps the line open to tell so again
    let (entered, _) = settled.handled(Message::SearchAccepted);
    assert!(warned(&entered));
    assert_eq!(
        (
            entered.navigation.selected(),
            entered.typing.searched().text.as_str()
        ),
        (Some(CueId(2)), "")
    );
    assert_eq!(
        typed(typed(opened_with(None, false), "w"), "wz")
            .navigation
            .selected(),
        None
    );
}

#[test]
fn space_and_escape_still_act_with_the_search_line_open() {
    let standby = |app: &App| app.workspace.lists()[0].standby;
    let before = standby(&opened(2));
    let (gone, _) = opened(2).typed(press(Key::Named(Named::Space)), false);
    assert_ne!(standby(&gone), before);
    let (panicked, _) = opened(2).typed(press(Key::Named(Named::Escape)), false);
    assert!(panicked.typing.search().is_none());
}

#[test]
fn window_draws_with_the_search_line_open_and_with_a_note() {
    let _ = view::view(&typed(opened(2), "storm"));
    let _ = view::view(&typed(opened_backward(2), "storm"));
    let _ = view::view(&typed(opened(2), "zz"));
}
