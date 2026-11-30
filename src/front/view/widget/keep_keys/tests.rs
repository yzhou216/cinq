// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod deleting;
mod keys;
mod moving;

use iced::keyboard::{self, Modifiers};

use super::*;
use crate::front::{
    fixtures::Field,
    keymap::Press,
    view::widget::probe::{Probe, Rig, Run, key_press},
};

/// Visits widgets as iced does, a text field reporting as a text input
/// before it reports as focusable and a list only as focusable, and returns
/// whether a text field and whether a list has the keyboard
fn holding(widgets: &[(bool, bool)]) -> (bool, bool) {
    let mut focus = HasFocus::default();
    widgets.iter().for_each(|&(text, focused)| {
        if text {
            focus.text_input(None, Rectangle::default(), &mut Field::new(focused));
        }
        focus.focusable(None, Rectangle::default(), &mut Field::new(focused));
    });
    (focus.text, focus.list)
}

#[test]
fn a_text_field_with_the_keyboard_is_no_list_and_a_list_with_it_is_no_text_field() {
    assert_eq!(holding(&[(true, true), (false, false)]), (true, false));
    assert_eq!(holding(&[(true, false), (false, true)]), (false, true));
    assert_eq!(holding(&[(true, false), (false, false)]), (false, false));
}

/// Field that lets every key through, as a read-only field and a closed list
/// do
fn lets_through(_: &Event) -> bool {
    false
}

/// Field that captures what iced's text field does: the text that a key
/// types, the keys that move the caret or delete, Escape, and Control+c
fn types(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, text, .. })
            if text.is_some()
                || matches!(
                    key,
                    Key::Named(
                        Named::Escape
                            | Named::ArrowLeft
                            | Named::ArrowRight
                            | Named::Backspace
                            | Named::Delete
                            | Named::Home
                            | Named::End
                    )
                )
                || (modifiers.control() && *key == letter("c"))
    )
}

/// Field that captures what [`types`] does and Enter, as a text field does
/// that submits
fn submits(event: &Event) -> bool {
    types(event)
        || matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                ..
            })
        )
}

fn takes_all(_: &Event) -> bool {
    true
}

fn named(key: Named) -> Key {
    Key::Named(key)
}

fn letter(text: &str) -> Key {
    Key::Character(text.into())
}

/// Returns a press of `key` that types no text
fn press(key: Key, modifiers: Modifiers) -> Event {
    key_press(key, modifiers, None, false)
}

/// What a message amounts to for the tests
#[derive(Debug, PartialEq)]
enum Sent {
    Typed(Press, bool),
    Cues,
    Other,
}

/// What the region does with an event: whether it keeps the event from the
/// bindings, and what it sends
type Outcome = (bool, Vec<Sent>);

fn outcome(run: &Run) -> Outcome {
    (
        run.captured,
        run.messages
            .iter()
            .map(|message| match message {
                Message::Typed { press, repeat } => Sent::Typed(*press, *repeat),
                Message::Focus(Focus::Cues) => Sent::Cues,
                _ => Sent::Other,
            })
            .collect(),
    )
}

/// Event that goes on to the key bindings
fn passes() -> Outcome {
    (false, Vec::new())
}

/// Event that no key binding sees and that sends nothing
fn kept() -> Outcome {
    (true, Vec::new())
}

/// Event that the field captured and the region sends on as a typed key
fn acts(key: &Key, modifiers: Modifiers, repeat: bool) -> Outcome {
    let press = Press::from_key(key, modifiers).expect("a key that the bindings know");
    (true, vec![Sent::Typed(press, repeat)])
}

/// Returns what the region of `keymap` does with `event` around `probe`
fn through(keymap: &Keymap, probe: Probe, event: &Event) -> Outcome {
    outcome(&Rig::new(keep_keys(probe, keymap)).send(event))
}

/// Returns what the region of the vi keymap does with `event` around a text
/// field that has the keyboard and captures what `takes` accepts
fn in_field(takes: fn(&Event) -> bool, event: &Event) -> Outcome {
    through(&Keymap::default(), Probe::field(true, takes), event)
}

/// Returns what the region of the vi keymap does with `event` around a
/// closed list that has the keyboard and captures what `takes` accepts
fn in_list(takes: fn(&Event) -> bool, event: &Event) -> Outcome {
    through(&Keymap::default(), Probe::list(true, takes), event)
}
