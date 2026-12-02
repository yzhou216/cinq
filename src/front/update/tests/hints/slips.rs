// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn backspace_takes_a_letter_back_with_shift_held_too() {
    let taken_back = typing(many_labelled(), "s Shift+Backspace");
    assert_eq!(
        taken_back.typing.hints().map(|hints| hints.typed()),
        Some("")
    );
}
