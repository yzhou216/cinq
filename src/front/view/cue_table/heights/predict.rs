// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The prediction of the heights of the rows, which replays the room that the
//! table gives each cell

use iced::{font::Weight, widget::text::Wrapping};

use super::{
    Heights,
    measure::{self, BROKEN, lines, named},
};
use crate::{
    back::{Cue, Kind, OutputId},
    front::{
        App, faults,
        view::{
            char_width,
            cue_table::{
                CELL_PADDING, CELL_SPACE, RADIO, ROW_PADDING,
                cells::{Names, name_text, state_lines},
                columns::Column,
                fitting::Fitted,
                layout::Layout,
            },
            line_height,
        },
    },
};

/// Column of fixed width that holds plain text, with the room that it
/// leaves its text and how the text wraps there
type Texted = (Column, f32, Wrapping);

/// The columns of the table as the prediction replays them
struct Plan<'a> {
    app: &'a App,
    layout: &'a Layout<'a>,
    /// How the names of collapsed groups end
    names: Names,
    /// Room that the table leaves the name, as it divides what the others leave
    name: f32,
    texted: Vec<Texted>,
    state: Option<f32>,
    failing: Vec<OutputId>,
}

/// Returns the heights of the rows that `layout` shows in the columns that
/// `columns` fits in `room`, or none where the columns leave a name too
/// little room for the prediction to hold.  The names of collapsed groups
/// end as `names` say.
pub(in super::super) fn heights(
    app: &App,
    layout: &Layout,
    columns: &[Fitted],
    room: f32,
    names: Names,
) -> Option<Heights> {
    let plan = Plan {
        app,
        layout,
        names,
        name: name_room(columns, room),
        texted: texted(columns),
        state: state_width(columns),
        failing: faults::failing(app),
    };
    measure::pass(|| {
        layout
            .numbered()
            .into_iter()
            .map(|(row, cue)| plan.row(row, cue))
            .collect::<Option<Vec<_>>>()
    })
    .map(Heights::of)
}

/// Returns the room that the table leaves the Name column in `room`
fn name_room(columns: &[Fitted], room: f32) -> f32 {
    let fixed: f32 = columns.iter().filter_map(|&(_, width)| width).sum();
    (room - fixed) - CELL_SPACE * columns.len().saturating_sub(1) as f32 - 2.0 * CELL_PADDING
}

/// Returns the columns of fixed width that hold plain text: the Number column
/// shares its room with the radio beside the number, which wraps by word only
fn texted(columns: &[Fitted]) -> Vec<Texted> {
    columns
        .iter()
        .filter(|&&(column, _)| column != Column::State)
        .filter_map(|&(column, width)| {
            width.map(|width| match column {
                Column::Number => (column, width - RADIO, Wrapping::Word),
                _ => (column, width, BROKEN),
            })
        })
        .collect()
}

fn state_width(columns: &[Fitted]) -> Option<f32> {
    columns
        .iter()
        .find(|&&(column, _)| column == Column::State)
        .and_then(|&(_, width)| width)
}

/// Returns the height of `lines` lines of text, which the text engine adds
/// the line height to once for each line, so that it rounds otherwise than a
/// product does
fn stacked(lines: usize) -> f32 {
    let line = line_height();
    (0..lines).fold(0.0, |height, _| height + line)
}

/// Returns the height of a cell of `lines` lines
fn cell(lines: usize) -> f32 {
    stacked(lines) + 2.0 * ROW_PADDING
}

impl Plan<'_> {
    /// Returns the height of `cue`, which lies in `row`, or none where its
    /// name has a column of the font or less, which could not be told from a
    /// wrap gone wrong
    fn row(&self, row: usize, cue: &Cue) -> Option<f32> {
        let room = self.name - named(self.layout, cue);
        (room >= char_width()).then(|| {
            [cell(1), self.named(cue, room)]
                .into_iter()
                .chain(self.plain(row))
                .chain(self.stated(cue))
                .fold(0.0, f32::max)
        })
    }

    fn named(&self, cue: &Cue, room: f32) -> f32 {
        let weight = match cue.kind {
            Kind::Group => Weight::Bold,
            _ => Weight::Normal,
        };
        let text = name_text(self.app, self.layout, cue, self.names);
        cell(lines(&text, room, weight, BROKEN))
    }

    /// Returns the height of the cell of each plain column in `row`
    fn plain(&self, row: usize) -> impl Iterator<Item = f32> {
        self.texted.iter().map(move |&(column, width, wrapping)| {
            let known = self.layout.known();
            let text = &column.texts(&self.app.workspace, &self.layout.groups, known)[row];
            cell(lines(text, width, Weight::Normal, wrapping))
        })
    }

    /// Returns the height of the State cell, whose lines stack one by one
    fn stated(&self, cue: &Cue) -> Option<f32> {
        self.state.map(|width| {
            let shown = state_lines(self.app, self.layout, cue, &self.failing);
            shown.iter().fold(0.0, |total, (text, _)| {
                total + stacked(lines(text, width, Weight::Normal, BROKEN))
            }) + 2.0 * ROW_PADDING
        })
    }
}
