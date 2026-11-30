// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod timing;

use std::time::Instant;

use iced::{
    Rectangle, Size, Vector,
    advanced::widget::{
        Id, Operation,
        operation::{Scrollable, scrollable},
    },
    widget::operation::AbsoluteOffset,
    window,
};

use super::super::{SCROLL_BAR, heights::tests::cues, list};
use crate::{
    back::{CueId, fresh},
    front::{
        App,
        layout::{CUES, SELECTED},
        view::widget::probe::Rig,
    },
};

/// Size of the window that the tests lay the list out in
const WINDOW: Size = Size::new(1000.0, 600.0);

/// What an operation finds in the list: the part in view, the height of all
/// the rows, the area of the selected row, and the text of every cell
#[derive(Default)]
struct Peek {
    view: Option<Rectangle>,
    content: f32,
    selected: Option<Rectangle>,
    texts: Vec<(Rectangle, String)>,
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
    fn seen(&self) -> Vec<String> {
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

fn app(count: u32, selected: u32) -> App {
    App {
        workspace: fresh(cues(count, true)),
        ..App::default()
    }
    .navigating(|navigation| navigation.with_selected(Some(CueId(selected))))
}

/// Returns the list of `app` laid out in the window, which builds only the
/// rows near the window from `virtual_from` rows on
fn rig(app: &App, virtual_from: usize) -> Rig<'_> {
    Rig::sized(list(app, WINDOW.width - SCROLL_BAR, virtual_from), WINDOW)
}

/// Scrolls the list to `offset` and draws a frame, as iced does
fn scrolled(rig: &mut Rig<'_>, offset: f32) -> Peek {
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

#[test]
fn a_long_list_builds_the_rows_near_the_window_only() {
    let built = |count: u32| {
        let app = app(count, 1);
        let mut rig = rig(&app, 200);
        let at_start = scrolled(&mut rig, 0.0).texts.len();
        let middle = scrolled(&mut rig, 10_000.0).texts.len();
        let end = scrolled(&mut rig, 1.0e9).texts.len();
        (at_start, middle, end)
    };
    let (start, middle, end) = built(1_000);
    let whole = {
        let app = app(1_000, 1);
        scrolled(&mut rig(&app, usize::MAX), 0.0).texts.len()
    };
    // The fonts of a machine set the columns that fit, and with them the texts of a row, so
    // that the count is no more than a floor for the comparison below, which fails where
    // the list builds whole
    assert!(whole > 1_000, "the whole list builds {whole} texts");
    [start, middle, end].iter().for_each(|&built| {
        assert!(
            built * 4 < whole,
            "the window of 1,000 cues builds {built} of {whole}"
        )
    });
    let (small, ..) = built(500);
    assert!(
        start < small * 2,
        "1,000 cues build {start} texts at the start, 500 build {small}"
    );
}

#[test]
fn a_short_list_builds_every_row() {
    let app = app(150, 1);
    let built = scrolled(&mut rig(&app, 200), 0.0).texts.len();
    let whole = scrolled(&mut rig(&app, usize::MAX), 0.0).texts.len();
    assert_eq!(built, whole);
}

#[test]
fn the_window_shows_what_the_whole_list_shows_at_every_offset() {
    // The cue at row 400 is selected, far below the window at the start
    let app = app(500, 400);
    let mut rows = rig(&app, 200);
    let mut whole = rig(&app, usize::MAX);
    let end = scrolled(&mut whole, 1.0e9);
    assert!(end.content > 10_000.0);
    [
        0.0,
        1.0,
        777.0,
        5_000.0,
        7_654.5,
        9_999.0,
        end.content / 2.0,
        1.0e9,
    ]
    .into_iter()
    .for_each(|offset| {
        let (peek, full) = (scrolled(&mut rows, offset), scrolled(&mut whole, offset));
        assert!(!peek.seen().is_empty());
        assert_eq!(peek.seen(), full.seen(), "at offset {offset}");
        assert_eq!(peek.view, full.view, "the view at offset {offset}");
        assert_eq!(
            peek.content, full.content,
            "the height of the list at offset {offset}"
        );
        assert_eq!(
            peek.selected, full.selected,
            "the selected row at offset {offset}"
        );
        // A text that lies a hair off a pixel boundary may be drawn a pixel off, so each must lie
        // exactly where the whole list lays it
        let off: Vec<_> = peek
            .texts
            .iter()
            .filter(|text| !full.texts.contains(text))
            .take(3)
            .collect();
        assert!(
            off.is_empty(),
            "texts off their place at offset {offset}: {off:?}"
        );
    });
}

#[test]
fn the_selected_row_is_reported_whether_or_not_it_is_built() {
    let app = app(600, 500);
    let mut rig = rig(&app, 200);
    let near = scrolled(&mut rig, 0.0);
    let reported = near.selected.expect("the selected row is reported");
    assert!(reported.y > near.view.expect("a view").height * 10.0);
    assert!(near.texts.iter().all(|(bounds, _)| bounds.y < reported.y));
}
