// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod closing;

use super::one_list;
use crate::{
    back::{Command, Cue, CueId, Edit, Found, Kind, Media},
    front::{App, Direction, Message, Report},
    testing::audio,
};

/// Returns the interface with `selected` selected in a show of five fade cues
/// that a search finds by the weather in their names
pub(super) fn stormy(selected: Option<CueId>) -> App {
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

pub(super) fn opening(app: App, direction: Direction) -> App {
    app.handled(Message::Search(direction)).0
}

fn opened_with(selected: Option<CueId>, direction: Direction) -> App {
    opening(stormy(selected), direction)
}

pub(super) fn opened(selected: u32) -> App {
    opened_with(Some(CueId(selected)), Direction::Forward)
}

pub(super) fn opened_backward(selected: u32) -> App {
    opened_with(Some(CueId(selected)), Direction::Backward)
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
            .is_some_and(|s| s.direction == Direction::Backward)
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
fn search_looks_through_the_texts_that_an_edit_made_while_the_line_was_open() {
    let renamed = || opened(1).send(Command::Edit(CueId(3), Edit::Name("Hail".to_owned())));
    assert_eq!(landed(typed(renamed(), "hail")), Some(3));
    // Name that the edit took away is found no more, so that the selection
    // goes back to where the search began
    assert_eq!(landed(typed(renamed(), "thunder")), Some(1));
}

#[test]
fn search_looks_through_the_length_of_a_file_read_while_the_line_was_open() {
    let open = opening(
        one_list(vec![audio(1), audio(2)], Some(CueId(1))),
        Direction::Forward,
    );
    let read = open.send(Command::Loaded(vec![Found {
        cue: CueId(2),
        file: "sound.ogg".to_owned(),
        media: Media::Loaded {
            duration: 83.0,
            sound: Some(83.0),
            ahead: 0.0,
        },
        seen: None,
    }]));
    // Length that the Action column tells once the file is read, in place of ?
    assert_eq!(landed(typed(read, "1:23.0")), Some(2));
}
