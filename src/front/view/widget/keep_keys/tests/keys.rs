// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod bindings;
mod escape;

use super::*;

const NONE: Modifiers = Modifiers::empty();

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
