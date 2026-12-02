// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Typing the letters of a label in hint mode

use iced::{
    Task,
    keyboard::{Key, Modifiers, key::Named},
};

use super::Hints;
use crate::front::{
    App, Message,
    keymap::Press,
    message::{Act, Site},
    update::keys::reached,
    view::hint,
};

impl App {
    pub(in crate::front::update) fn hint_typed(
        self,
        press: Press,
        repeat: bool,
    ) -> (Self, Task<Message>) {
        // Shift held still takes a letter back, as it does in Vim
        let backspace = [Modifiers::empty(), Modifiers::SHIFT]
            .map(|modifiers| Press::from_key(&Key::Named(Named::Backspace), modifiers));
        let typed = self.typing.hints().map_or("", Hints::typed).to_owned();
        match self.config.keymap.alone(press) {
            Some(action) if action.acts_at_once() => self.without_hints().typed(press, repeat),
            // Held letter would pick the labels that it begins in a row
            _ if repeat => (self, Task::none()),
            _ if backspace.contains(&Some(press)) => match typed.char_indices().next_back() {
                Some((last, _)) => self.hint_typed_as(typed[..last].to_owned()),
                None => (self.without_hints(), Task::none()),
            },
            _ => match press.letter() {
                // Labels are lowercase, whatever Caps Lock makes of the key
                Some(letter) => self.hint_typed_as(format!("{typed}{}", letter.to_lowercase())),
                None => (self.without_hints(), Task::none()),
            },
        }
    }

    /// Acts on the place whose label is `typed`, or goes on with those that
    /// it begins, or stays as it is if it begins none
    fn hint_typed_as(self, typed: String) -> (Self, Task<Message>) {
        let hints = self.typing.hints().cloned().unwrap_or_default();
        let whole = hints.places.iter().find(|(label, _)| *label == typed);
        match whole {
            Some((_, place)) => self.hint_chosen(place.clone()),
            None if hints.begun(&typed) => (
                Self {
                    typing: self.typing.with_hints(Some(Hints { typed, ..hints })),
                    ..self
                },
                Task::none(),
            ),
            None => (self, Task::none()),
        }
    }

    fn hint_chosen(self, place: Site) -> (Self, Task<Message>) {
        let app = self.without_hints();
        match place.act {
            Act::Send(message) => app.next(message),
            Act::Reach => (app.without_search(), reached(hint::reach(place.at))),
        }
    }
}
