// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use iced::{
    Rectangle, Vector,
    advanced::widget::{
        Id, Operation,
        operation::{Scrollable, scrollable},
    },
    widget::operation::AbsoluteOffset,
    window,
};

use crate::front::{
    layout::{CUES, SELECTED},
    view::widget::probe::Rig,
};

/// What an operation finds in the list: the part in view, the height of all
/// the rows, the area of the selected row, and the text of every cell
#[derive(Default)]
pub(super) struct Peek {
    pub(super) view: Option<Rectangle>,
    pub(super) content: f32,
    pub(super) selected: Option<Rectangle>,
    pub(super) texts: Vec<(Rectangle, String)>,
}

impl Operation for Peek {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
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
        if id == Some(&Id::new(CUES)) {
            self.view = Some(Rectangle {
                y: bounds.y + translation.y,
                ..bounds
            });
            self.content = content_bounds.height;
        }
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&Id::new(SELECTED)) {
            self.selected = Some(bounds);
        }
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.texts.push((bounds, text.to_owned()));
    }
}

impl Peek {
    pub(super) fn seen(&self) -> Vec<String> {
        let view = self.view.expect("the list scrolls");
        let mut seen: Vec<_> = self
            .texts
            .iter()
            .filter(|(bounds, _)| bounds.intersects(&view))
            .collect();
        seen.sort_by(|(a, _), (b, _)| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        seen.into_iter().map(|(_, text)| text.clone()).collect()
    }
}

/// Scrolls the list to `offset` and draws a frame, as iced does
pub(super) fn scrolled(rig: &mut Rig<'_>, offset: f32) -> Peek {
    let to = AbsoluteOffset {
        x: None,
        y: Some(offset),
    };
    rig.operate(&mut scrollable::scroll_to(Id::new(CUES), to));
    let _ = rig.send(&iced::Event::Window(window::Event::RedrawRequested(
        Instant::now(),
    )));
    let mut peek = Peek::default();
    rig.operate(&mut peek);
    peek
}
