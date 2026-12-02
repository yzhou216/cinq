// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod changing;
mod drawing;
mod holding;
mod opening;
mod parts;

use iced::{
    Point, Rectangle,
    advanced::{clipboard, widget::operation::Focusable},
    keyboard::Modifiers,
};

use super::*;
use crate::front::{
    keymap::{Keymap, desk},
    view::widget::{
        dropdown::{
            dropdown,
            testing::{OPTIONS, Sent, click, key_with, redrawn, sent, tap},
        },
        probe::renderer,
    },
};

fn list(keymap: &Keymap) -> Dropdown<'_> {
    dropdown(OPTIONS, Some(OPTIONS[0]), Message::Step, keymap)
}

fn enter() -> Key {
    Key::Named(Named::Enter)
}

fn letter(text: &str) -> Key {
    Key::Character(text.into())
}

fn over() -> mouse::Cursor {
    mouse::Cursor::Available(Point::new(10.0, 10.0))
}

fn away() -> mouse::Cursor {
    mouse::Cursor::Available(Point::new(500.0, 500.0))
}

/// A list laid out at the origin with the state that iced keeps for it
struct Rig {
    tree: Tree,
    renderer: Renderer,
    node: layout::Node,
}

impl Rig {
    fn new(list: &Dropdown<'_>) -> Self {
        Self {
            tree: Tree::new(list as &dyn Widget<Message, Theme, Renderer>),
            renderer: renderer(),
            node: layout::Node::new(Size::new(100.0, 30.0)),
        }
    }

    fn send(&mut self, list: &mut Dropdown<'_>, cursor: mouse::Cursor, event: &Event) -> Sent {
        let Self {
            tree,
            renderer,
            node,
        } = self;
        sent(|shell| {
            list.update(
                tree,
                event,
                Layout::new(node),
                cursor,
                renderer,
                &mut clipboard::Null,
                shell,
                &Rectangle::with_size(Size::new(1000.0, 1000.0)),
            );
        })
    }

    fn state(&mut self) -> &mut State {
        self.tree.state.downcast_mut::<State>()
    }

    fn is_open(&mut self) -> bool {
        self.state().shared.is_open()
    }
}

fn key_of(text: &str, modifiers: Modifiers) -> Event {
    key_with(letter(text), modifiers)
}
