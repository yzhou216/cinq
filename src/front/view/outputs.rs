// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Outputs of the show, which the main window shows in place of a cue list
//! once the sidebar or the keys that step through the lists choose them
//!
//! Each row tells, in a few words, why an output cannot play where it
//! cannot: in yellow where cinq tries its device again by itself, and in red
//! where the output must change.  A click selects the output, which the
//! inspector then edits.

mod column;
mod fitting;
mod rows;
#[cfg(test)]
mod tests;

use iced::{Element, widget::responsive};

use super::cue_table::SCROLL_BAR;
use crate::{
    back::{Device, Output},
    front::{App, Message},
};
use column::Column;
use fitting::fitting;

/// Returns the texts of an output that a search matches, which are those of the
/// columns of the table apart from its number, which is no part of the output,
/// and its state, which changes with the device
pub(in crate::front) fn searchable(app: &App, output: &Output) -> Vec<String> {
    [
        Column::Name,
        Column::Device,
        Column::Channels,
        Column::NewCues,
    ]
    .map(|column| column.text(app, 0, output))
    .to_vec()
}

pub(super) fn view(app: &App) -> Element<'_, Message> {
    responsive(move |size| rows::list(app, size.width - SCROLL_BAR)).into()
}

pub(super) fn device(device: &Device) -> &str {
    match device {
        Device::Default => "Default device",
        Device::Named { id, name } if name.is_empty() => id,
        Device::Named { name, .. } => name,
    }
}
