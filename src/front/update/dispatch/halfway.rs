// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a message does to what the operator left half done: the keys of a
//! command typed halfway, and the text typed into a field

use crate::front::{App, Message, Report};

/// Returns whether `message` reports something that happened without the
/// operator, which changes nothing that the operator was in the middle of,
/// and moves no keyboard but for a window taking it, which drops the keys
/// typed halfway
pub(in crate::front::update) fn passive(message: &Message) -> bool {
    match message {
        // Keys typed halfway went by the bindings before, so a new
        // configuration drops them, as an operator's message does
        Message::Report(Report::Reconfigured(_)) => false,
        Message::Report(_) | Message::ChooserClosed => true,
        _ => false,
    }
}

/// How a message treats the keys typed halfway and the text of a field
#[derive(Clone, Copy)]
pub(super) enum Halfway {
    /// Happened without the operator, or changes nothing, as a command for
    /// a cue number that no cue has: the text of a field stays unapplied
    Aside,
    /// A key, which goes on with the keys of a command typed halfway, and
    /// applies the text of a field first
    Key,
    /// Typing into a field, or a click in it as to mend a typo, a command
    /// from the network that moves neither the selection nor the keyboard,
    /// or a new configuration: the text stays, and applies once the
    /// operator leaves
    Within,
    /// Anything else, which drops the keys of a command and applies the
    /// text of a field before it acts
    Other,
}

impl Halfway {
    /// Returns whether the keys typed halfway may wait through the message,
    /// and the notices of a copy, a remark, and text not applied outlast it
    pub(super) fn typing(self) -> bool {
        matches!(self, Self::Aside | Self::Key)
    }

    /// Returns whether the text of a field applies before the message acts,
    /// so that GO fires a cue at the level typed and no key after a click
    /// opens a device
    pub(super) fn applies_text(self) -> bool {
        matches!(self, Self::Key | Self::Other)
    }
}

impl App {
    /// Returns how `message` treats what the operator left half done
    pub(super) fn halfway(&self, message: &Message) -> Halfway {
        // Click in the field being typed in, as to mend a typo, leaves nothing
        let inside = matches!(message, Message::Clicked | Message::Wheeled)
            && self.typing.pressed_in_typed();
        match message {
            // Keys typed halfway went by the bindings before, while the text
            // of a field is the operator's and waits for them to leave it
            Message::Report(Report::Reconfigured(_)) => Halfway::Within,
            _ if passive(message) || self.aimless(message) => Halfway::Aside,
            Message::Typed { .. } => Halfway::Key,
            Message::SettingTyped(..) | Message::ClickedIn(..) => Halfway::Within,
            Message::Remote(_, remote) if remote.leaves_field_alone() => Halfway::Within,
            _ if inside => Halfway::Within,
            _ => Halfway::Other,
        }
    }

    /// Returns whether `message` is a command that changes nothing, as one
    /// for a cue number that no cue has does, which interrupts nothing that
    /// the operator was doing, as a passive message does
    fn aimless(&self, message: &Message) -> bool {
        matches!(message, Message::Remote(_, remote) if self.ignored(remote).is_some())
    }
}
