// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Console, LONG, Running, data, levels};

#[test]
fn change_made_just_before_the_sender_drops_still_goes_out() {
    let console = Console::open();
    let running = Running::start(console.interfaces(), LONG);
    running.send(&[(1, levels())]);
    assert_eq!(console.data(), data(1, 0, false, &levels()));
    running.send(&[(1, [9; 512])]);
    running.ended();
    assert_eq!(console.data(), data(1, 1, false, &[9; 512]));
}

#[test]
fn universe_that_left_just_before_the_sender_drops_still_goes_dark() {
    let console = Console::open();
    let running = Running::start(console.interfaces(), LONG);
    running.send(&[(1, levels())]);
    assert_eq!(console.data(), data(1, 0, false, &levels()));
    running.send(&[]);
    running.ended();
    assert_eq!(console.data(), data(1, 1, false, &[0; 512]));
}
