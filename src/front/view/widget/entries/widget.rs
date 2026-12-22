// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Widget implementation of the entries that lie near the window

use iced::{
    Event, Length, Rectangle, Renderer, Size, Theme, Vector,
    advanced::{
        Clipboard, Shell,
        layout::{self, Layout},
        mouse, overlay, renderer,
        widget::{
            Operation, Widget,
            tree::{self, Tree},
        },
    },
};

use super::{Entries, FIRST, State, stacked};
use crate::front::Message;

impl Widget<Message, Theme, Renderer> for Entries<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&self, _tree: &mut Tree) {
        // The column is built and diffed in the layout, where the entries are known
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let height = self.measure(renderer, limits);
        self.tops = stacked(self.count, height, self.spacing);
        let state = tree.state.downcast_ref::<State>();
        let whole = state.whole;
        let want = state.want.clone().unwrap_or(0..FIRST);
        let range = if whole {
            0..self.count
        } else {
            // List that shrank past the range wanted builds as many entries at its end
            let end = want.end.min(self.count);
            want.start.min(end.saturating_sub(want.len()))..end
        };
        let (node, uniform) = self.arrange(tree, renderer, limits, range, height);
        let (node, whole) = if uniform || whole {
            (node, whole)
        } else {
            tree.state.downcast_mut::<State>().whole = true;
            (
                self.arrange(tree, renderer, limits, 0..self.count, height)
                    .0,
                true,
            )
        };
        // Every entry in a column of them all, as tall as it lays them out
        let total = if whole {
            node.size().height
        } else {
            self.tops.last().map_or(0.0, |top| top + height)
        };
        layout::Node::with_children(Size::new(node.size().width, total), vec![node])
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            Self::column(layout),
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            Self::column(layout),
            renderer,
            operation,
        );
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            Self::column(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        // The viewport is the part of the column in view, in the layout of the window
        let top = viewport.y - layout.bounds().y;
        let seen = self.within(top, top + viewport.height);
        if seen.start < self.built.start || seen.end > self.built.end {
            tree.state.downcast_mut::<State>().want =
                Some(self.within(top - viewport.height, top + 2.0 * viewport.height));
            shell.invalidate_layout();
            shell.request_redraw();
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
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            Self::column(layout),
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            Self::column(layout),
            renderer,
            viewport,
            translation,
        )
    }
}
