// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! View functions, which keep iced's default look, apart from the
//! exceptions that [`theme`] lists, and only space the controls apart

mod cue_table;
mod devices;
mod help;
mod inspector;
pub(super) use cue_table::searchable as cue_texts;
mod next_keys;
mod outputs;
pub(super) use outputs::searchable as output_texts;
mod sidebar;
#[cfg(test)]
mod smoke;
pub(super) mod stage;
mod status_bar;
pub(super) mod theme;
mod toolbar;
mod transport;
mod widget;

use std::sync::LazyLock;

use iced::{
    Element, Size,
    advanced::text::{self as core_text, Paragraph as _},
    alignment,
    widget::{
        column, container, responsive, row, rule, stack,
        text::{LineHeight, Shaping, Wrapping},
    },
};
use itertools::Itertools;
use unicode_width::UnicodeWidthStr;

use super::{
    App, Message, faults, format,
    layout::{
        ADDRESS, BUTTON, CHECK, CUES, CURRENT_LIST, FILE, FONT, FORMS, HELP, INSPECTOR, NAME,
        OUTPUT_NAME, OUTPUTS, SEARCH, SELECTED, SENDS, SIDEBAR_SCROLL, SPACING, TEXT_SIZE,
        height_of, line_height,
    },
    texts::{LINE, no_match},
    warnings::warnings,
};
pub(super) use widget::hint;
use widget::{
    button, check, check_and_leave, clicked_in, dropdown, dropdown_width, hide, hinted, keep_keys,
    line_keys, marked_row, radio, reached,
};

const SIDEBAR: f32 = 560.0;

/// Layers that come and go lie over those that stay, since iced matches the
/// state of each widget to the widget in the same place, and leaves a missing
/// layer out of its stack.  That keeps the cue list scrolled and the fields
/// filled as the layers come and go.  The window beneath the help page is
/// hidden rather than left out, so that it comes back as it was, with the
/// keyboard focus where it was.
pub fn view(app: &App) -> Element<'_, Message> {
    let window = column![
        stack![
            responsive(move |window| page(app, window)),
            next_keys::view(app)
        ],
        rule::horizontal(1),
        status_bar::view(app),
    ];
    stack![
        widget::window(stack![
            hide(window, app.typing.help()),
            app.typing.help().then(|| help::view(app))
        ]),
        app.typing
            .hints()
            .map(|hints| hint::layer(hint::labels(hints)))
    ]
    .into()
}

/// Returns the page of a window of size `window`, from the transport at its
/// top to the inspector at its bottom
fn page(app: &App, window: Size) -> Element<'_, Message> {
    column![
        transport::view(app, window.width),
        rule::horizontal(1),
        toolbar::view(app, window.width),
        rule::horizontal(1),
        responsive(move |size| cues_and_sidebar(app, size)),
        rule::horizontal(1),
        inspector::view(app, window),
    ]
    .into()
}

/// Returns the cues, or the outputs, beside the sidebar, in a region of size
/// `size`
fn cues_and_sidebar(app: &App, size: Size) -> Element<'_, Message> {
    row![
        container(if app.navigation.outputs_shown() {
            outputs::view(app)
        } else {
            cue_table::view(app)
        })
        .clip(true),
        rule::vertical(1),
        sidebar::view(app, sidebar::width(size.width)),
    ]
    .into()
}

/// Returns the first result of `shown` that `fits` accepts as the items of
/// `yielding` give way in turn, the first to go first, or else the result
/// with all of them gone
fn giving_way<Y, T>(yielding: &[Y], shown: impl Fn(&[Y]) -> T, fits: impl Fn(&T) -> bool) -> T {
    (0..=yielding.len())
        .map(|gone| shown(&yielding[..gone]))
        .find_or_last(fits)
        .expect("there is always the way in which none give way")
}

type Paragraph = <iced::Renderer as core_text::Renderer>::Paragraph;

/// Returns the width of one column of the font, which is monospace, so
/// that a line of text is as wide as the columns that it takes, two for a
/// wide character.  It is measured once, as the font stays the same while
/// the program runs.
pub(super) fn char_width() -> f32 {
    static WIDTH: LazyLock<f32> = LazyLock::new(|| {
        Paragraph::with_text(core_text::Text {
            content: "0",
            bounds: Size::INFINITE,
            size: TEXT_SIZE,
            line_height: LineHeight::default(),
            font: FONT,
            align_x: core_text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Basic,
            wrapping: Wrapping::None,
        })
        .min_width()
    });
    *WIDTH
}

/// Returns the width of `columns` columns of the font
pub(super) fn columns_width(columns: usize) -> f32 {
    columns as f32 * char_width()
}

/// Returns the whole columns of the font that fit in `room` pixels, none for
/// a room of less than one or below zero
pub(super) fn columns_in(room: f32) -> usize {
    (room / char_width()).max(0.0) as usize
}

/// Returns the columns of the font that the widest of `texts` takes, two for
/// a wide character such as a Chinese one
fn widest<S: AsRef<str>>(texts: impl IntoIterator<Item = S>) -> usize {
    texts
        .into_iter()
        .map(|text| text.as_ref().width())
        .max()
        .unwrap_or(0)
}
