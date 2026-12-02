// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{
    Point, Rectangle, Size, Vector,
    advanced::widget::{Id, Operation, operation::Outcome},
};

use crate::front::{
    fixtures::Scrolled,
    layout,
    update::rows::scroll::{Locate, Span, scrolling_to, showing_selected},
};

#[test]
fn a_row_far_outside_the_view_scrolls_to_the_middle_and_one_near_it_by_the_least() {
    // View of 23 rows of 20 pixels from row 50, the last in view being row
    // 72, with the three rows of margin that Vim keeps by default
    let scrolling = |row: f32| {
        let span = Span {
            top: row * 20.0,
            height: 20.0,
            margin: 60.0,
        };
        scrolling_to(span, 1000.0, 460.0)
    };
    // In view, clear of the margin, nothing to do
    assert_eq!(scrolling(60.0), None);
    // One row below the view, as GO moves the standby by a row, the least scroll
    assert_eq!(scrolling(73.0), Some(1080.0));
    // Vim measured in a window of 23 rows with scrolloff 3: a jump 12 rows
    // below the view scrolls by the least, and 13 rows below centers
    assert_eq!(scrolling(84.0), Some(1300.0));
    assert_eq!(scrolling(85.0), Some(1480.0));
    // Above the view 6 rows scroll by the least, and 7 rows center
    assert_eq!(scrolling(44.0), Some(820.0));
    assert_eq!(scrolling(43.0), Some(640.0));
    // Row in view but within the margin scrolls by the least too
    assert_eq!(scrolling(52.0), Some(980.0));
}

/// Visits a list whose content starts 300 pixels down and whose view shows
/// 100 of it from `scrolled` on, then a selected row of 20 pixels at `y`
/// when there is one, and returns where the list scrolls to, if it does
fn locating(y: Option<f32>, scrolled: f32) -> Option<f32> {
    let list = |y: f32, height: f32| Rectangle::new(Point::new(0.0, y), Size::new(80.0, height));
    let mut operation = Locate::new(layout::CUES, layout::SELECTED, showing_selected);
    operation.scrollable(
        Some(&Id::new(layout::CUES)),
        list(300.0, 100.0),
        list(300.0, 1000.0),
        Vector::new(0.0, scrolled),
        &mut Scrolled::default(),
    );
    Operation::traverse(&mut operation, &mut |inner: &mut dyn Operation| {
        y.into_iter().for_each(|y| {
            inner.container(Some(&Id::new(layout::SELECTED)), list(y, 20.0));
        });
    });
    let Outcome::Chain(mut chained) = operation.finish() else {
        return None;
    };
    let mut state = Scrolled::default();
    chained.scrollable(
        Some(&Id::new(layout::CUES)),
        list(300.0, 100.0),
        list(300.0, 1000.0),
        Vector::new(0.0, scrolled),
        &mut state,
    );
    state.0
}

#[test]
fn the_list_scrolls_to_center_a_selected_row_far_below_the_view() {
    assert_eq!(locating(Some(500.0), 0.0), Some(160.0));
}

#[test]
fn the_list_scrolls_to_center_a_selected_row_far_above_the_view() {
    assert_eq!(locating(Some(500.0), 600.0), Some(160.0));
}

#[test]
fn the_list_never_scrolls_above_its_start() {
    assert_eq!(locating(Some(300.0), 600.0), Some(0.0));
}

#[test]
fn a_selected_row_in_view_leaves_the_list_where_it_is() {
    assert_eq!(locating(Some(340.0), 0.0), None);
}

#[test]
fn a_list_without_the_selected_row_stays_where_it_is() {
    assert_eq!(locating(None, 0.0), None);
}

#[test]
fn revealing_a_row_taller_than_the_view_twice_leaves_the_list_where_the_first_put_it() {
    // Row of 60 pixels at 100 in a view of 30, as a window shorter than a wrapped row has
    let revealed = |scrolled| showing_selected(100.0, 60.0, scrolled, 30.0);
    let first = revealed(100.0).unwrap_or(100.0);
    assert_eq!(revealed(first), None);
    // Row out of view shows its top, from either side and from far away
    assert_eq!(revealed(0.0), Some(100.0));
    assert_eq!(revealed(400.0), Some(100.0));
    // Row in view, whichever part of it, stays where it is
    assert_eq!(revealed(130.0), None);
    assert_eq!(revealed(115.0), None);
    // View that hangs over either end of the row goes to its top
    assert_eq!(revealed(90.0), Some(100.0));
    assert_eq!(revealed(140.0), Some(100.0));
}
