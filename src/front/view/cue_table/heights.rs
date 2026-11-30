// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Heights of the rows of the cue list, worked out before any row is laid out
//!
//! A row is as tall as its tallest cell, and a cell is as tall as the lines
//! of text that it holds, since each text lines up with the others in one
//! monospace font.  The Name column takes the room that is left, and every
//! other column is as wide as its widest text by the columns of the font.
//! That holds for a plain text only, since a system may set another text,
//! such as a Chinese one, in another font, so that it wraps in the room of
//! its column.  The text of every column is therefore counted.  A text that
//! fits its room by the columns of the font takes one line, and any other
//! goes to the text engine of iced, so that the line breaks are those of the
//! drawn cell by construction, whatever the break rules of the engine are.
//!
//! The room of each cell is worked out as the table works it out, which the
//! prediction replays only while the columns fit the room of the table.  It
//! gives way to none otherwise, so that a window too narrow for its columns
//! is laid out as it always was.

use std::{cell::RefCell, collections::HashMap, ops::Range, sync::LazyLock};

use iced::{
    Font, Size,
    advanced::text::{self as core_text, Paragraph as _},
    alignment,
    font::Weight,
    widget::text::{LineHeight, Shaping, Wrapping},
};
use unicode_width::UnicodeWidthStr;

use super::{
    CELL_PADDING, CELL_SPACE, INDENT, RADIO, ROW_PADDING, ROW_SEPARATOR,
    cells::{name_text, state_lines},
    columns::Column,
    fitting::Fitted,
    layout::Layout,
};
use crate::{
    back::{Cue, Kind},
    front::{
        App, faults,
        view::{FONT, Paragraph, TEXT_SIZE, char_width, line_height},
    },
};

/// Entries that the memory of measured texts keeps before it starts over
const KEPT: usize = 8192;

/// How the cells of the list wrap a text that has a word too wide for them
const BROKEN: Wrapping = Wrapping::WordOrGlyph;

/// Where the rows of the cue list lie from the top of the table
pub(super) struct Heights {
    /// Height of each row
    rows: Vec<f32>,
    /// Distance from the top of the table to the top of each row, which
    /// lies below the header, and the height of all the rows
    tops: Vec<f32>,
    total: f32,
}

impl Heights {
    fn of(rows: Vec<f32>) -> Self {
        // The table adds each row to the top of the row before it, from the
        // header, which takes no height, so that the sums are its own
        let (tops, _) = rows.iter().fold(
            (Vec::with_capacity(rows.len()), (0.0_f32, 0.0_f32)),
            |(mut tops, (top, above)), &height| {
                let top = top + (above + ROW_SEPARATOR);
                tops.push(top);
                (tops, (top, height))
            },
        );
        let total = tops
            .last()
            .zip(rows.last())
            .map_or(0.0, |(top, height)| top + height);
        Self { rows, tops, total }
    }

    pub(super) fn count(&self) -> usize {
        self.rows.len()
    }

    /// Returns the height of the whole table
    pub(super) fn total(&self) -> f32 {
        self.total
    }

    /// Returns the top of `row` and its height
    pub(super) fn span(&self, row: usize) -> Option<(f32, f32)> {
        Some((*self.tops.get(row)?, self.rows[row]))
    }

    /// Returns the height of the spacer that stands in the place of the rows
    /// before `row`, which a table adds to its separator to get the top of `row`
    pub(super) fn origin(&self, row: usize) -> f32 {
        self.tops.get(row).map_or(0.0, |top| top - ROW_SEPARATOR)
    }

    /// Returns the rows that lie in part between `from` and `to`, counted
    /// in pixels from the top of the table
    pub(super) fn within(&self, from: f32, to: f32) -> Range<usize> {
        let first = self
            .tops
            .partition_point(|&top| top <= from)
            .saturating_sub(1);
        let end = self.tops.partition_point(|&top| top < to);
        first.min(end)..end
    }
}

