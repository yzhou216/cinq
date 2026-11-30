// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Places that a click acts on, which hint mode labels and then acts on

use iced::Rectangle;

use super::Message;

/// What choosing a place by its label does
#[derive(Debug, Clone)]
pub enum Act {
    /// Sends the message that a click on the place sends
    Send(Message),
    /// Has the place take the keyboard, which only the widget can do
    Reach,
}

impl From<Message> for Act {
    fn from(message: Message) -> Self {
        Act::Send(message)
    }
}

/// Place that a click acts on, as the walk found it
#[derive(Debug, Clone)]
pub struct Site {
    /// Bounds in the window, which the label goes left of, at the same height
    pub shown: Rectangle,
    /// Bounds in the layout, as the widget has them, which find it again
    pub at: Rectangle,
    pub act: Act,
}
