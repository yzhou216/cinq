// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Widget implementation of the rows that lie near the window

use iced::{
    Event, Length, Rectangle, Renderer, Size, Theme, Vector,
    advanced::{
        Clipboard, Shell,
        layout::{self, Layout},
        mouse, overlay,
        renderer::{self, Renderer as _},
        widget::{
            Id, Operation, Widget,
            tree::{self, Tree},
        },
    },
};

use super::{FIRST, Rows, State};
use crate::front::{Message, view::theme};

impl Widget<Message, Theme, Renderer> for Rows<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&self, _tree: &mut Tree) {
        // The table is built and diffed in the layout, where the rows are known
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
        let count = self.heights.count();
        let want = tree
            .state
            .downcast_ref::<State>()
            .want
            .clone()
            .unwrap_or(0..FIRST);
        self.built = want.start.min(count)..want.end.min(count);
        self.content = (self.build)(self.built.clone(), self.heights.origin(self.built.start));
        tree.diff_children(std::slice::from_ref(&self.content));
        let table = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = Size::new(table.size().width, self.heights.total());
        layout::Node::with_children(size, vec![table])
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
        if let Some(bounds) = self.marked(layout.bounds()) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                },
                theme::SELECTION,
            );
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            Self::table(layout),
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
        if let Some(bounds) = self.marked(layout.bounds()) {
            operation.container(Some(&Id::new(self.id)), bounds);
        }
        let origin = layout.bounds();
        operation.custom(None, origin, &mut self.heights.tops(origin.y));
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            Self::table(layout),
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
            Self::table(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        // The viewport is the part of the list in view, in the layout of the window
        let top = viewport.y - layout.bounds().y;
        let seen = self.heights.within(top, top + viewport.height);
        if seen.start < self.built.start || seen.end > self.built.end {
            tree.state.downcast_mut::<State>().want = Some(
                self.heights
                    .within(top - viewport.height, top + 2.0 * viewport.height),
            );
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
            Self::table(layout),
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
            Self::table(layout),
            renderer,
            viewport,
            translation,
        )
    }
}
