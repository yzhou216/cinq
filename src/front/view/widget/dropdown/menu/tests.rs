// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod announcing;
mod binding;
mod mouse;
mod narrow;
mod pages;
mod picking;

use iced::{
    advanced::Shell,
    keyboard::{Key, Modifiers, key::Named},
};

use super::{
    Choice, Shared,
    keys::{Reply, reply},
};
use crate::front::{
    Message,
    keymap::{Keymap, Press, desk},
    stepping::step,
    view::widget::{dropdown::dropdown, wrap::Intercept},
};

/// Options of the menus in the tests, each picked as the step it makes
const OPTIONS: [isize; 3] = [1, 2, 3];

fn letter(text: &str) -> Key {
    Key::Character(text.into())
}

fn named(key: Named) -> Key {
    Key::Named(key)
}

fn type_key(choice: Choice<'_>, key: &Key, modifiers: Modifiers, shell: &mut Shell<'_, Message>) {
    choice.press(key, Press::from_key(key, modifiers), false, shell);
}

fn typing_with(key: Key, modifiers: Modifiers) -> impl Fn(Choice<'_>, &mut Shell<'_, Message>) {
    move |choice, shell| type_key(choice, &key, modifiers, shell)
}

fn typing(key: Key) -> impl Fn(Choice<'_>, &mut Shell<'_, Message>) {
    typing_with(key, Modifiers::empty())
}

/// What a menu does with the events of a test
#[derive(Debug, PartialEq)]
struct Outcome {
    open: bool,
    /// Whether the menu keeps the events from the widgets under it
    captured: bool,
    picked: Option<isize>,
}

fn closed(captured: bool, picked: Option<isize>) -> Outcome {
    Outcome {
        open: false,
        captured,
        picked,
    }
}

fn kept_open(captured: bool) -> Outcome {
    Outcome {
        open: true,
        captured,
        picked: None,
    }
}

/// Opens a menu of [`OPTIONS`] with the highlight on the first, lets `act`
/// hand it events, and returns what they amount to
fn outcome(act: impl Fn(Choice<'_>, &mut Shell<'_, Message>)) -> Outcome {
    let keymap = Keymap::default();
    let shared = Shared::default();
    let list = dropdown(OPTIONS, Some(OPTIONS[0]), Message::Step, &keymap);
    let choice = Choice::new(&list, &shared);
    choice.open(&mut Shell::new(&mut Vec::new()));
    let mut messages = Vec::new();
    let mut shell = Shell::new(&mut messages);
    act(choice, &mut shell);
    let captured = shell.is_event_captured();
    let picked = messages.iter().find_map(|message| match message {
        Message::Step(option) => Some(*option),
        _ => None,
    });
    Outcome {
        open: shared.is_open(),
        captured,
        picked,
    }
}

/// Presses each of `keys` alone in turn in a menu that [`outcome`] opens,
/// and returns what they amount to
fn pressed(keys: &[Key]) -> Outcome {
    outcome(|choice, shell| {
        keys.iter()
            .for_each(|key| type_key(choice, key, Modifiers::empty(), shell));
    })
}
