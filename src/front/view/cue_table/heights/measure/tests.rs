// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::font::Weight;

use super::{BROKEN, Memory, exact, within};

/// Width of a column of a font whose em is 2048 units, at 16 pixels, for an
/// advance of 1233 units, which is a float of few bits
const EXACT_COLUMN: f32 = 1233.0 / 128.0;

/// Width of a column of a font whose em is 1000 units, at 16 pixels, for an
/// advance of 600 units, worked out as the text engine works it out, which
/// rounds
const ROUNDED_COLUMN: f32 = 600.0 * (1.0 / 1000.0) * 16.0;

#[test]
fn columns_add_up_exactly_as_far_as_their_widths_have_bits_to_spare() {
    assert_eq!(exact(EXACT_COLUMN), (1 << 24) / 1233);
    assert_eq!(exact(1.0), 1 << 24);
    assert_eq!(exact(ROUNDED_COLUMN), 3);
}

#[test]
fn text_fits_a_column_sized_to_it_where_the_columns_add_up_exactly() {
    // Numbers of four digits, in the column that the widest of them sizes,
    // as in a show of thousands of cues, and a name as wide as its room
    [1, 4, 12, 48].into_iter().for_each(|columns| {
        let width = columns as f32 * EXACT_COLUMN;
        assert!(within(columns, EXACT_COLUMN, width), "{columns} columns");
        assert!(
            !within(columns + 1, EXACT_COLUMN, width),
            "{columns} columns and one more"
        );
    });
}

#[test]
fn text_with_less_than_a_pixel_to_spare_goes_to_the_engine_where_the_columns_round() {
    let width = 8.0 * ROUNDED_COLUMN;
    assert!(!within(8, ROUNDED_COLUMN, width));
    assert!(within(8, ROUNDED_COLUMN, width + 1.0));
    assert!(within(2, ROUNDED_COLUMN, 2.0 * ROUNDED_COLUMN));
}

/// Returns `count` texts that differ, as the names of the cues of a show do
fn names(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("Gl\u{f6}ckchen {n}")).collect()
}

/// Returns how many of `texts` a prediction measures that `memory` holds no
/// lines of
fn measures(memory: &mut Memory, texts: &[String]) -> usize {
    let room = (400.0_f32.to_bits(), Weight::Normal, BROKEN);
    memory.begin();
    texts
        .iter()
        .filter(|text| {
            let mut measured = false;
            memory.lines(text, room, || {
                measured = true;
                1
            });
            measured
        })
        .count()
}

#[test]
fn memory_holds_every_text_of_a_prediction_however_many() {
    // More than twice the 8,192 texts that the memory once held, as the
    // accented names of a show of thousands of cues are
    let texts = names(20_000);
    let mut memory = Memory::default();
    assert_eq!(measures(&mut memory, &texts), 20_000);
    assert_eq!(measures(&mut memory, &texts), 0);
}

#[test]
fn memory_lets_go_of_texts_that_no_prediction_asks_for_any_more() {
    let mut memory = Memory::default();
    measures(&mut memory, &names(20_000));
    // Fewer texts, as after a switch to a short list
    let few = names(10);
    (0..3).for_each(|_| {
        measures(&mut memory, &few);
    });
    assert_eq!(memory.held(), 10);
}
