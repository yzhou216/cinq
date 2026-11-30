// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rows of the cue list that lie near the window, which are all that a long
//! list builds
//!
//! The list is as tall as all its rows, as the [`Heights`] worked out for
//! them tell, but the widget builds only the rows that lie in view and a
//! window of the same height above and below, as a table of the rows that
//! lie there, under a spacer row as tall as the rows left out above them, so
//! that the table adds up the tops of its rows from the same sum as the whole
//! table does, to the last bit, and each row lies where it would in the whole
//! table.  Where it lies is a matter of the scroll offset, which a widget
//! sees only as the part of itself that is in view when it handles an event,
//! so the widget keeps the rows that it built in its state, and asks for
//! the layout again as soon as a row in view lies outside them, which iced
//! does before it draws the next frame.  It draws the mark of the selected
//! row and reports its area under an identity as the table of
//! [`marked_row`](crate::front::view::marked_row) does, whether the row is
//! built or not, so that the list scrolls to a row that is out of sight.

use std::ops::Range;

use iced::{
    Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector,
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
    widget::space,
};

use super::heights::Heights;
use crate::front::{Message, view::theme};

/// Rows that the first layout builds, before the widget has seen how much
/// of itself is in view
const FIRST: usize = 64;

/// Makes the table of the rows in a range, which a spacer of the height given
/// stands above
type Build<'a> = Box<dyn Fn(Range<usize>, f32) -> Element<'a, Message> + 'a>;

pub(super) struct Rows<'a> {
    heights: Heights,
    selected: Option<usize>,
    id: &'static str,
    build: Build<'a>,
    /// Table of the rows that the widget has built
    content: Element<'a, Message>,
    built: Range<usize>,
}

/// What the widget keeps between views
#[derive(Default)]
struct State {
    /// Rows that the next layout builds, once an event has shown which
    /// rows are in view
    want: Option<Range<usize>>,
}

impl<'a> Rows<'a> {
    /// Returns the rows that `heights` tells the height of, with the row
    /// `selected` marked and reported under `id`, where `build` makes the
    /// table of the rows in a range
    pub(super) fn new(
        heights: Heights,
        selected: Option<usize>,
        id: &'static str,
        build: impl Fn(Range<usize>, f32) -> Element<'a, Message> + 'a,
    ) -> Self {
        Self {
            heights,
            selected,
            id,
            build: Box::new(build),
            content: space().into(),
            built: 0..0,
        }
    }

    /// Returns the area of the selected row in the widget at `bounds`
    fn marked(&self, bounds: Rectangle) -> Option<Rectangle> {
        let (top, height) = self.heights.span(self.selected?)?;
        let y = bounds.y + top;
        // The table marks the union of the cells, whose height is a difference of two
        // offsets, so that the area is the same to the last bit
        Some(Rectangle {
            y,
            height: (y + height) - y,
            ..bounds
        })
    }

    /// Returns where the table of the built rows lies
    fn table(layout: Layout<'_>) -> Layout<'_> {
        layout
            .children()
            .next()
            .expect("the layout holds the table of the built rows")
    }
}

impl<'a> From<Rows<'a>> for Element<'a, Message> {
    fn from(rows: Rows<'a>) -> Self {
        Element::new(rows)
    }
}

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

#[cfg(test)]
mod tests;
