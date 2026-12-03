// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Columns of the table of outputs, and the text and width of each

use iced::{Fill, Length};
use strum::{IntoStaticStr, VariantArray};
use unicode_width::UnicodeWidthStr;

use super::{
    super::{char_width, columns_width, cue_table::RADIO, widest},
    device,
    fitting::{NAME_ROOM, SQUEEZED, Yield},
};
use crate::{
    back::{Fault, Output, one_line},
    front::{App, faults, format},
};

#[derive(Clone, Copy, PartialEq, VariantArray, IntoStaticStr)]
pub(super) enum Column {
    #[strum(serialize = "#")]
    Number,
    Name,
    Device,
    Channels,
    #[strum(serialize = "New cues")]
    NewCues,
    State,
}

impl Column {
    pub(super) fn text(self, app: &App, row: usize, output: &Output) -> String {
        match self {
            Column::Number => (row + 1).to_string(),
            Column::Name => one_line(&output.name),
            Column::Device => device(&output.device).to_owned(),
            Column::Channels => output.channels.to_string(),
            Column::NewCues => output.new_cues.map_or_else(
                || "off".to_owned(),
                |level| format!("{} dB", format::decibels(level)),
            ),
            Column::State => faults::fault(app, output.id).map_or_else(String::new, Fault::state),
        }
    }

    /// Returns the width of the widest text of the column, its title included
    pub(super) fn widest(self, app: &App) -> f32 {
        let texts = app
            .workspace
            .outputs()
            .iter()
            .enumerate()
            .map(|(row, output)| self.text(app, row, output));
        columns_width(widest(texts).max(<&str>::from(self).width()))
    }

    /// Returns the width of the column: Device takes what the others leave,
    /// which fit their widest text, so that the state of an output keeps to
    /// one line, and names wrap past [`NAME_ROOM`], unless `gone` has them
    /// give way to the device.
    pub(super) fn width(self, app: &App, gone: &[Yield]) -> Length {
        let widest = || self.widest(app);
        let squeezed = |gives: Yield, room: f32| {
            let room = if gone.contains(&gives) {
                SQUEEZED
            } else {
                room
            };
            Length::Fixed(widest().min(room * char_width()))
        };
        match self {
            Column::Device => Fill,
            Column::Name => squeezed(Yield::Name, NAME_ROOM),
            Column::Number => Length::Fixed(widest() + RADIO),
            Column::State => squeezed(Yield::State, f32::INFINITY),
            Column::Channels | Column::NewCues => Length::Fixed(widest()),
        }
    }
}
