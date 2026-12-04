// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod lost;

use super::{
    search::{landed, opened, opened_backward, opening, searched, stormy, typed},
    typing,
};
use crate::{
    back::CueId,
    front::{App, Direction, Message, update::Searched},
};

fn stepped(app: App, offset: isize) -> App {
    app.handled(Message::SearchStep(offset)).0
}

fn stepping(app: App, offsets: impl IntoIterator<Item = isize>) -> Vec<u32> {
    offsets
        .into_iter()
        .scan(Some(app), |state, offset| {
            let next = stepped(state.take()?, offset);
            let selected = next.navigation.selected()?.0;
            *state = Some(next);
            Some(selected)
        })
        .collect()
}

/// Whether a line for a search is open and searches down the list
fn searching_down(app: App) -> bool {
    app.typing
        .search()
        .is_some_and(|search| search.direction == Direction::Forward)
}

#[test]
fn next_and_previous_match_wrap_around_the_list() {
    let accepted = searched(opened(3), "storm");
    assert_eq!(accepted.navigation.selected(), Some(CueId(4)));
    // The last step has a count, which repeats it
    assert_eq!(stepping(accepted, [1, 1, -1, -1, 3]), [1, 4, 1, 4, 1]);
    assert_eq!(stepping(searched(opened(2), "o"), [-1, -2]), [2, 4]);
}

#[test]
fn the_next_match_follows_the_direction_of_the_search_and_the_previous_goes_against_it() {
    // Cues 1, 2, and 4 hold an o, so that going up from 5 reads 4, 2, 1, and
    // the wrap to 4, while going down from 4 reaches 1 by the wrap
    let accepted = searched(opened_backward(5), "o");
    assert_eq!(accepted.navigation.selected(), Some(CueId(4)));
    assert_eq!(stepping(accepted, [1, 1, 1, -1, -1, 2]), [2, 1, 4, 1, 2, 4]);
}

#[test]
fn the_keys_of_next_and_previous_match_name_the_direction_in_a_search_up_the_list() {
    // Cues 1, 2, and 4 hold an o
    let up = || searched(opened_backward(4), "o");
    assert_eq!(landed(up()), Some(2));
    assert_eq!(landed(typing(up(), "n")), Some(1));
    assert_eq!(landed(typing(up(), "N")), Some(4));
    assert_eq!(landed(typing(up(), "2 n")), Some(4));
    // The slash opens a line for a search down the list, and the question
    // mark shows the help page, which leaves the direction alone
    assert!(searching_down(typing(up(), "/")));
    let help = typing(up(), "?");
    assert!(
        help.typing.help()
            && help.typing.search().is_none()
            && help.typing.searched().direction == Direction::Backward
    );
}

#[test]
fn next_and_previous_match_do_nothing_before_a_search() {
    assert_eq!(landed(stepped(stormy(None), 1)), None);
    let stepped = |offset| landed(stepped(stormy(Some(CueId(3))), offset));
    assert_eq!((stepped(1), stepped(-1)), (Some(3), Some(3)));
}

#[test]
fn next_and_previous_match_keys_step_with_the_count() {
    // Matches are cues 1, 2, and 4, which hold an o
    let accepted = || searched(opened(1), "o");
    assert_eq!(landed(accepted()), Some(2));
    assert_eq!(landed(typing(accepted(), "n")), Some(4));
    assert_eq!(landed(typing(accepted(), "2 n")), Some(1));
    assert_eq!(landed(typing(accepted(), "N")), Some(1));
    assert!(searching_down(typing(accepted(), "/")));
}

#[test]
fn empty_line_accepted_repeats_the_last_search_in_the_direction_of_the_line() {
    let accepted = searched(opened(1), "storm");
    let (again, _) = opening(accepted, Direction::Forward).handled(Message::SearchAccepted);
    assert!(again.typing.search().is_none());
    assert_eq!(landed(again), Some(1));
    let (up, _) =
        opening(searched(opened(1), "storm"), Direction::Backward).handled(Message::SearchAccepted);
    assert_eq!(up.navigation.selected(), Some(CueId(1)));
    assert_eq!(up.typing.searched().direction, Direction::Backward);
}

#[test]
fn a_huge_count_steps_at_most_one_lap() {
    // Two cues hold storm, so an even count comes back and an odd one moves
    let stepped = |offset| landed(stepped(searched(opened(3), "storm"), offset));
    assert_eq!(stepped(99_999_999), Some(1));
    assert_eq!(stepped(100_000_000), Some(4));
    assert_eq!(stepped(isize::MAX), Some(1));
    assert_eq!(stepped(isize::MIN), Some(4));
    // Count equal to the matches comes back to the same cue, as in Vim
    assert_eq!(stepped(2), Some(4));
    assert_eq!(stepped(-2), Some(4));
    assert_eq!(stepped(3), Some(1));
    // The key takes the count typed digit by digit
    let typed = typing(searched(opened(3), "storm"), "9 9 9 9 9 9 9 9 n");
    assert_eq!(landed(typed), Some(1));
}
