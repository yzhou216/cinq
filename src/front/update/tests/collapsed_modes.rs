// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    collapsed::{closed, collapsed, selected},
    *,
};
use crate::{back::Remote, testing::cue_count};
use std::net::{IpAddr, Ipv4Addr};

#[test]
fn show_mode_lets_the_keys_and_the_mark_fold_and_unfold_groups() {
    let app = locked(collapsed(1));
    let opened = typing(typing(app, "j"), "z o");
    assert!(!closed(&opened, 2));
    let shut = typing(opened, "z c");
    assert!(closed(&shut, 2));
    let all = typing(typing(shut, "z R"), "z M");
    assert!(closed(&all, 2) && closed(&all, 4));
    let flipped = after(all, [Message::FlipGroup(CueId(2))]);
    assert!(!closed(&flipped, 2));
}

#[test]
fn show_mode_still_holds_an_edit_below_a_collapsed_group() {
    let app = typing(locked(collapsed(2)), "d d");
    assert_eq!(cue_count(&app.workspace), 8);
    assert!(closed(&app, 2));
}

#[test]
fn folding_keys_leave_the_groups_alone_while_the_outputs_show() {
    let app = after(collapsed(5), [Message::ShowOutputs]);
    assert!(app.navigation.outputs_shown());
    let closing = typing(typing(app, "z M"), "z c");
    assert!(closed(&closing, 2) && !closed(&closing, 4));
    let opening = typing(closing, "z R");
    assert!(closed(&opening, 2) && !closed(&opening, 4));
}

#[test]
fn a_playhead_command_for_a_hidden_cue_opens_the_groups_that_hide_it() {
    let from = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 5));
    let moved = after(
        collapsed(1),
        [Message::Remote(from, Remote::Playhead("5".into()))],
    );
    assert_eq!(selected(&moved), Some(5));
    assert!(!closed(&moved, 2) && !closed(&moved, 4));
}