/// Returns the heights of the rows that `layout` shows in the columns that
/// `columns` fits in `room`, or none where the columns leave a name too
/// little room for the prediction to hold.  The names of collapsed groups
/// end with their count where `counting`.
pub(super) fn heights(
    app: &App,
    layout: &Layout,
    columns: &[Fitted],
    room: f32,
    counting: bool,
) -> Option<Heights> {
    let fixed: f32 = columns.iter().filter_map(|&(_, width)| width).sum();
    // Room that the table leaves the name, as it divides what the others leave
    let name =
        (room - fixed) - CELL_SPACE * columns.len().saturating_sub(1) as f32 - 2.0 * CELL_PADDING;
    // Columns of fixed width that hold plain text, with the room that each leaves its text and how
    // it wraps there: the Number column shares its room with the radio beside the number, which
    // wraps by word only
    let texted: Vec<(Column, f32, Wrapping)> = columns
        .iter()
        .filter(|&&(column, _)| column != Column::State)
        .filter_map(|&(column, width)| {
            width.map(|width| match column {
                Column::Number => (column, width - RADIO, Wrapping::Word),
                _ => (column, width, BROKEN),
            })
        })
        .collect();
    let state = columns
        .iter()
        .find(|&&(column, _)| column == Column::State)
        .and_then(|&(_, width)| width);
    let failing = faults::failing(app);
    let line = line_height();
    // The text engine adds the line height once for each line, which rounds
    // otherwise than a product does
    let stacked = |lines: usize| (0..lines).fold(0.0, |height, _| height + line);
    let height = |lines: usize| stacked(lines) + 2.0 * ROW_PADDING;
    layout
        .rows()
        .into_iter()
        .map(|cue| {
            let room = name - named(layout, cue);
            // A name that leaves a column of the font or less could not be told from a wrap gone wrong
            (room >= char_width()).then(|| {
                let bold = cue.kind == Kind::Group;
                let named = lines(&name_text(app, layout, cue, counting), room, bold, BROKEN);
                let plain = texted.iter().map(|&(column, width, wrapping)| {
                    let text = column.text(&app.workspace, &layout.groups, layout.patched(), cue);
                    height(lines(&text, width, false, wrapping))
                });
                let stated = state.map(|width| {
                    let shown = state_lines(app, layout, cue, &failing);
                    shown.iter().fold(0.0, |total, (text, _)| {
                        total + stacked(lines(text, width, false, BROKEN))
                    }) + 2.0 * ROW_PADDING
                });
                [height(1), height(named)]
                    .into_iter()
                    .chain(plain)
                    .chain(stated)
                    .fold(0.0, f32::max)
            })
        })
        .collect::<Option<Vec<_>>>()
        .map(Heights::of)
}

/// Returns the width of what lies before the name of `cue` in its cell: the
/// indent of its depth and the mark of a group, or the gutter that stands for it
fn named(layout: &Layout, cue: &Cue) -> f32 {
    let indent = f32::from(layout.depth(cue)) * INDENT as f32 * char_width();
    let mark = if cue.kind == Kind::Group {
        *MARK
    } else {
        layout.gutter() as f32 * char_width()
    };
    indent + mark
}

/// Width of the mark of a group, as a text draws it
static MARK: LazyLock<f32> =
    LazyLock::new(|| paragraph("- ", f32::INFINITY, Weight::Normal, BROKEN).min_width());

/// Returns the lines that `text` takes in `width` pixels, where each line
/// that the text breaks at begins another
fn lines(text: &str, width: f32, bold: bool, wrapping: Wrapping) -> usize {
    let weight = if bold { Weight::Bold } else { Weight::Normal };
    text.split('\n')
        .map(|part| {
            // A fit of a pixel to spare needs no engine, whatever its rounding.  The
            // columns of a text that is not ASCII, or is bold, are not those of the font
            let fits =
                !bold && part.is_ascii() && part.width() as f32 * char_width() <= width - 1.0;
            if fits {
                1
            } else {
                measured(part, width, weight, wrapping)
            }
        })
        .sum()
}

/// Returns the lines that the text engine breaks `text` into in `width`
/// pixels, as a text of the list is drawn, which it remembers
fn measured(text: &str, width: f32, weight: Weight, wrapping: Wrapping) -> usize {
    thread_local! {
        static KNOWN: RefCell<HashMap<(String, u32, Weight, Wrapping), usize>> = RefCell::default();
    }
    let key = (text.to_owned(), width.to_bits(), weight, wrapping);
    KNOWN.with_borrow_mut(|known| {
        if known.len() >= KEPT {
            known.clear();
        }
        *known.entry(key).or_insert_with(|| {
            let height = paragraph(text, width, weight, wrapping).min_bounds().height;
            ((height / line_height()).round() as usize).max(1)
        })
    })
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
pub(super) mod tests;
