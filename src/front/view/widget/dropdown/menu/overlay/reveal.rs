// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Operation that scrolls the menu to a row

use iced::{
    Rectangle, Renderer, Vector,
    advanced::{
        Shell,
        layout::Layout,
        widget::{
            Id,
            operation::{self, Operation},
        },
    },
    widget::operation::AbsoluteOffset,
};

use super::Menu;
use crate::front::{
    Message,
    stepping::reveal,
    view::{line_height, widget::dropdown::PADDING},
};

/// Operation that scrolls the menu as little as it takes to show the span
/// from `top` to `bottom`, in pixels below the top of the first option
struct Reveal {
    top: f32,
    bottom: f32,
}

impl Menu<'_> {
    /// Scrolls the highlighted option into view, once after the highlight
    /// has moved
    pub(super) fn reveal_highlight(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.choice.shared.reveal.replace(false)
            && let Some(row) = self.choice.highlighted()
        {
            let height = line_height() + PADDING.y();
            let top = height * row as f32;
            let reveal = &mut Reveal {
                top,
                bottom: top + height,
            };
            self.content
                .as_widget_mut()
                .operate(self.tree, layout, renderer, reveal);
            shell.request_redraw();
        }
    }
}

impl Operation for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn operation::Scrollable,
    ) {
        if let Some(offset) = reveal(self.top, self.bottom, translation.y, bounds.height) {
            state.scroll_to(AbsoluteOffset {
                x: None,
                y: Some(offset),
            });
        }
    }
}
