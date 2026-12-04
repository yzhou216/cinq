// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::keyboard::{Key, key::Named};

use super::{super::press, *};
use crate::front::{Direction, view};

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
    assert_eq!(accepted.typing.searched().direction, Direction::Forward);
    let (up, _) = typed(opened_backward(2), "storm").handled(Message::SearchAccepted);
    assert_eq!(up.typing.searched().direction, Direction::Backward);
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
    let (panicked, _) = stormy(Some(CueId(3))).typed(press(Key::Named(Named::Escape)), false);
    assert_eq!(panicked.navigation.selected(), Some(CueId(3)));
    let (panicked, _) = stormy(None).typed(press(Key::Named(Named::Escape)), false);
    assert_eq!(panicked.navigation.selected(), None);
}

#[test]
fn search_with_no_match_leaves_the_selection_where_it_began_and_tells_so() {
    let typing = typed(opened(2), "w");
    assert_eq!(typing.navigation.selected(), Some(CueId(5)));
    let missed = typed(typing, "wz");
    assert_eq!(missed.navigation.selected(), Some(CueId(2)));
    assert!(warned(&missed));
    let (settled, _) = missed.handled(Message::Report(Report::SearchSettled));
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
        typed(typed(opened_with(None, Direction::Forward), "w"), "wz")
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
