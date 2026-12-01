// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Widget that Tab reaches and Enter acts on, for iced's checkbox and button
//!
//! It draws the widget of iced inside the border of a focused text field while
//! it has the keyboard, and takes part in the operations that move the
//! keyboard from field to field.  Enter is handled by [`keyed`].  Space stays
//! GO and Escape stays Panic.

mod focused;

use iced::{
    Event, Length, Rectangle, Renderer, Size, Theme,
    advanced::{
        Clipboard, Shell,
        layout::{self, Layout},
        mouse, renderer,
        widget::{
            Id, Operation, Widget,
            tree::{self, Tree},
        },
    },
};

pub use focused::Focused;

use super::{State, keyed, mark};
use crate::front::Message;

impl Widget<Message, Theme, Renderer> for Focused<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State { focused: false })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.look)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.look));
    }

    fn size(&self) -> Size<Length> {
        self.look.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = Size::new(self.room, 0.0);
        let look =
            self.look
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &limits.shrink(room));
        layout::Node::with_children(look.size().expand(room), vec![look])
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.look.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            Self::look(layout),
            cursor,
            viewport,
        );
        if tree.state.downcast_ref::<State>().focused {
            mark(renderer, theme, layout.bounds());
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let taken = keyed(
            state,
            event,
            self.keymap,
            self.act.as_ref(),
            self.leaves,
            shell,
        );
        if !taken {
            self.look.as_widget_mut().update(
                &mut tree.children[0],
                event,
                Self::look(layout),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    /// Lets the keys that move between fields move to the widget, unless it
    /// cannot change
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.act.is_some() {
            operation.focusable(
                Some(&Id::new(self.id)),
                layout.bounds(),
                tree.state.downcast_mut::<State>(),
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.look.as_widget().mouse_interaction(
            &tree.children[0],
            Self::look(layout),
            cursor,
            viewport,
            renderer,
        )
    }
}
