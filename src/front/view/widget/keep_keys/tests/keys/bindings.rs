// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::keymap::{declared, desk};

#[test]
fn enter_leaves_a_field_that_lets_it_through_and_a_field_that_takes_it_keeps_it() {
    [NONE, Modifiers::SHIFT, Modifiers::CTRL]
        .into_iter()
        .for_each(|modifiers| {
            let event = press(named(Named::Enter), modifiers);
            let leaves = (true, vec![Sent::Cues]);
            assert_eq!(in_field(lets_through, &event), leaves, "{modifiers:?}");
            assert_eq!(in_list(lets_through, &event), leaves, "{modifiers:?}");
        });
    let enter = press(named(Named::Enter), NONE);
    // A field that submits, and a list that opens its menu, keep the key
    assert_eq!(in_field(submits, &enter), kept());
    assert_eq!(in_list(takes_all, &enter), kept());
}

#[test]
fn enter_acts_as_the_key_of_go_when_a_keymap_binds_it_there() {
    let keymap = desk("go = \"Enter\"\nstandby = []\nrow_to_top = []");
    let event = press(named(Named::Enter), NONE);
    let around = |probe| through(&keymap, probe, &event);
    assert_eq!(around(Probe::field(true, lets_through)), passes());
    assert_eq!(around(Probe::list(true, lets_through)), passes());
}

#[test]
fn control_c_cancels_from_a_field_that_copies_with_it_and_a_letter_bound_to_cancel_types() {
    let copy = press(letter("c"), Modifiers::CTRL);
    assert_eq!(
        in_field(types, &copy),
        acts(&letter("c"), Modifiers::CTRL, false)
    );
    let keymap = declared("from = \"vi\"\ncancel = [\"Control+c\", \"e\"]");
    let typed = key_press(letter("e"), NONE, Some("e"), false);
    assert_eq!(through(&keymap, Probe::field(true, types), &typed), kept());
    // A field that lets the letter through leaves it to cancel
    let bare = press(letter("e"), NONE);
    assert_eq!(
        through(&keymap, Probe::field(true, lets_through), &bare),
        passes()
    );
}

#[test]
fn keys_of_undo_redo_hint_and_new_cues_act_in_a_closed_list_but_not_in_a_text_field() {
    [
        (letter("u"), NONE),
        (letter("r"), Modifiers::CTRL),
        (letter("f"), NONE),
        (letter("o"), NONE),
        (letter("O"), Modifiers::SHIFT),
    ]
    .into_iter()
    .for_each(|(key, modifiers)| {
        let event = press(key.clone(), modifiers);
        assert_eq!(in_list(lets_through, &event), passes(), "{key:?}");
        assert_eq!(in_field(lets_through, &event), kept(), "{key:?}");
    });
    assert_eq!(in_list(lets_through, &press(letter("j"), NONE)), kept());
}

#[test]
fn keys_held_with_the_logo_key_belong_to_the_system_and_never_act() {
    let event = press(named(Named::Escape), Modifiers::LOGO);
    assert_eq!(in_field(lets_through, &event), kept());
    assert_eq!(in_field(types, &event), kept());
}

#[test]
fn command_is_the_logo_key_on_darwin_and_control_elsewhere() {
    let event = press(named(Named::Escape), Modifiers::COMMAND);
    let (lets, captures) = if cfg!(target_os = "macos") {
        (kept(), kept())
    } else {
        (
            passes(),
            acts(&named(Named::Escape), Modifiers::CTRL, false),
        )
    };
    assert_eq!(in_field(lets_through, &event), lets);
    assert_eq!(in_field(types, &event), captures);
}

#[test]
fn keys_act_in_the_order_that_they_were_typed() {
    let keymap = Keymap::default();
    let mut rig = Rig::new(keep_keys(Probe::field(true, types), &keymap));
    let typed = key_press(letter("a"), NONE, Some("a"), false);
    let events = [
        typed,
        press(named(Named::Escape), NONE),
        press(named(Named::Escape), Modifiers::SHIFT),
    ];
    let outcomes: Vec<_> = events
        .iter()
        .map(|event| outcome(&rig.send(event)))
        .collect();
    assert_eq!(
        outcomes,
        [
            kept(),
            acts(&named(Named::Escape), NONE, false),
            acts(&named(Named::Escape), Modifiers::SHIFT, false),
        ]
    );
}
