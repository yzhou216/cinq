// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Events and a shell for the tests of the widget and of the overlay of a
//! drop-down list

use iced::{
    Event, Point,
    advanced::Shell,
    keyboard::{
        self, Key, Location, Modifiers,
        key::{NativeCode, Physical},
    },
    mouse, window,
};

use crate::front::Message;

/// Options of the lists in these tests, each picked as the step it makes
pub(super) const OPTIONS: [isize; 3] = [1, 2, 3];

pub(super) fn key_with(key: Key, modifiers: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

pub(super) fn tap(key: Key) -> Event {
    key_with(key, Modifiers::empty())
}

pub(super) fn click() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

pub(super) fn moved(position: Point) -> Event {
    Event::Mouse(mouse::Event::CursorMoved { position })
}

pub(super) fn redrawn() -> Event {
    Event::Window(window::Event::RedrawRequested(std::time::Instant::now()))
}

/// What a widget did with one event
pub(super) struct Sent {
    pub(super) messages: Vec<Message>,
    /// Whether it kept the event from the widgets after it
    pub(super) captured: bool,
    pub(super) redraw: window::RedrawRequest,
}

impl Sent {
    /// Returns whether the menu opened or closed, in order
    pub(super) fn opens(&self) -> Vec<bool> {
        self.messages
            .iter()
            .filter_map(|message| match message {
                Message::MenuOpen(open) => Some(*open),
                _ => None,
            })
            .collect()
    }

    /// Returns the options that were picked, or that the highlight was told
    /// to rest on, as the steps they make
    pub(super) fn steps(&self) -> Vec<isize> {
        self.messages
            .iter()
            .filter_map(|message| match message {
                Message::Step(step) => Some(*step),
                _ => None,
            })
            .collect()
    }
}

/// Lets `act` hand events to a widget through a shell, and returns what it
/// did with them
pub(super) fn sent(act: impl FnOnce(&mut Shell<'_, Message>)) -> Sent {
    let mut messages = Vec::new();
    let mut shell = Shell::new(&mut messages);
    act(&mut shell);
    let captured = shell.is_event_captured();
    let redraw = shell.redraw_request();
    Sent {
        messages,
        captured,
        redraw,
    }
}
