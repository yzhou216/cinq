// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the state with an accepted search for `text` that no cue holds
fn lost(app: App, text: &str) -> App {
    app.typing_changed(|typing| {
        typing.with_searched(Searched {
            text: text.to_owned(),
            ..Searched::default()
        })
    })
}

#[test]
fn stepping_with_no_matching_cue_does_nothing_at_any_count() {
    let missing = lost(stormy(Some(CueId(3))), "zz");
    assert_eq!(landed(stepped(missing, isize::MAX)), Some(3));
}

const TOP: Option<&str> = Some("Search continued at the top");
const BOTTOM: Option<&str> = Some("Search continued at the bottom");

#[test]
fn a_search_that_goes_past_the_end_of_the_list_tells_where_it_continued() {
    // Cues 1 and 4 hold Storm, so that a search from 4 goes round to 1
    assert_eq!(typed(opened(4), "storm").notices.remark, TOP);
    assert_eq!(searched(opened(4), "storm").notices.remark, TOP);
    assert_eq!(searched(opened(1), "storm").notices.remark, None);
    assert_eq!(typed(opened_backward(1), "storm").notices.remark, BOTTOM);
    assert_eq!(searched(opened_backward(1), "storm").notices.remark, BOTTOM);
    assert_eq!(searched(opened_backward(4), "storm").notices.remark, None);
}

#[test]
fn the_keys_of_the_next_and_previous_match_tell_where_they_continued_too() {
    let accepted = searched(opened(1), "storm");
    assert_eq!(accepted.notices.remark, None);
    let next = stepped(accepted, 1);
    assert_eq!(
        (next.navigation.selected(), next.notices.remark),
        (Some(CueId(1)), TOP)
    );
    let previous = stepped(next, -1);
    assert_eq!(
        (previous.navigation.selected(), previous.notices.remark),
        (Some(CueId(4)), BOTTOM)
    );
    assert_eq!(stepped(previous, -1).notices.remark, None);
    assert_eq!(stepped(searched(opened(1), "storm"), 3).notices.remark, TOP);
}

#[test]
fn the_next_match_with_no_match_says_no_cue_matches_as_typing_does() {
    let lost = lost(searched(opened(2), "storm"), "zzz");
    assert_eq!(stepped(lost, 1).notices.remark, Some("No cue matches"));
    assert_eq!(
        stepped(stormy(Some(CueId(2))), 1).notices.remark,
        Some("No previous search")
    );
}
