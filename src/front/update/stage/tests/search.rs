// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{focusing, opened};
use crate::front::Direction;

#[test]
fn search_line_takes_no_keyboard_while_the_stage_window_has_it() {
    let (staged, searching) = focusing(opened(), true).searching(Direction::Forward);
    assert_eq!(
        (staged.typing.search().is_none(), searching.units()),
        (true, 0)
    );
    let (back, searching) = focusing(staged, false).searching(Direction::Forward);
    assert_eq!(
        (back.typing.search().is_some(), searching.units()),
        (true, 1)
    );
}
