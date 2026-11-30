// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the keys that a focused field keeps and those that reach the key
//! bindings, where Escape is Panic and Space is GO outside text and neither
//! ever waits

use super::*;
use crate::front::keymap::{declared, desk};

const NONE: Modifiers = Modifiers::empty();

/// Modifiers that an operator can hold with Escape or the space bar
const HELD: [Modifiers; 5] = [
    NONE,
    Modifiers::SHIFT,
    Modifiers::CTRL,
    Modifiers::ALT,
    Modifiers::CTRL
        .union(Modifiers::ALT)
        .union(Modifiers::SHIFT),
];

#[test]
fn keys_that_act_in_fields_go_on_to_the_bindings_from_a_field_that_lets_them_through() {
    let ctrl = Modifiers::CTRL;
    [
        (named(Named::Space), NONE),
        (named(Named::Escape), NONE),
        (named(Named::Tab), NONE),
        (named(Named::Tab), Modifiers::SHIFT),
        (letter("o"), ctrl),
        (letter("i"), ctrl),
        (letter("l"), ctrl),
        (letter("s"), ctrl),
        (letter("S"), ctrl | Modifiers::SHIFT),
        (letter("c"), ctrl),
        (letter("["), ctrl),
    ]
    .into_iter()
    .for_each(|(key, modifiers)| {
        let event = press(key.clone(), modifiers);
        assert_eq!(
            in_field(lets_through, &event),
            passes(),
            "{key:?} {modifiers:?}"
        );
    });
}

#[test]
fn every_other_key_that_a_field_lets_through_is_kept_from_the_bindings() {
    let ctrl = Modifiers::CTRL;
    [
        (named(Named::ArrowDown), NONE),
        (named(Named::ArrowUp), NONE),
        (named(Named::PageDown), NONE),
        (named(Named::PageUp), NONE),
        (named(Named::F5), NONE),
        (letter("j"), NONE),
        (letter("f"), NONE),
        (letter("u"), NONE),
        (letter("o"), NONE),
        (letter("O"), Modifiers::SHIFT),
        (letter("n"), ctrl),
        (letter("r"), ctrl),
        (letter("u"), ctrl),
    ]
    .into_iter()
    .for_each(|(key, modifiers)| {
        let event = press(key.clone(), modifiers);
        assert_eq!(
            in_field(lets_through, &event),
            kept(),
            "{key:?} {modifiers:?}"
        );
    });
}

#[test]
fn a_key_that_a_field_types_is_kept_and_sends_nothing() {
    let typed = key_press(letter("a"), NONE, Some("a"), false);
    assert_eq!(in_field(types, &typed), kept());
    let held = key_press(letter("a"), NONE, Some("a"), true);
    assert_eq!(in_field(types, &held), kept());
}

#[test]
fn nothing_changes_when_no_field_or_a_field_without_the_keyboard_is_there() {
    let keymap = Keymap::default();
    [
        named(Named::Escape),
        named(Named::Space),
        named(Named::Enter),
        letter("j"),
    ]
    .into_iter()
    .for_each(|key| {
        let event = press(key.clone(), NONE);
        let idle = through(&keymap, Probe::field(false, types), &event);
        assert_eq!(idle, passes(), "{key:?}");
        let list = through(&keymap, Probe::list(false, types), &event);
        assert_eq!(list, passes(), "{key:?}");
    });
}

#[test]
fn escape_is_panic_in_a_field_that_lets_it_through_whatever_is_held() {
    HELD.into_iter().for_each(|modifiers| {
        let event = press(named(Named::Escape), modifiers);
        assert_eq!(in_field(lets_through, &event), passes(), "{modifiers:?}");
        assert_eq!(in_list(lets_through, &event), passes(), "{modifiers:?}");
    });
}

#[test]
fn escape_is_panic_in_a_field_that_captures_it_as_iced_does_to_give_up_the_keyboard() {
    HELD.into_iter().for_each(|modifiers| {
        let event = press(named(Named::Escape), modifiers);
        let panic = acts(&named(Named::Escape), modifiers, false);
        assert_eq!(in_field(types, &event), panic, "{modifiers:?}");
        assert_eq!(in_field(takes_all, &event), panic, "{modifiers:?}");
        assert_eq!(in_list(takes_all, &event), panic, "{modifiers:?}");
    });
}

#[test]
fn escape_held_down_acts_on_every_repeat_and_never_waits() {
    let keymap = Keymap::default();
    let mut rig = Rig::new(keep_keys(Probe::field(true, types), &keymap));
    [false, true, true].into_iter().for_each(|repeat| {
        let event = key_press(named(Named::Escape), NONE, None, repeat);
        assert_eq!(
            outcome(&rig.send(&event)),
            acts(&named(Named::Escape), NONE, repeat)
        );
    });
}

#[test]
fn space_is_go_in_a_field_that_lets_it_through_whatever_is_held_and_however_long() {
    HELD.into_iter().for_each(|modifiers| {
        [false, true].into_iter().for_each(|repeat| {
            let event = key_press(named(Named::Space), modifiers, None, repeat);
            assert_eq!(in_field(lets_through, &event), passes(), "{modifiers:?}");
            assert_eq!(in_list(lets_through, &event), passes(), "{modifiers:?}");
        });
    });
}

#[test]
fn space_types_a_space_in_a_field_that_captures_it_and_never_acts_as_go_there() {
    let typed = key_press(named(Named::Space), NONE, Some(" "), false);
    assert_eq!(in_field(types, &typed), kept());
    HELD.into_iter().for_each(|modifiers| {
        let event = press(named(Named::Space), modifiers);
        assert_eq!(in_field(takes_all, &event), kept(), "{modifiers:?}");
        assert_eq!(in_list(takes_all, &event), kept(), "{modifiers:?}");
    });
}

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
