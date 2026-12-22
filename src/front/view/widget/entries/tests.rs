// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use iced::{
    Element, Rectangle, Size, Vector,
    advanced::widget::{
        Id, Operation,
        operation::{Scrollable, scrollable},
    },
    widget::{column, operation::AbsoluteOffset, scrollable as scroll, text},
    window,
};

use super::entries;
use crate::front::{Message, view::widget::probe::Rig};

const WINDOW: Size = Size::new(400.0, 300.0);

const LIST: &str = "entries";

/// Returns the entry `index`, two lines tall
fn entry<'a>(index: usize) -> Element<'a, Message> {
    column![text(format!("Entry {index}")), text("and below it")]
        .spacing(5.0)
        .into()
}

/// Returns the entries `count` of them, in a scrollable that builds only
/// those near the window
fn windowed<'a>(count: usize) -> Element<'a, Message> {
    scroll(entries(count, 10.0, |range| range.map(entry).collect()))
        .id(LIST)
        .into()
}

/// Returns the same entries in a column that builds them all
fn whole<'a>(count: usize) -> Element<'a, Message> {
    scroll(column((0..count).map(entry)).spacing(10.0))
        .id(LIST)
        .into()
}

/// What an operation finds in the list: the part in view, the height of
/// all the entries, and the text of every entry built with its place
#[derive(Default)]
struct Peek {
    view: Option<Rectangle>,
    content: f32,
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
        if id == Some(&Id::new(LIST)) {
            self.view = Some(Rectangle {
                y: bounds.y + translation.y,
                ..bounds
            });
            self.content = content_bounds.height;
        }
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.texts.push((bounds, text.to_owned()));
    }
}

/// Scrolls the list to `offset` and draws a frame, as iced does
fn scrolled(rig: &mut Rig<'_>, offset: f32) -> Peek {
    let to = AbsoluteOffset {
        x: None,
        y: Some(offset),
    };
    rig.operate(&mut scrollable::scroll_to(Id::new(LIST), to));
    let _ = rig.send(&iced::Event::Window(window::Event::RedrawRequested(
        Instant::now(),
    )));
    let mut peek = Peek::default();
    rig.operate(&mut peek);
    peek
}

#[test]
fn a_long_column_builds_the_entries_near_the_window_only() {
    let mut rig = Rig::sized(windowed(1_000), WINDOW);
    let all = scrolled(&mut Rig::sized(whole(1_000), WINDOW), 0.0)
        .texts
        .len();
    [0.0, 10_000.0, 1.0e9].into_iter().for_each(|offset| {
        let built = scrolled(&mut rig, offset).texts.len();
        assert!(built * 10 < all, "{built} texts built of {all} at {offset}");
    });
}

#[test]
fn the_window_shows_what_the_whole_column_shows_at_every_offset() {
    let mut near = Rig::sized(windowed(500), WINDOW);
    let mut every = Rig::sized(whole(500), WINDOW);
    let end = scrolled(&mut every, 1.0e9);
    assert!(end.content > 10_000.0);
    [
        0.0,
        1.0,
        777.0,
        5_000.0,
        7_654.5,
        end.content / 2.0,
        end.content - 1.0,
        1.0e9,
    ]
    .into_iter()
    .for_each(|offset| {
        let (peek, full) = (scrolled(&mut near, offset), scrolled(&mut every, offset));
        assert_eq!(peek.view, full.view, "the view at offset {offset}");
        assert_eq!(
            peek.content, full.content,
            "the height of the column at offset {offset}"
        );
        let seen = |peek: &Peek| {
            let view = peek.view.expect("the column scrolls");
            let mut seen: Vec<_> = peek
                .texts
                .iter()
                .filter(|(bounds, _)| bounds.intersects(&view))
                .cloned()
                .collect();
            seen.sort_by(|(a, _), (b, _)| a.y.total_cmp(&b.y));
            seen
        };
        assert!(!seen(&peek).is_empty());
        // Each text must lie exactly where the whole column lays it, as one a hair off a
        // pixel boundary may be drawn a pixel off
        assert_eq!(seen(&peek), seen(&full), "at offset {offset}");
    });
}

#[test]
fn a_short_column_builds_every_entry() {
    let count = |element| scrolled(&mut Rig::sized(element, WINDOW), 0.0).texts.len();
    assert_eq!(count(windowed(10)), count(whole(10)));
}

#[test]
fn a_list_scrolled_to_its_end_shows_its_end_once_it_shrinks() {
    let mut near = Rig::sized(windowed(200), WINDOW);
    let _ = scrolled(&mut near, 1.0e9);
    near.rebuilt(windowed(80));
    let _ = near.send(&iced::Event::Window(window::Event::RedrawRequested(
        Instant::now(),
    )));
    let mut peek = Peek::default();
    near.operate(&mut peek);
    let full = scrolled(&mut Rig::sized(whole(80), WINDOW), 1.0e9);
    let seen = |peek: &Peek| {
        let view = peek.view.expect("the column scrolls");
        peek.texts
            .iter()
            .filter(|(bounds, _)| bounds.intersects(&view))
            .map(|(_, text)| text.clone())
            .collect::<Vec<_>>()
    };
    assert!(seen(&peek).iter().any(|text| text == "Entry 79"));
    assert_eq!(seen(&peek), seen(&full));
}
