// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the rows lie in a measured list, found by a search in the tops of
//! the rows, so that a list of thousands of rows costs a few steps for each
//! key
//!
//! Rows that a long name wraps are taller than the rest.  Where the rows
//! tell where they start, the tops are theirs, and where they tell nothing,
//! the rows are taken to be as tall as the average.

use super::viewport::Shape;

/// Returns the first row in `low..high` that `before` does not hold for,
/// or `high` where it holds for all, `before` holding for the rows in front
/// of that row only
fn partition(low: usize, high: usize, before: &impl Fn(usize) -> bool) -> usize {
    if low >= high {
        return low;
    }
    let middle = low + (high - low) / 2;
    if before(middle) {
        partition(middle + 1, high, before)
    } else {
        partition(low, middle, before)
    }
}

impl Shape {
    /// Returns the shape with the list scrolled to `scrolled`
    pub(in crate::front::update) fn at(&self, scrolled: f32) -> Self {
        Self {
            scrolled,
            tops: self.tops.clone(),
            ..*self
        }
    }

    /// Returns where `row` of a list of `rows` rows starts, or where the
    /// content ends for a row past the last
    pub(in crate::front::update) fn top(&self, row: usize, rows: usize) -> f32 {
        if row >= rows {
            self.content
        } else if self.tops.hold(rows) {
            self.tops.top(row).unwrap_or(self.content)
        } else {
            row as f32 * (self.content / rows as f32)
        }
    }

    /// Returns the row of a list of `rows` rows that lies at `y`, counted
    /// from the top of the content, the first row for a `y` above it
    pub(in crate::front::update) fn row_at(&self, y: f32, rows: usize) -> usize {
        partition(0, rows, &|row| self.top(row, rows) <= y)
            .saturating_sub(1)
            .min(rows.saturating_sub(1))
    }

    /// Returns where scrolling by `by` rows takes the list, counting the
    /// rows from the one that lies at the top of the view, and not stopping
    /// at either end of the content
    pub(in crate::front::update) fn scrolled_by(&self, by: isize, rows: usize) -> f32 {
        let from = self.row_at(self.scrolled, rows);
        let to = from.saturating_add_signed(by).min(rows);
        self.scrolled + (self.top(to, rows) - self.top(from, rows))
    }

    /// Returns how many rows fit whole in the view from the row at the top
    /// of it, in a list of `rows` rows.  Room that is left past the last row
    /// counts as rows of the average height, so that a list shorter than its
    /// view still has a page of rows.
    pub(in crate::front::update) fn fitting(&self, rows: usize) -> usize {
        if self.content <= 0.0 {
            return 0;
        }
        let from = self.row_at(self.scrolled, rows);
        let end = self.top(from, rows) + self.view;
        let spare = ((end - self.content) / (self.content / rows as f32)).max(0.0);
        partition(from, rows, &|row| self.top(row + 1, rows) <= end) - from + spare as usize
    }

    /// Returns the first and the last row, counted from zero, that are in
    /// view in a list of `rows` rows, or `None` for no rows.  A row is in
    /// view when more than half of it shows, so that the scroll offset, which
    /// the list reports in whole pixels, never decides the rows that a key
    /// moves between.  Not even one row fitting leaves the first row as both.
    pub(in crate::front::update) fn rows_in_view(&self, rows: usize) -> Option<(usize, usize)> {
        let last_row = rows.checked_sub(1)?;
        let middle = |row: usize| (self.top(row, rows) + self.top(row + 1, rows)) / 2.0;
        let first = partition(0, rows, &|row| middle(row) <= self.scrolled).min(last_row);
        let bottom = partition(0, rows, &|row| middle(row) < self.scrolled + self.view);
        Some((first, bottom.saturating_sub(1).clamp(first, last_row)))
    }
}
