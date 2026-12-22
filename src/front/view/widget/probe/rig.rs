// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rig that lays a widget out and hands it events

use iced::{
    Element, Event, Pixels, Rectangle, Renderer, Size, Theme,
    advanced::{
        Shell, clipboard,
        layout::{self, Layout},
        mouse, renderer,
        renderer::Headless,
        widget::{Operation, tree::Tree},
    },
};

use crate::front::{Message, layout::FONT};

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

    /// Builds the widget anew from `element`, keeping the state of its tree,
    /// as iced does after each update
    pub(in crate::front::view) fn rebuilt(&mut self, element: Element<'a, Message>) {
        self.element = element;
        self.tree.diff(&self.element);
        self.node = self.element.as_widget_mut().layout(
            &mut self.tree,
            &self.renderer,
            &layout::Limits::new(Size::ZERO, self.size),
        );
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

    pub(in crate::front::view::widget) fn bounds(&self) -> Rectangle {
        Layout::new(&self.node).bounds()
    }

    pub(in crate::front::view) fn layout(&self) -> Layout<'_> {
        Layout::new(&self.node)
    }
}
