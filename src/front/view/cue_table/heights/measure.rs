// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Measures of the texts of the cue list, as the text engine sets them

use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

use iced::{
    Font, Size,
    advanced::text::{self as core_text, Paragraph as _},
    alignment,
    font::Weight,
    widget::text::{LineHeight, Shaping, Wrapping},
};
use unicode_width::UnicodeWidthStr;

use super::super::{INDENT, layout::Layout};
use crate::{
    back::{Cue, Kind},
    front::view::{FONT, Paragraph, TEXT_SIZE, char_width, columns_width, line_height},
};

/// Texts that the memory of measured texts holds past twice those that the
/// latest prediction asked for before it lets go of those that no recent
/// prediction asked for
const SPARE: usize = 4096;

/// How the cells of the list wrap a text that has a word too wide for them
pub(super) const BROKEN: Wrapping = Wrapping::WordOrGlyph;

/// Returns the width of what lies before the name of `cue` in its cell: the
/// indent of its depth and the mark of a group, or the gutter that stands for it
pub(super) fn named(layout: &Layout, cue: &Cue) -> f32 {
    let indent = columns_width(usize::from(layout.depth(cue)) * INDENT);
    let mark = if cue.kind == Kind::Group {
        *MARK
    } else {
        columns_width(layout.gutter())
    };
    indent + mark
}

/// Width of the mark of a group, as a text draws it, measured once,
/// since the font stays the same while the program runs
static MARK: LazyLock<f32> =
    LazyLock::new(|| paragraph("- ", f32::INFINITY, Weight::Normal, BROKEN).min_width());

/// Returns what `predict` works out, as a prediction of its own in the memory
/// of measured texts, which holds those that the latest predictions asked for
pub(super) fn pass<T>(predict: impl FnOnce() -> T) -> T {
    KNOWN.with_borrow_mut(Memory::begin);
    predict()
}

/// Returns the lines that `text` takes in `width` pixels, where each line
/// that the text breaks at begins another
pub(super) fn lines(text: &str, width: f32, weight: Weight, wrapping: Wrapping) -> usize {
    text.split('\n')
        .map(|part| {
            // Columns of a text that is not ASCII, or is bold, are not those of the font
            let fits = weight == Weight::Normal
                && part.is_ascii()
                && within(part.width(), char_width(), width);
            if fits {
                1
            } else {
                measured(part, width, weight, wrapping)
            }
        })
        .sum()
}

/// Returns whether `columns` columns of the font, each `column` pixels wide,
/// fit in `width` pixels as the text engine sets them.  The engine adds the
/// width of one glyph to another, which comes to the product of the columns
/// only while each sum is a float of its own, as it is for a font whose em
/// is a power of two units, so that a column as wide as its widest text
/// holds that text.  Past that, a text with less than a pixel to spare goes
/// to the engine, whatever its rounding.
fn within(columns: usize, column: f32, width: f32) -> bool {
    let slack = if columns <= exact(column) { 0.0 } else { 1.0 };
    columns as f32 * column <= width - slack
}

/// Returns the most columns `column` pixels wide whose widths add up without
/// rounding in any order, since each multiple of the odd part of the
/// significand of the width up to 2^24 is a float of its own
fn exact(column: f32) -> usize {
    let significand = (column.to_bits() & 0x007f_ffff) | 0x0080_0000;
    (1 << 24) / (significand >> significand.trailing_zeros()) as usize
}

thread_local! {
    static KNOWN: RefCell<Memory> = RefCell::default();
}

/// Returns the lines that the text engine breaks `text` into in `width`
/// pixels, as a text of the list is drawn, which it remembers
fn measured(text: &str, width: f32, weight: Weight, wrapping: Wrapping) -> usize {
    KNOWN.with_borrow_mut(|known| {
        known.lines(text, (width.to_bits(), weight, wrapping), || {
            let height = paragraph(text, width, weight, wrapping).min_bounds().height;
            ((height / line_height()).round() as usize).max(1)
        })
    })
}

/// Width, weight, and wrapping that a text is measured in
type Room = (u32, Weight, Wrapping);

/// Lines that the text engine breaks a text into, and the prediction that
/// last asked for them
struct Measure {
    lines: usize,
    asked: u64,
}

/// Memory of the texts that the text engine has measured, which holds those
/// that the latest two predictions asked for, however many there are, so
/// that a frame finds each text of its rows that a frame before it measured
#[derive(Default)]
struct Memory {
    rooms: HashMap<Room, HashMap<String, Measure>>,
    /// Number of the prediction under way
    pass: u64,
    /// Texts that the prediction under way has asked for
    asked: usize,
}

impl Memory {
    /// Starts another prediction.  Once the memory holds more than twice
    /// the texts that the latest prediction asked for, and [`SPARE`] more,
    /// it first lets go of those that neither it nor the one before it asked
    /// for, so that it lets go seldom while the texts stay the same.
    fn begin(&mut self) {
        if self.held() > 2 * self.asked + SPARE {
            let recent = self.pass.saturating_sub(1);
            self.rooms.retain(|_, texts| {
                texts.retain(|_, measure| measure.asked >= recent);
                !texts.is_empty()
            });
        }
        self.pass += 1;
        self.asked = 0;
    }

    fn held(&self) -> usize {
        self.rooms.values().map(HashMap::len).sum()
    }

    /// Returns the lines of `text` in `room`, which `measure` measures unless
    /// the memory holds them
    fn lines(&mut self, text: &str, room: Room, measure: impl FnOnce() -> usize) -> usize {
        let pass = self.pass;
        let texts = self.rooms.entry(room).or_default();
        let (lines, first) = match texts.get_mut(text) {
            Some(known) => {
                let first = known.asked != pass;
                known.asked = pass;
                (known.lines, first)
            }
            None => {
                let lines = measure();
                texts.insert(text.to_owned(), Measure { lines, asked: pass });
                (lines, true)
            }
        };
        self.asked += usize::from(first);
        lines
    }
}

/// Returns `text` as a cell of the list sets it in `width` pixels
fn paragraph(text: &str, width: f32, weight: Weight, wrapping: Wrapping) -> Paragraph {
    Paragraph::with_text(core_text::Text {
        content: text,
        bounds: Size::new(width, f32::INFINITY),
        size: TEXT_SIZE,
        line_height: LineHeight::default(),
        font: Font { weight, ..FONT },
        align_x: core_text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: Shaping::Auto,
        wrapping,
    })
}

#[cfg(test)]
mod tests;
