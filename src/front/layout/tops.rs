// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the rows of a list lie, which the list tells to the operations that
//! pass through it

use std::sync::Arc;

/// Top of each row of a list, counted from `origin`, the top of the list
/// in the layout of the window.  The tops are shared, so that a list that
/// tells them to each operation copies none.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tops {
    origin: f32,
    rows: Arc<[f32]>,
}

impl Tops {
    pub fn of(origin: f32, rows: Arc<[f32]>) -> Self {
        Self { origin, rows }
    }

    /// Returns the tops counted from `origin`, a place in the layout of the
    /// window, in place of the origin that they were told with
    pub fn counted_from(self, origin: f32) -> Self {
        Self {
            origin: self.origin - origin,
            ..self
        }
    }

    /// Returns the top of `row`, or `None` past the last
    pub fn top(&self, row: usize) -> Option<f32> {
        self.rows.get(row).map(|top| top + self.origin)
    }

    /// Returns whether the tops are those of `rows` rows
    pub fn hold(&self, rows: usize) -> bool {
        self.rows.len() == rows
    }
}
