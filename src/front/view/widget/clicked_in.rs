// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Field that tells the press of a mouse button inside it
//!
//! The press of a button anywhere in the window reaches the app as
//! [`Message::Clicked`], which leaves the field that the operator was typing
//! into.  A press inside that field leaves nothing, so the field tells the
//! app first, and the app lets the click pass.

#[cfg(test)]
mod tests;

use iced::{
    Element, Event,
    advanced::{Shell, layout::Layout},
    mouse,
};

use super::wrap::{Intercept, wrap};
use crate::front::{Message, Setting};

pub fn clicked_in<'a>(
    content: impl Into<Element<'a, Message>>,
    setting: Setting,
) -> Element<'a, Message> {
    wrap(content, ClickedIn(setting))
}

struct ClickedIn(Setting);

impl Intercept for ClickedIn {
    fn before(
        &self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)))
            && cursor.is_over(layout.bounds())
        {
            shell.publish(Message::ClickedIn(self.0));
        }
        true
    }
}
