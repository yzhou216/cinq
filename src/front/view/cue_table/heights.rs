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

use std::{ops::Range, sync::Arc};

use super::ROW_SEPARATOR;
use crate::front::layout::Tops;

mod measure;
mod predict;

pub(super) use predict::heights;

/// Where the rows of the cue list lie from the top of the table
pub(super) struct Heights {
    /// Height of each row
    rows: Vec<f32>,
    /// Distance from the top of the table to the top of each row, which
    /// lies below the header, shared with the operations that page by them,
    /// and the height of all the rows
    tops: Arc<[f32]>,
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
        Self {
            rows,
            tops: tops.into(),
            total,
        }
    }

    /// Returns where the rows start, for a table whose top lies at `origin`
    pub(super) fn tops(&self, origin: f32) -> Tops {
        Tops::of(origin, Arc::clone(&self.tops))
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

#[cfg(test)]
pub(super) mod tests;
