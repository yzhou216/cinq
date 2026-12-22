// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    one_list,
    search::{landed, opening, typed},
};
use crate::{
    back::{Cue, CueId, Kind},
    front::{App, Direction},
};

/// Returns the cue list of the names, numbered from one, with the first
/// selected and a search line open
fn named(names: &[&str]) -> App {
    let cues = names
        .iter()
        .enumerate()
        .map(|(at, name)| {
            Cue::new(
                CueId(at as u32 + 1),
                (at + 1).to_string(),
                Kind::Memo,
                *name,
            )
            .build()
        })
        .collect();
    opening(one_list(cues, Some(CueId(1))), Direction::Forward)
}

fn lands(names: &[&str], text: &str) -> Option<u32> {
    landed(typed(named(names), text))
}

#[test]
#[ignore = "known bug, left: a search tells a composed letter from the same letter written as two, and Unicode normalization needs a new dependency that the owner picks"]
fn a_letter_typed_composed_finds_the_same_letter_written_as_two() {
    // A name from a file made on Darwin may hold the accent apart
    assert_eq!(lands(&["Intro", "Cafe\u{301} scene"], "caf\u{e9}"), Some(2));
    assert_eq!(lands(&["Intro", "Caf\u{e9} scene"], "cafe\u{301}"), Some(2));
}

#[test]
fn wide_characters_match_by_their_parts_in_any_place_of_the_name() {
    let names = ["Intro", "\u{5d50}\u{306e}\u{30b7}\u{30fc}\u{30f3}"];
    assert_eq!(lands(&names, "\u{30b7}\u{30fc}\u{30f3}"), Some(2));
    assert_eq!(lands(&names, "\u{5d50}"), Some(2));
    assert_eq!(lands(&names, "\u{306e}\u{30b7}"), Some(2));
}

#[test]
fn a_name_over_several_lines_is_found_as_the_one_line_that_the_list_shows() {
    let names = ["Intro", "Rain\nloop\t2"];
    assert_eq!(lands(&names, "rain loop 2"), Some(2));
    assert_eq!(lands(&names, "rain\nloop"), Some(1), "no match leaves it");
}

#[test]
fn a_search_in_a_list_of_no_cues_tells_that_no_cue_matches() {
    let app = typed(
        opening(one_list(Vec::new(), None), Direction::Forward),
        "storm",
    );
    assert!(app.typing.search().is_some_and(|search| search.warned));
    assert_eq!(landed(app), None);
}
