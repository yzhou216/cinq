// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Table that marks one of its rows
//!
//! iced draws no mark on the rows of a table.  The cells of a row could
//! each draw a background, but a cell shorter than its row would leave part
//! of the row unmarked, as when a long name wraps onto two lines in the
//! cell beside it.  This table draws the background of the selection under
//! the whole row instead, across every column and from the top of its cells
//! to the bottom of the tallest.  It reports the area of the row under an
//! identity as well, through which an operation finds the row, as scrolling
//! it into view does, and tells where every row starts.

use std::sync::Arc;

use iced::{
    Element, Rectangle, Renderer, Theme,
    advanced::{
        layout::Layout,
        renderer::{self, Renderer as _},
        widget::{Id, Operation},
    },
};

use super::wrap::{Intercept, wrap};
use crate::front::{Message, layout::Tops, view::theme};

/// Returns `table` with the row at index `row`, counted below its header,
/// marked and reported under the identity `id`
pub fn marked_row<'a>(
    table: impl Into<Element<'a, Message>>,
    columns: usize,
    row: Option<usize>,
    id: &'static str,
) -> Element<'a, Message> {
    wrap(table, Mark { columns, row, id })
}

struct Mark {
    columns: usize,
    row: Option<usize>,
    id: &'static str,
}

impl Mark {
    fn bounds(&self, layout: Layout<'_>) -> Option<Rectangle> {
        let row = self.row?;
        // iced lays out the cells of a table row by row, header first
        let cells = layout
            .children()
            .skip((row + 1) * self.columns)
            .take(self.columns)
            .map(|cell| cell.bounds())
            .reduce(|cells, cell| cells.union(&cell))?;
        let table = layout.bounds();
        Some(Rectangle {
            x: table.x,
            width: table.width,
            ..cells
        })
    }

    /// Returns where each row below the header starts, which an operation
    /// that measures the list pages by, since a row that wraps is taller than
    /// the rest
    fn tops(&self, layout: Layout<'_>) -> Tops {
        let table = layout.bounds().y;
        let tops: Arc<[f32]> = layout
            .children()
            .skip(self.columns)
            .step_by(self.columns.max(1))
            .map(|cell| cell.bounds().y - table)
            .collect();
        Tops::of(table, tops)
    }
}

impl Intercept for Mark {
    fn under(&self, layout: Layout<'_>, renderer: &mut Renderer, _theme: &Theme) {
        if let Some(bounds) = self.bounds(layout) {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                },
                theme::SELECTION,
            );
        }
    }

    fn operate(&self, layout: Layout<'_>, operation: &mut dyn Operation) {
        if let Some(bounds) = self.bounds(layout) {
            operation.container(Some(&Id::new(self.id)), bounds);
        }
        operation.custom(None, layout.bounds(), &mut self.tops(layout));
    }
}
