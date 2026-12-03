// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    search::{landed, opening, stormy, typed},
    typing_task,
};
use crate::front::{App, Message, update::Searched};

/// Returns the list of five cues with none selected, after a search for
/// `storm` that went through the list, which lies in cues 1 and 4
fn remembered(backward: bool) -> App {
    stormy(None).typing_changed(|typing| {
        typing.with_searched(Searched {
            text: "storm".to_owned(),
            backward,
            ..Searched::default()
        })
    })
}

#[test]
fn the_next_match_with_no_selection_is_the_first_match_from_the_top() {
    let next = remembered(false).handled(Message::SearchStep(1)).0;
    assert_eq!(next.notices.remark, None);
    assert_eq!(landed(next), Some(1));
}

#[test]
fn the_previous_match_with_no_selection_is_the_last_match_from_the_bottom() {
    let previous = remembered(false).handled(Message::SearchStep(-1)).0;
    assert_eq!(previous.notices.remark, None);
    assert_eq!(landed(previous), Some(4));
}

#[test]
fn a_count_of_two_laps_with_no_selection_lands_on_the_second_match() {
    let counted = remembered(false).handled(Message::SearchStep(2)).0;
    assert_eq!(landed(counted), Some(4));
}

#[test]
fn escape_in_a_search_that_began_with_no_selection_gives_the_no_selection_back() {
    let found = typed(opening(stormy(None), false), "storm");
    assert_eq!(landed(found), Some(1));
    let (app, _) = typing_task(typed(opening(stormy(None), false), "storm"), "Escape");
    assert_eq!(landed(app), None);
}
