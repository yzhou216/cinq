// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Styles of buttons, fields, and text that the theme does not give

use iced::{
    Border, Color,
    theme::Theme,
    widget::{
        button::{Status, Style},
        text, text_input,
    },
};

use super::palette::{
    BG_ACTIVE, BG_DIM, BG_GREEN_INTENSE, BG_HOVER, BG_RED_INTENSE, FG_DIM, FG_MAIN, RED, RED_COOLER,
};

pub(in crate::front::view) fn button(theme: &Theme, status: Status) -> Style {
    painted(theme, status, BG_ACTIVE)
}

pub(in crate::front::view) fn go(theme: &Theme, status: Status) -> Style {
    painted(theme, status, BG_GREEN_INTENSE)
}

/// GO in the style of a disabled button, whatever it is doing, for while it
/// would fire nothing, so that its green never reads as ready
pub(in crate::front::view) fn go_without_cues(theme: &Theme, _: Status) -> Style {
    painted(theme, Status::Disabled, BG_GREEN_INTENSE)
}

pub(in crate::front::view) fn panic(theme: &Theme, status: Status) -> Style {
    painted(theme, status, BG_RED_INTENSE)
}

/// Thickness of the border of a field or a list that has the keyboard, twice
/// that of one at rest, so that a change of 2.7 to 1 in its color is not the
/// only sign of where the keyboard is
pub(in crate::front::view) const FOCUS_WIDTH: f32 = 2.0;

pub(in crate::front::view) fn field(
    valid: bool,
) -> fn(&Theme, text_input::Status) -> text_input::Style {
    if valid { focusable } else { invalid }
}

/// Returns `border` as it draws for a field in `status`, thicker while the
/// field has the keyboard
pub(in crate::front::view) fn focused(border: Border, status: text_input::Status) -> Border {
    match status {
        text_input::Status::Focused { .. } => border.width(FOCUS_WIDTH),
        _ => border,
    }
}

fn focusable(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let style = text_input::default(theme, status);
    text_input::Style {
        border: focused(style.border, status),
        ..style
    }
}

/// Draws a field with no border, so that the search line fits in the single
/// line of the status bar, as Vim's command line does
pub(in crate::front::view) fn line(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let style = text_input::default(theme, status);
    text_input::Style {
        border: style.border.width(0.0),
        background: Color::TRANSPARENT.into(),
        ..style
    }
}

/// Draws the border in red, so that a mistake shows as it is typed, and
/// thicker while the field has the keyboard
fn invalid(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let style = text_input::default(theme, status);
    text_input::Style {
        border: focused(style.border.color(RED), status),
        ..style
    }
}

/// Returns the style of text in the color of what failed, which is red on the
/// black of the window and a lighter red on a row that is selected, where the
/// red of the window has a contrast of 3.9 to 1, below the 4.5 to 1 that text
/// needs
pub(in crate::front::view) fn danger(selected: bool) -> fn(&Theme) -> text::Style {
    if selected {
        |_| text::Style {
            color: Some(RED_COOLER),
        }
    } else {
        text::danger
    }
}

fn painted(theme: &Theme, status: Status, background: Color) -> Style {
    let (background, text) = match status {
        Status::Active | Status::Pressed => (background, FG_MAIN),
        Status::Hovered => (BG_HOVER, FG_MAIN),
        Status::Disabled => (BG_DIM, FG_DIM),
    };
    Style {
        background: Some(background.into()),
        text_color: text,
        ..iced::widget::button::primary(theme, Status::Active)
    }
}
