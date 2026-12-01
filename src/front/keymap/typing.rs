// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading keys typed in a row, which wait until they complete a command

mod alone;
mod counts;
mod pending;

use super::{Action, Keymap, Press};
use counts::{counted, product, saturated, split_count};

/// What a key press amounts to, after the keys typed before it
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub pending: Vec<Press>,
    /// Action that the keys complete, with the count typed before them.  An
    /// operator that completes with a motion is the action, with the count
    /// typed before it.
    pub action: Option<(Action, Option<usize>)>,
    /// Motion that completes the operator in `action`, with the count typed
    /// before it
    pub motion: Option<(Action, Option<usize>)>,
}

impl Outcome {
    fn of(action: Action, count: Option<usize>) -> Self {
        Self {
            action: Some((action, count)),
            ..Self::default()
        }
    }

    fn waiting(pending: &[Press]) -> Self {
        Self {
            pending: pending.to_vec(),
            ..Self::default()
        }
    }

    /// Returns the operator, the motion, and the product of the two counts,
    /// as Vim multiplies them, when the keys complete an operator with a
    /// motion
    pub fn across(&self) -> Option<(Action, Action, Option<usize>)> {
        let ((operator, first), (motion, second)) = self.action.zip(self.motion)?;
        Some((operator, motion, product(first, second)))
    }
}

impl Keymap {
    /// Keys that complete or continue no command are dropped, with the keys
    /// typed so far, as Vim beeps and drops them, so that a key mistyped
    /// halfway through a command, such as the `x` of `d x`, never starts a
    /// command of its own.  The keys of GO and Panic act at once all the
    /// same.
    pub fn parse(&self, pending: &[Press], press: Press) -> Outcome {
        if let Some((action, _)) = self.at_once_bound(press) {
            return Outcome::of(action, None);
        }
        // Zero is a motion in Vim, so that it never starts a count
        if pending.is_empty() && press.digit() == Some(0) {
            return Outcome::default();
        }
        if press.digit().is_some() && saturated(pending) {
            return Outcome::waiting(pending);
        }
        let keys = [pending, &[press]].concat();
        let (digits, command) = split_count(&keys);
        let count = counted(digits);
        match self.find(command) {
            Some(action) => Outcome::of(action, count),
            None if self.typable().any(|(_, bound)| bound.starts_with(command)) => {
                Outcome::waiting(&keys)
            }
            None => self.operated(&keys, count, command).unwrap_or_default(),
        }
    }

    /// Reads `command` as an operator, then a second count, then a motion,
    /// or returns nothing when it is not one.  The second count and the
    /// motion may still be missing, which keeps the keys waiting.
    fn operated(&self, keys: &[Press], count: Option<usize>, command: &[Press]) -> Option<Outcome> {
        let (operator, key) = self
            .operators()
            .find(|&(_, key)| command.first() == Some(&key))?;
        let (digits, motion) = split_count(&command[1..]);
        // Zero that would start the second count is a motion in Vim, which
        // no binding here is, so that it drops the operator like any other
        if digits.first().and_then(|key| key.digit()) == Some(0) {
            return None;
        }
        let waiting = Outcome::waiting(keys);
        let motions = || {
            self.motions()
                .filter(|(_, bound)| bound.starts_with(motion))
        };
        match motion {
            [] => Some(waiting),
            // Doubled key stands for the rows counted, as in `d 3 d`
            [doubled] if *doubled == key => {
                Some(Outcome::of(operator, product(count, counted(digits))))
            }
            _ => match motions().find(|(_, bound)| *bound == motion) {
                Some((motion, _)) => Some(Outcome {
                    motion: Some((motion, counted(digits))),
                    ..Outcome::of(operator, count)
                }),
                None => motions().next().map(|_| waiting),
            },
        }
    }

    fn find(&self, keys: &[Press]) -> Option<Action> {
        self.typable()
            .find_map(|(action, bound)| (bound == keys).then_some(action))
    }
}
