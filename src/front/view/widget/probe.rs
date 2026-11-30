// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rig that hands events to a widget as iced does, for the tests of the widgets
//! that decide which keys act
//!
//! It draws on a renderer without a window and keeps the tree of the widget
//! between events, so that a widget keeps its state from one event to the
//! next.  A [`Probe`] stands for a field that the tests set the behavior of.

use std::{cell::RefCell, rc::Rc};

use iced::{
    Element, Event, Length, Pixels, Rectangle, Renderer, Size, Theme,
    advanced::{
        Shell, clipboard,
        layout::{self, Layout},
        mouse, renderer,
        renderer::Headless,
        widget::{
            Operation, Widget,
            tree::{self, Tree},
        },
    },
    keyboard::{self, Key, Location, Modifiers, key::Physical},
};

use crate::front::{Message, fixtures::Field, layout::FONT};

/// Events that a [`Probe`] has seen, shared with the test
pub(super) type Seen = Rc<RefCell<Vec<Event>>>;

/// What a widget does with one event
pub(in crate::front::view) struct Run {
    /// Whether it keeps the event from the widgets after it
    pub(in crate::front::view) captured: bool,
    pub(in crate::front::view) messages: Vec<Message>,
}

/// Returns the software renderer that the tests draw with, which needs
/// neither a window nor a graphics card
pub(in crate::front::view) fn renderer() -> Renderer {
    futures::executor::block_on(<Renderer as Headless>::new(
        FONT,
        Pixels(16.0),
        Some("tiny-skia"),
    ))
    .expect("a renderer that needs no window")
}

/// Widget in the tree of a test, whose state and events the test reads
pub(in crate::front::view) struct Rig<'a> {
    element: Element<'a, Message>,
    tree: Tree,
    node: layout::Node,
    renderer: Renderer,
    size: Size,
}

impl<'a> Rig<'a> {
    pub(in crate::front::view) fn new(element: Element<'a, Message>) -> Self {
        Self::sized(element, Size::new(400.0, 100.0))
    }

    /// Lays the widget out in a window of `size`, as for the smoke tests of
    /// the views
    pub(in crate::front::view) fn sized(mut element: Element<'a, Message>, size: Size) -> Self {
        let renderer = renderer();
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, size),
        );
        Self {
            element,
            tree,
            node,
            renderer,
            size,
        }
    }

    pub(in crate::front::view) fn send_at(&mut self, event: &Event, cursor: mouse::Cursor) -> Run {
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        self.element.as_widget_mut().update(
            &mut self.tree,
            event,
            Layout::new(&self.node),
            cursor,
            &self.renderer,
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(self.size),
        );
        let (captured, invalid) = (shell.is_event_captured(), shell.is_layout_invalid());
        // iced lays the widget out again before it draws, if the widget asks
        if invalid {
            self.node = self.element.as_widget_mut().layout(
                &mut self.tree,
                &self.renderer,
                &layout::Limits::new(Size::ZERO, self.size),
            );
        }
        Run { captured, messages }
    }

    pub(in crate::front::view) fn send(&mut self, event: &Event) -> Run {
        self.send_at(event, mouse::Cursor::Unavailable)
    }

    /// Runs an operation over the widget, as the tasks of the update do
    pub(in crate::front::view) fn operate(&mut self, operation: &mut dyn Operation) {
        self.element.as_widget_mut().operate(
            &mut self.tree,
            Layout::new(&self.node),
            &self.renderer,
            operation,
        );
    }

    /// Draws the widget, so that what it draws for a focused state runs
    pub(in crate::front::view) fn draw(&mut self) {
        self.element.as_widget().draw(
            &self.tree,
            &mut self.renderer,
            &Theme::Light,
            &renderer::Style::default(),
            Layout::new(&self.node),
            mouse::Cursor::Unavailable,
            &Rectangle::with_size(self.size),
        );
    }

    pub(in crate::front::view) fn interaction(&self, cursor: mouse::Cursor) -> mouse::Interaction {
        self.element.as_widget().mouse_interaction(
            &self.tree,
            Layout::new(&self.node),
            cursor,
            &Rectangle::with_size(self.size),
            &self.renderer,
        )
    }

    pub(super) fn bounds(&self) -> Rectangle {
        Layout::new(&self.node).bounds()
    }

    pub(in crate::front::view) fn layout(&self) -> Layout<'_> {
        Layout::new(&self.node)
    }
}

/// Returns a key press as iced reports it, typing `text` if any
pub(super) fn key_press(key: Key, modifiers: Modifiers, text: Option<&str>, repeat: bool) -> Event {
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
pub(super) struct Probe {
    focused: bool,
    /// Whether it reports as a text input, which a drop-down list does not
    text: bool,
    takes: fn(&Event) -> bool,
    seen: Seen,
}

impl Probe {
    /// Returns a text field that captures the events that `takes` accepts
    /// while it has the keyboard
    pub(super) fn field(focused: bool, takes: fn(&Event) -> bool) -> Self {
        Self {
            focused,
            text: true,
            takes,
            seen: Seen::default(),
        }
    }

    /// Returns a drop-down list that captures the events that `takes`
    /// accepts while it has the keyboard
    pub(super) fn list(focused: bool, takes: fn(&Event) -> bool) -> Self {
        Self {
            text: false,
            ..Self::field(focused, takes)
        }
    }

    pub(super) fn seen(&self) -> Seen {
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
