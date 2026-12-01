// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{app, peek::scrolled, rig};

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
