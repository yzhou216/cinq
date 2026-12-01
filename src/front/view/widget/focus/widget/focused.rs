// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Focused widget with its fields and the constructors for each kind

use iced::{Element, advanced::layout::Layout};

use crate::front::{Message, keymap::Keymap, view};

/// Room that the label of a checkbox keeps after its last letter, within the
/// border
const ROOM: f32 = 4.0;

pub struct Focused<'a> {
    /// iced's widget, which draws this one
    pub(super) look: Element<'a, Message>,
    /// Message that Enter sends, which flips the box or presses the button,
    /// unless the widget cannot change
    pub(super) act: Option<Message>,
    /// Whether Enter gives the keyboard back to the cue list after it acts
    pub(super) leaves: bool,
    pub(super) keymap: &'a Keymap,
    /// Identity that the operations find the widget by
    pub(super) id: &'static str,
    /// Room that the widget keeps after its look, within the border
    pub(super) room: f32,
}

impl<'a> Focused<'a> {
    /// Returns a checkbox that Enter flips by sending `flip`, or that takes no
    /// keyboard without it
    pub fn check(
        look: Element<'a, Message>,
        flip: Option<Message>,
        leaves: bool,
        keymap: &'a Keymap,
    ) -> Self {
        Self {
            look,
            act: flip,
            leaves,
            keymap,
            id: view::CHECK,
            room: ROOM,
        }
    }

    /// Returns a button that Enter presses by sending `press`
    pub fn button(
        look: Element<'a, Message>,
        press: Message,
        leaves: bool,
        keymap: &'a Keymap,
    ) -> Self {
        Self {
            act: Some(press),
            id: view::BUTTON,
            room: 0.0,
            ..Self::check(look, None, leaves, keymap)
        }
    }

    /// Returns the layout of iced's widget, which lies in the room of this one
    pub(super) fn look(layout: Layout<'_>) -> Layout<'_> {
        layout
            .children()
            .next()
            .expect("the layout of a focused widget holds that of iced's")
    }
}
