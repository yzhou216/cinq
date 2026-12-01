// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Field of a test, which says which keys it captures

use std::{cell::RefCell, rc::Rc};

use iced::{
    Element, Event, Length, Rectangle, Renderer, Size, Theme,
    advanced::{
        Shell, clipboard,
        layout::{self, Layout},
        mouse, renderer,
        widget::{
            Operation, Widget,
            tree::{self, Tree},
        },
    },
    keyboard::{self, Key, Location, Modifiers, key::Physical},
};

use crate::front::{Message, fixtures::Field};

/// Events that a [`Probe`] has seen, shared with the test
pub(in crate::front::view::widget) type Seen = Rc<RefCell<Vec<Event>>>;

/// Returns a key press as iced reports it, typing `text` if any
pub(in crate::front::view::widget) fn key_press(
    key: Key,
    modifiers: Modifiers,
    text: Option<&str>,
    repeat: bool,
) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(keyboard::key::NativeCode::Unidentified),
        location: Location::Standard,
        modifiers,
        text: text.map(Into::into),
        repeat,
    })
}

/// Field of a test, which says which keys it captures
pub(in crate::front::view::widget) struct Probe {
    focused: bool,
    /// Whether it reports as a text input, which a drop-down list does not
    text: bool,
    takes: fn(&Event) -> bool,
    seen: Seen,
}

impl Probe {
    /// Returns a text field that captures the events that `takes` accepts
    /// while it has the keyboard
    pub(in crate::front::view::widget) fn field(focused: bool, takes: fn(&Event) -> bool) -> Self {
        Self {
            focused,
            text: true,
            takes,
            seen: Seen::default(),
        }
    }

    /// Returns a drop-down list that captures the events that `takes`
    /// accepts while it has the keyboard
    pub(in crate::front::view::widget) fn list(focused: bool, takes: fn(&Event) -> bool) -> Self {
        Self {
            text: false,
            ..Self::field(focused, takes)
        }
    }

    pub(in crate::front::view::widget) fn seen(&self) -> Seen {
        Rc::clone(&self.seen)
    }
}

impl From<Probe> for Element<'_, Message> {
    fn from(probe: Probe) -> Self {
        Element::new(probe)
    }
}

impl Widget<Message, Theme, Renderer> for Probe {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Field>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Field::new(self.focused))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(80.0), Length::Fixed(20.0))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(80.0), Length::Fixed(20.0))
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<Field>();
        if self.text {
            operation.text_input(None, layout.bounds(), state);
        }
        operation.focusable(None, layout.bounds(), state);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn clipboard::Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        self.seen.borrow_mut().push(event.clone());
        if tree.state.downcast_ref::<Field>().focused && (self.takes)(event) {
            shell.capture_event();
        }
    }
}
