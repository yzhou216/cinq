// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sizes and widths of the cue list and its tables

use iced::widget::Radio;

use crate::front::Message;

/// Width of the scroll bar, which the list leaves free at its right, so
/// that the bar covers no text and the rows keep the width of the header
/// with or without the bar
pub(in crate::front::view) const SCROLL_BAR: f32 = 10.0;

/// iced's own vertical padding of table cells
pub(in crate::front::view) const ROW_PADDING: f32 = 5.0;
/// iced's own horizontal padding of table cells, which both tables set,
/// since the widths of the columns count it
pub(super) const CELL_PADDING: f32 = 10.0;
/// Width of the line between columns, which both tables set as well
pub(super) const SEPARATOR: f32 = 1.0;
/// Thickness of the line between rows, which is iced's own
pub(super) const ROW_SEPARATOR: f32 = 1.0;

pub(in crate::front::view) const CELL_SPACE: f32 = 2.0 * CELL_PADDING + SEPARATOR;

pub(in crate::front::view) const RADIO: f32 =
    Radio::<Message>::DEFAULT_SIZE + Radio::<Message>::DEFAULT_SPACING;

// The widths below are in columns of the font

/// Fewest that the list keeps for a name before any column gives way
pub(super) const NAME_LEAST: usize = 16;

/// Most that a name is given first call on, so that a name of up to as many
/// reads on one line however wide the window, and a very long name does not
/// keep the Target column narrow in a wide window
pub(super) const NAME_MOST: usize = 48;

/// Most that the Target column takes while the room is short, past which a
/// long file name wraps
pub(super) const TARGET_MOST: usize = 48;

/// Most that the Target column grows to when a name has all that it needs
pub(super) const TARGET_GROWN: usize = 80;

/// Width that the Target column narrows to before any column gives way, enough
/// for a long path to wrap onto two lines, since a column that wraps onto more
/// makes every row taller than the name needs
pub(super) const TARGET_ROOM: usize = 36;

/// Shift of a name to the right for each group that holds its cue
pub(super) const INDENT: usize = 2;

/// Fewest that the State column holds, so that it keeps its width as cues run:
/// as many as `10:00.0 left`, the longest state of a cue whose sound is under
/// a hundred minutes.  It grows to the longest problem of a row, such as
/// `NO DESTINATION`.
pub(super) const STATE_ROOM: usize = 12;

/// Width of the State column while a cue plays on a failed output, as many
/// as `OUTPUT FAILED` takes, which no running cue changes, so that a short
/// list keeps room for the Then column
pub(super) const FAILED_ROOM: usize = 13;

/// Fewest that the State column keeps, as many as `DESTINATION`, the longest
/// word of its states, so that a narrow list never breaks a word of it
pub(super) const STATE_LEAST: usize = 11;

/// Fewest rows from which the list builds only those near the window, a
/// shorter one costing too little to build whole to be worth its limits.  The
/// threshold was chosen, not measured.
pub(super) const VIRTUAL_FROM: usize = 200;
