// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{opened_with, texts};
use crate::front::{
    keymap::{Keymap, declared, desk},
    update::Hints,
};

fn labelling(keymap: Keymap) -> Vec<String> {
    texts(
        &opened_with(keymap, false, false)
            .typing_changed(|typing| typing.with_hints(Some(Hints::default()))),
    )
}

#[test]
fn hint_mode_hints_only_what_acts_there_and_backspace_leaves_where_no_key_cancels() {
    assert_eq!(
        labelling(Keymap::default()),
        [
            "Type a label",
            "Control+c: cancel",
            "Space: GO",
            "Escape: Panic"
        ]
    );
    assert_eq!(
        labelling(desk(""))[..2],
        ["Type a label", "Backspace: leave"]
    );
}

#[test]
fn backspace_takes_a_letter_back_once_one_is_typed() {
    let typed = |keymap| {
        texts(
            &opened_with(keymap, false, false)
                .typing_changed(|typing| typing.with_hints(Some(Hints::after("s")))),
        )
        .into_iter()
        .take(2)
        .collect::<Vec<_>>()
    };
    assert_eq!(typed(desk("")), ["s", "Backspace: back"]);
    assert_eq!(typed(Keymap::default()), ["s", "Control+c: cancel"]);
}

#[test]
fn a_bare_letter_or_a_chord_bound_to_cancel_is_no_key_that_leaves() {
    // The mode reads a letter as part of a label and one press at a time, so
    // Backspace leaves, unless a key that types no letter cancels
    [
        ("cancel = [\"q\"]", "Backspace: leave"),
        ("cancel = [\"q\", \"F9\"]", "F9: cancel"),
        ("cancel = [\"g q\"]", "Backspace: leave"),
        ("cancel = [\"g q\", \"F9\"]", "F9: cancel"),
    ]
    .into_iter()
    .for_each(|(cancel, leaving)| {
        let keymap = declared(&format!("from = \"vi\"\nclose_help = []\n{cancel}"));
        assert_eq!(
            labelling(keymap)[..2],
            ["Type a label", leaving],
            "binding {cancel}"
        );
    });
}
