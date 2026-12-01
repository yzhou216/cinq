// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Named colors of modus-vivendi, the roles that they take, and the theme

use iced::{
    Color, color,
    theme::{
        Palette, Theme,
        palette::{Background, Danger, Extended, Pair, Primary, Secondary, Success, Warning},
    },
};

pub(super) const BG_MAIN: Color = color!(0x000000);
pub(super) const BG_DIM: Color = color!(0x1e1e1e);
pub(super) const BG_INACTIVE: Color = color!(0x303030);
pub(super) const BG_ACTIVE: Color = color!(0x535353);
pub(super) const BORDER: Color = color!(0x646464);
pub(super) const BORDER_MODE_LINE_ACTIVE: Color = color!(0x959595);
pub(super) const FG_DIM: Color = color!(0x989898);
pub(super) const FG_MAIN: Color = color!(0xffffff);
pub(super) const BG_HOVER: Color = color!(0x45605e);
pub(super) const BG_HL_LINE: Color = color!(0x2f3849);
pub(super) const BG_COMPLETION: Color = color!(0x2f447f);
pub(super) const BLUE: Color = color!(0x2fafff);
/// Color of the keys that a waiting key sequence offers, since it reads at 7:1
/// on the dim background, which blue does not
pub(in crate::front::view) const BLUE_COOLER: Color = color!(0x00bcff);
pub(super) const BLUE_WARMER: Color = color!(0x79a8ff);
pub(super) const GREEN: Color = color!(0x44bc44);
pub(super) const YELLOW_WARMER: Color = color!(0xfec43f);
pub(super) const RED: Color = color!(0xff5f59);
pub(super) const RED_COOLER: Color = color!(0xff7f9f);
pub(super) const BG_GREEN_SUBTLE: Color = color!(0x00422a);
pub(super) const BG_GREEN_INTENSE: Color = color!(0x2f822f);
pub(super) const BG_YELLOW_SUBTLE: Color = color!(0x4a4000);
pub(super) const BG_YELLOW_INTENSE: Color = color!(0x7a6100);
pub(super) const BG_RED_SUBTLE: Color = color!(0x620f2a);
pub(super) const BG_RED_INTENSE: Color = color!(0x9d1f1f);

/// Color of links, which modus-vivendi gives to `fg-link`
pub(in crate::front::view) const LINK: Color = BLUE_WARMER;

/// Background of the selected row of a table, which modus-vivendi gives to
/// `bg-hl-line`, the line of the cursor, and on which every color of text
/// stays legible
pub(in crate::front::view) const SELECTION: Color = BG_HL_LINE;

/// Background of the label that hint mode draws over a place that a click
/// acts on, which modus-vivendi gives to `bg-completion`.  The white of
/// [`HINT_TEXT`] reads on it at 9.3:1.
pub(in crate::front::view) const HINT_BACKGROUND: Color = BG_COMPLETION;

pub(in crate::front::view) const HINT_TEXT: Color = FG_MAIN;

/// Colors of the roles of iced's palette, which spans of rich text take as
/// they are
pub(in crate::front::view) const PALETTE: Palette = Palette {
    background: BG_MAIN,
    text: FG_MAIN,
    primary: BLUE,
    success: GREEN,
    warning: YELLOW_WARMER,
    danger: RED,
};

pub fn modus_vivendi() -> Theme {
    Theme::custom_with_fn("Modus Vivendi", PALETTE, |_| extended())
}

/// Assigns colors to the roles of iced's widget styles.  Drop-down lists,
/// read-only fields, menus, and scroll rails sit on the dim background,
/// while borders, rules, and the empty part of bars and sliders use the
/// border gray.  Blue marks what is filled, chosen, or focused.
/// Placeholders and disabled values take the dim foreground from the
/// secondary color.
fn extended() -> Extended {
    let pair = |color, text| Pair { color, text };
    Extended {
        background: Background {
            base: pair(BG_MAIN, FG_MAIN),
            weakest: pair(BG_DIM, FG_MAIN),
            weaker: pair(BG_DIM, FG_MAIN),
            weak: pair(BG_DIM, FG_MAIN),
            neutral: pair(BG_INACTIVE, FG_MAIN),
            strong: pair(BORDER, FG_MAIN),
            stronger: pair(BORDER_MODE_LINE_ACTIVE, BG_MAIN),
            strongest: pair(FG_DIM, BG_MAIN),
        },
        primary: Primary {
            weak: pair(BG_COMPLETION, FG_MAIN),
            base: pair(BLUE, BG_MAIN),
            strong: pair(BLUE_COOLER, BG_MAIN),
        },
        secondary: Secondary {
            weak: pair(FG_DIM, BG_MAIN),
            base: pair(FG_DIM, BG_MAIN),
            strong: pair(FG_DIM, BG_MAIN),
        },
        success: Success {
            weak: pair(BG_GREEN_SUBTLE, FG_MAIN),
            base: pair(BG_GREEN_INTENSE, FG_MAIN),
            strong: pair(BG_GREEN_INTENSE, FG_MAIN),
        },
        warning: Warning {
            weak: pair(BG_YELLOW_SUBTLE, FG_MAIN),
            base: pair(BG_YELLOW_INTENSE, FG_MAIN),
            strong: pair(BG_YELLOW_INTENSE, FG_MAIN),
        },
        danger: Danger {
            weak: pair(BG_RED_SUBTLE, FG_MAIN),
            base: pair(BG_RED_INTENSE, FG_MAIN),
            strong: pair(BG_RED_INTENSE, FG_MAIN),
        },
        is_dark: true,
    }
}
