// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inspector of the selected cue on three tabs, with the light patch on a
//! fourth, or of the selected output, without tabs, while the outputs show

mod field;
mod forms;
mod header;
mod levels;
mod light;
mod locked;
mod output;
mod sends;
#[cfg(test)]
mod tests;
mod time_tab;

use iced::{
    Element, Size,
    widget::{column, container, row, rule, text},
};
use strum::VariantArray;

use super::{INSPECTOR, SPACING, columns_in, columns_width, cue_table::RADIO, keep_keys, radio};
use crate::front::{App, Message, Tab};
use field::Field;
use forms::forms;
use header::inspected;
use time_tab::{TIME, time};

/// Characters that the level field holds, as many as `-60.0` takes, with
/// one to spare
const LEVEL_ROOM: f32 = 6.0;

/// Least height of the inspector, which a window of 1280 by 960 pixels or
/// less keeps
const LEAST_HEIGHT: f32 = 240.0;

const BASICS: [&[Field]; 2] = [
    &[Field::Number, Field::Name, Field::Target, Field::Notes],
    &[
        Field::PreWait,
        Field::Duration,
        Field::PostWait,
        Field::Then,
    ],
];

/// Shares of the width that the two forms of the Basics tab take: the first
/// holds the name and the file, which are long, and the second numbers and a
/// drop-down list, which need less
const BASICS_SHARES: [u16; 2] = [3, 2];

/// Returns the height of the inspector in a window `window` high, which is
/// [`LEAST_HEIGHT`] or a quarter of the window, whichever is more, so that a
/// tall window shows more sends, instruments, and levels at once
fn height(window: f32) -> f32 {
    LEAST_HEIGHT.max(window / 4.0)
}

/// Returns the columns of text that fit in a line of the page beside the tabs,
/// in a window `width` wide
fn columns(width: f32) -> usize {
    let tabs = Tab::VARIANTS
        .iter()
        .map(|tab| tab.to_string().chars().count())
        .max()
        .unwrap_or_default();
    let page = width - 4.0 * SPACING - 1.0 - RADIO - columns_width(tabs);
    columns_in(page)
}

pub(super) fn view(app: &App, window: Size) -> Element<'_, Message> {
    keep_keys(
        container(
            row![
                tabs(app),
                rule::vertical(1),
                body(app, columns(window.width))
            ]
            .spacing(SPACING)
            .padding(SPACING)
            .height(height(window.height)),
        )
        .id(INSPECTOR),
        &app.config.keymap,
    )
}

/// Returns the radio buttons of the tabs under their title, which the
/// outputs leave out, since an output has one page
fn tabs(app: &App) -> Element<'_, Message> {
    column![text("Inspector")]
        .extend(
            Tab::VARIANTS
                .iter()
                .filter(|_| !app.navigation.outputs_shown())
                .map(|&tab| {
                    radio(
                        tab.to_string(),
                        tab,
                        Some(app.navigation.tab()),
                        Message::Tab,
                    )
                }),
        )
        .spacing(SPACING)
        .into()
}

/// Returns the page beside the tabs, in `columns` columns of text, which is
/// that of the selected output while the outputs show, and otherwise that of
/// the tab
fn body(app: &App, columns: usize) -> Element<'_, Message> {
    match (
        app.navigation.tab(),
        app.navigation
            .selected()
            .and_then(|id| app.workspace.cue(id)),
    ) {
        _ if app.navigation.outputs_shown() => output::view(app),
        (Tab::Patch, _) => light::patch(app),
        (Tab::Basics, Some(cue)) => inspected(
            app,
            cue,
            columns,
            &BASICS,
            forms(app, cue, BASICS, BASICS_SHARES, || None),
        ),
        (Tab::Time, Some(cue)) => inspected(
            app,
            cue,
            columns,
            if cue.kind.plays_file() { &TIME } else { &[] },
            time(app, cue),
        ),
        (Tab::Levels, Some(cue)) => inspected(app, cue, columns, &[], levels::view(app, cue)),
        (_, None) if app.current().cues.is_empty() => {
            text("This list has no cues to inspect").into()
        }
        (_, None) => text("Select a cue to inspect it").into(),
    }
}

fn lock(app: &App) -> &'static str {
    if app.editable() {
        ""
    } else {
        " (read-only in show mode)"
    }
}
