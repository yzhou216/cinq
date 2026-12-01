// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Choice of the columns of the table of outputs that fit a width, with the
//! Device column given the room that it needs

use iced::Length;
use strum::VariantArray;

use super::{
    super::{char_width, cue_table::CELL_SPACE, giving_way},
    column::Column,
};
use crate::front::App;

/// Columns that the names of outputs take at most before they wrap, so
/// that a long name leaves the device room
pub(super) const NAME_ROOM: f32 = 24.0;

/// Columns that a name and a state keep once they have to give way, few enough
/// for a table beside the sidebar of a window of 512 pixels to keep the device
pub(super) const SQUEEZED: f32 = 8.0;

/// Fewest columns that the Device column keeps, since a device told in a
/// few characters a line is of no use, and the other columns give way
/// before it does
pub(super) const DEVICE_ROOM: f32 = 20.0;

/// Fewest columns that the Device column keeps once the State column has
/// gone, enough for `Default device` on one line, so that a narrow table
/// keeps the channels beside it for as long as it can
const DEVICE_LEAST: f32 = 14.0;

/// Most columns that the Device column asks for to keep a name on one line,
/// past which the name wraps as it does in a narrow table
const DEVICE_WIDEST: f32 = 32.0;

/// What gives way to the Device column, the first to go first
#[derive(PartialEq)]
pub(super) enum Yield {
    /// The column goes, since the inspector and the sidebar tell the same of
    /// the selected output
    Drop(Column),
    /// The state wraps within [`SQUEEZED`] columns
    State,
    /// The name wraps within [`SQUEEZED`] columns
    Name,
}

/// Returns the width that the Device column needs to keep its widest text
/// on one line, at most [`DEVICE_WIDEST`] columns, so that a name too long
/// for any table does not drive the New cues column away
fn device_wanted(app: &App) -> f32 {
    Column::Device
        .widest(app)
        .clamp(DEVICE_ROOM * char_width(), DEVICE_WIDEST * char_width())
}

/// Returns the columns that show and their widths, as many as keep the
/// device on one line, or [`DEVICE_ROOM`] columns once the New cues column
/// has gone, in `room`, with the others giving way in turn, the State and
/// Channels columns last of all, or as few as they can, and then the name and
/// the state back at the width of their text for as much as the device does
/// not need
pub(super) fn fitting(app: &App, room: f32) -> Vec<(Column, Length)> {
    let columns = giving_way(
        &[
            Yield::Drop(Column::NewCues),
            Yield::State,
            Yield::Name,
            Yield::Drop(Column::State),
            Yield::Drop(Column::Channels),
        ],
        |gone| {
            Column::VARIANTS
                .iter()
                .filter(|&&column| !gone.contains(&Yield::Drop(column)))
                .map(|&column| (column, column.width(app, gone)))
                .collect::<Vec<_>>()
        },
        |columns| device_room(columns, room) >= device_needed(app, columns),
    );
    let spare = device_room(&columns, room) - device_wanted(app);
    regrown(app, columns, spare.max(0.0))
}

/// Returns the width that the Device column needs beside the other `columns`,
/// which is less once the New cues column has gone, and less again once the
/// State column has gone too
fn device_needed(app: &App, columns: &[(Column, Length)]) -> f32 {
    let shows = |shown: Column| columns.iter().any(|(column, _)| *column == shown);
    match (shows(Column::NewCues), shows(Column::State)) {
        (true, _) => device_wanted(app),
        (false, true) => DEVICE_ROOM * char_width(),
        (false, false) => DEVICE_LEAST * char_width(),
    }
}

/// Returns `columns` with the Name and State columns grown back toward the
/// width of their text, in turn, by as many pixels of `spare` as they take
fn regrown(app: &App, columns: Vec<(Column, Length)>, spare: f32) -> Vec<(Column, Length)> {
    columns
        .into_iter()
        .scan(spare, |spare, (column, width)| {
            let grown = match (column, width, column.width(app, &[])) {
                (Column::Name | Column::State, Length::Fixed(now), Length::Fixed(whole)) => {
                    let grown = whole.min(now + *spare).max(now);
                    *spare -= grown - now;
                    Length::Fixed(grown)
                }
                _ => width,
            };
            Some((column, grown))
        })
        .collect()
}

/// Returns the width that the Device column has in `room` beside the other
/// `columns`
pub(super) fn device_room(columns: &[(Column, Length)], room: f32) -> f32 {
    let fixed: f32 = columns
        .iter()
        .filter_map(|(_, width)| match width {
            Length::Fixed(width) => Some(*width),
            _ => None,
        })
        .sum();
    room - fixed - CELL_SPACE * columns.len() as f32
}
