// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    collapsed::{collapsed, selected},
    *,
};
use crate::back::Command;

/// Returns the show of `collapsed` with the group 2 selected, which stands
/// for standby, and standby on the cue `standby`
fn standing_in(standby: u32) -> App {
    collapsed(2).send(Command::Standby {
        list: 0,
        cue: Some(CueId(standby)),
    })
}

#[test]
fn go_inside_a_collapsed_group_leaves_the_selection_on_the_group() {
    let app = after(standing_in(3), [Message::Go]);
    assert_eq!(app.current().standby, Some(CueId(4)));
    assert_eq!(selected(&app), Some(2));
}

#[test]
fn go_that_takes_standby_out_of_a_collapsed_group_moves_the_selection_with_it() {
    let app = after(standing_in(6), [Message::Go]);
    assert_eq!(app.current().standby, Some(CueId(7)));
    assert_eq!(selected(&app), Some(7));
}
