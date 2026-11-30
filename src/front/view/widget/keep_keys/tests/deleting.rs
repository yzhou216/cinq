// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{advanced::widget::operation::focusable, widget::text_input};

use super::*;
use crate::front::keymap::declared;

fn control(text: &str) -> Event {
    press(letter(text), Modifiers::CTRL)
}

/// Returns a rig of iced's text field holding "one two", with the caret at
/// its end and the keyboard, in the region of `keymap`
fn rig_of(keymap: &Keymap) -> Rig<'_> {
    let field = text_input("", "one two")
        .id(Id::new("field"))
        .on_input(Message::Searching);
    let mut rig = Rig::new(keep_keys(field, keymap));
    rig.operate(&mut focusable::focus(Id::new("field")));
    rig
}

fn texts(keymap: &Keymap, text: &str) -> Vec<String> {
    rig_of(keymap)
        .send(&control(text))
        .messages
        .into_iter()
        .filter_map(|message| match message {
            Message::Searching(text) => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn control_w_deletes_a_word_and_control_u_deletes_up_to_the_caret_in_iceds_text_field() {
    let keymap = Keymap::default();
    assert_eq!(texts(&keymap, "w"), ["one "]);
    assert_eq!(texts(&keymap, "u"), [""]);
}

#[test]
fn a_user_binding_of_control_w_to_an_action_that_acts_in_fields_keeps_the_key() {
    let keymap = declared("from = \"vi\"\ncancel = [\"Control+w\"]");
    assert_eq!(texts(&keymap, "w"), Vec::<String>::new());
}

#[test]
fn typing_adds_to_the_text_and_sends_no_key_to_the_bindings() {
    let keymap = Keymap::default();
    let mut rig = rig_of(&keymap);
    [(letter("a"), "a"), (named(Named::Space), " ")]
        .into_iter()
        .for_each(|(key, text)| {
            let event = key_press(key, Modifiers::empty(), Some(text), false);
            assert_eq!(outcome(&rig.send(&event)), (true, vec![Sent::Other]));
        });
}

#[test]
fn escape_is_panic_in_iceds_text_field_which_gives_up_the_keyboard_and_enter_then_waits() {
    let keymap = Keymap::default();
    let mut rig = rig_of(&keymap);
    let enter = press(named(Named::Enter), Modifiers::empty());
    assert_eq!(outcome(&rig.send(&enter)), (true, vec![Sent::Cues]));
    let escape = press(named(Named::Escape), Modifiers::empty());
    assert_eq!(
        outcome(&rig.send(&escape)),
        acts(&named(Named::Escape), Modifiers::empty(), false)
    );
    // No field has the keyboard now, so that Enter is left to the bindings
    assert_eq!(outcome(&rig.send(&enter)), passes());
}

#[test]
fn the_field_sees_what_control_w_and_control_u_are_rewritten_into_and_not_the_key() {
    let wrote = |event: Event, focused: bool, text: bool| {
        let probe = if text {
            Probe::field(focused, lets_through)
        } else {
            Probe::list(focused, lets_through)
        };
        let seen = probe.seen();
        let done = through(&Keymap::default(), probe, &event);
        (done, seen.borrow().len(), seen.borrow().contains(&event))
    };
    // Modifiers, Backspace, modifiers
    assert_eq!(wrote(control("w"), true, true), (kept(), 3, false));
    // Modifiers, Home, modifiers, Backspace, modifiers
    assert_eq!(wrote(control("u"), true, true), (kept(), 5, false));
    // Nothing is rewritten for a list, for a field without the keyboard, or
    // for another key
    assert_eq!(wrote(control("w"), true, false), (kept(), 1, true));
    assert_eq!(wrote(control("w"), false, true), (passes(), 1, true));
    assert_eq!(wrote(control("d"), true, true), (kept(), 1, true));
}
