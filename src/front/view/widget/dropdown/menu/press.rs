// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keys of the open menu: the reply of each moves or closes it

use iced::{advanced::Shell, keyboard::Key};

use super::{
    Choice, PAGE,
    keys::{Reply, reply},
};
use crate::front::{Message, keymap::Press, stepping::step};

impl Choice<'_> {
    pub(in super::super) fn press(
        &self,
        key: &Key,
        press: Option<Press>,
        repeat: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        let keymap = self.dropdown.keymap;
        let (motion, waiting) = press.map_or_else(Default::default, |press| {
            keymap.menu_motion(&self.shared.waiting.take(), press)
        });
        self.shared.waiting.set(waiting);
        let reply = match (reply(keymap, key, press), motion.and_then(Reply::moving)) {
            (Reply::Keep, Some(moved)) => moved,
            (reply, _) => reply,
        };
        // A held Enter that opened the menu must not pick on its repeats
        let reply = match reply {
            Reply::Pick if repeat => Reply::Keep,
            reply => reply,
        };
        match reply {
            Reply::Step(offset) => self.highlight(self.stepped(offset), shell),
            Reply::Page(sign) => self.highlight(self.stepped(sign * self.page()), shell),
            Reply::First => self.highlight((!self.dropdown.names.is_empty()).then_some(0), shell),
            Reply::Last => self.highlight(self.dropdown.names.len().checked_sub(1), shell),
            Reply::Pick => {
                self.shared.returning.set(true);
                self.pick(self.highlighted(), shell);
            }
            Reply::Close => self.close(shell),
            Reply::Dismiss => {
                self.shared.returning.set(true);
                self.close(shell);
                shell.capture_event();
            }
            Reply::Pass => {}
            Reply::Keep => shell.capture_event(),
        }
        shell.request_redraw();
    }

    fn stepped(&self, offset: isize) -> Option<usize> {
        step(self.highlighted(), offset, self.dropdown.names.len())
    }

    /// Returns how many options a key of a page moves the highlight by: those
    /// in view, or ten before the menu has been laid out
    fn page(&self) -> isize {
        isize::try_from(self.shared.fit.get())
            .ok()
            .filter(|&fit| fit > 0)
            .unwrap_or(PAGE)
    }

    /// Moves the highlight to `row`, which the menu scrolls into view, and
    /// keeps the key from acting on anything behind the menu
    fn highlight(&self, row: Option<usize>, shell: &mut Shell<'_, Message>) {
        self.shared.highlight.set(row);
        self.report(shell);
        self.shared.reveal.set(true);
        shell.capture_event();
    }
}
