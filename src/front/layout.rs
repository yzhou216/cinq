// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Identities of widgets, the metrics of text, and where the rows of a list
//! lie, which the view lays out with and the update scrolls and focuses by,
//! so that neither depends on the other

mod ids;
mod tops;

use iced::{Font, Pixels, widget::text::LineHeight};

pub use tops::{Tops, rows_within};

pub use ids::{
    ADDRESS, BUTTON, CHECK, CUES, CURRENT_LIST, FILE, FORMS, HELP, INSPECTOR, NAME, OUTPUT_NAME,
    OUTPUTS, SEARCH, SELECTED, SENDS, SIDEBAR_SCROLL,
};

/// Monospace, so that columns of text line up
pub const FONT: Font = Font::MONOSPACE;

pub const TEXT_SIZE: Pixels = Pixels(16.0);

pub fn height_of(size: Pixels) -> f32 {
    f32::from(LineHeight::default().to_absolute(size))
}

pub fn line_height() -> f32 {
    height_of(TEXT_SIZE)
}

pub const SPACING: f32 = 10.0;
