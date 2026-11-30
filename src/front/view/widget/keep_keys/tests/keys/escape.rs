// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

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
