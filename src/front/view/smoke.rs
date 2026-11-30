// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke tests of the views: each builds, lays out, and draws the main
//! window or the stage window on a renderer without a window, across the
//! states and sizes of a show, so that a panic in a view, which would end
//! cinq during a show, fails a test instead
//!
//! The text that the tests read is the text of the text fields, which is all
//! that the widgets of the views report to an operation.

mod cues;
mod fixtures;
mod windows;

use iced::{
    Rectangle, Size,
    advanced::widget::{Id, Operation, operation::TextInput},
    mouse::Cursor,
};

use super::{view, widget::probe::Rig};
use crate::front::App;

/// Window sizes from the smallest that cinq meets to a 4K display
const SIZES: [(f32, f32); 8] = [
    (320.0, 240.0),
    (480.0, 320.0),
    (800.0, 600.0),
    (1024.0, 768.0),
    (1366.0, 768.0),
    (1920.0, 1080.0),
    (2560.0, 1440.0),
    (3840.0, 2160.0),
];

const USUAL: Size = Size::new(1024.0, 768.0);

/// Collects the text of the text fields
#[derive(Default)]
struct Texts(Vec<String>);

impl Operation for Texts {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
        self.0.push(state.text().to_owned());
    }

    fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, text: &str) {
        self.0.push(text.to_owned());
    }
}

fn drawn(mut rig: Rig<'_>) -> Vec<String> {
    rig.draw();
    let _ = rig.interaction(Cursor::Unavailable);
    let mut texts = Texts::default();
    rig.operate(&mut texts);
    texts.0
}

fn main_window(app: &App, size: Size) -> Vec<String> {
    drawn(Rig::sized(view(app), size))
}

fn holds(texts: &[String], wanted: &str) -> bool {
    texts.iter().any(|text| text.contains(wanted))
}
