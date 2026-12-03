// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{held, opened_with, texts};
use crate::front::keymap::{Keymap, declared};

fn vi_with(entries: &str) -> Keymap {
    declared(&format!("from = \"vi\"\n{entries}"))
}

#[test]
fn an_open_menu_hints_no_sequence_for_the_key_of_pick() {
    let told = texts(&opened_with(vi_with("pick = \"g p\""), true, false));
    assert!(!told.contains(&"gp: pick".to_owned()), "{told:?}");
}

#[test]
fn a_field_hints_no_sequence_for_the_key_of_next_field() {
    let told = texts(&held(vi_with("next_field = [\"g n\", \"Tab\"]"), true));
    assert!(!told.contains(&"gn: next field".to_owned()), "{told:?}");
}

#[test]
fn a_text_field_hints_no_letter_that_it_takes_for_typing() {
    let panic = texts(&held(vi_with("panic = [\"W\", \"Escape\"]"), true));
    assert!(!panic.contains(&"W: Panic".to_owned()), "{panic:?}");
    let leave = texts(&held(vi_with("cancel = [\"Q\", \"Control+c\"]"), true));
    assert!(!leave.contains(&"Q: leave".to_owned()), "{leave:?}");
}

#[test]
fn a_menu_and_a_field_hint_the_first_single_press_that_they_read() {
    let told = texts(&opened_with(
        vi_with("pick = [\"g p\", \"F2\"]"),
        true,
        false,
    ));
    assert!(told.contains(&"F2: pick".to_owned()), "{told:?}");
    let told = texts(&opened_with(vi_with("pick = \"g p\""), true, false));
    assert!(told.contains(&"Enter: pick".to_owned()), "{told:?}");
    let told = texts(&held(vi_with("next_field = [\"g n\", \"Tab\"]"), true));
    assert!(told.contains(&"Tab: next field".to_owned()), "{told:?}");
}

#[test]
fn a_text_field_hints_the_key_that_types_nothing_in_place_of_the_letter() {
    let told = texts(&held(vi_with("panic = [\"W\", \"Escape\"]"), true));
    assert!(told.contains(&"Escape: Panic".to_owned()), "{told:?}");
    let told = texts(&held(vi_with("cancel = [\"Q\", \"Control+c\"]"), true));
    assert!(told.contains(&"Control+c: leave".to_owned()), "{told:?}");
}
