// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Operation that measures a scrollable as it is laid out

use std::any::Any;

use iced::{
    Rectangle, Vector,
    advanced::widget::{
        Id,
        operation::{Operation, Outcome, Scrollable},
    },
};

use crate::front::layout::Tops;

/// How a scrollable sits in its view
#[derive(Debug, Clone)]
pub struct Shape {
    /// Height of the part in view
    pub view: f32,
    /// Height of all the content
    pub content: f32,
    /// How far the content has scrolled
    pub scrolled: f32,
    /// Where each row of the content starts, when the rows tell it, and
    /// none otherwise, when the rows are as tall as the average
    pub tops: Tops,
}

pub(super) struct Viewport {
    id: &'static str,
    found: Option<Shape>,
    /// Whether the visit is within the scrollable that `id` names
    within: bool,
    content: f32,
}

impl Viewport {
    pub(super) fn of(id: &'static str) -> Self {
        Self {
            id,
            found: None,
            within: false,
            content: 0.0,
        }
    }
}

impl Operation<Shape> for Viewport {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Shape>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.within = id == Some(&Id::new(self.id));
        if self.within {
            self.content = content_bounds.y;
            self.found = Some(Shape {
                view: bounds.height,
                content: content_bounds.height,
                scrolled: translation.y,
                tops: Tops::default(),
            });
        }
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        let Some(tops) = state.downcast_ref::<Tops>().filter(|_| self.within) else {
            return;
        };
        self.found = self.found.take().map(|shape| Shape {
            tops: tops.clone().counted_from(self.content),
            ..shape
        });
    }

    fn finish(&self) -> Outcome<Shape> {
        self.found.clone().map_or(Outcome::None, Outcome::Some)
    }
}
