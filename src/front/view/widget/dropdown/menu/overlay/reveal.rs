// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Operation that scrolls the menu to a row

use iced::{
    Rectangle, Vector,
    advanced::widget::{
        Id,
        operation::{self, Operation},
    },
    widget::operation::AbsoluteOffset,
};

use crate::front::stepping::reveal;

/// Operation that scrolls the menu as little as it takes to show the span
/// from `top` to `bottom`, in pixels below the top of the first option
pub(super) struct Reveal {
    pub(super) top: f32,
    pub(super) bottom: f32,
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
