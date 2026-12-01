// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading the keys typed so far: the operators, the motions, the pending
//! count, and what can follow

use super::{
    Action, Keymap, Press,
    counts::{counted, product, split_count},
};
use crate::front::keymap::{Binding, written};
use itertools::Itertools;

impl Keymap {
    /// Returns the actions that apply to the rows of a motion, each with
    /// the key that its doubled binding repeats, as `d` does for `d d`
    pub(super) fn operators(&self) -> impl Iterator<Item = (Action, Press)> + '_ {
        Action::OPERATORS.into_iter().flat_map(move |action| {
            self.keys(action)
                .iter()
                .filter_map(move |keys| match keys[..] {
                    [first, second] if first == second => Some((action, first)),
                    _ => None,
                })
        })
    }

    pub(super) fn motions(&self) -> impl Iterator<Item = Binding<'_>> + Clone {
        self.bound()
            .filter(|(action, _)| Action::MOTIONS.contains(action))
    }

    pub fn has_sequences(&self) -> bool {
        self.bound().any(|(_, keys)| keys.len() > 1)
    }

    /// Writes the keys that begin an operator, such as `d` for `d d`, once
    /// each, in the order of the actions
    pub fn operator_keys(&self) -> Vec<String> {
        self.operators()
            .map(|(_, key)| written(&[key]))
            .unique()
            .collect()
    }

    /// Returns the count that the `pending` keys hold for a motion, the
    /// counts before and after an operator multiplied as `Outcome::across`
    /// does, or nothing without a digit or an operator
    pub fn pending_count(&self, pending: &[Press]) -> Option<usize> {
        let (digits, typed) = split_count(pending);
        let after = typed
            .first()
            .filter(|&&first| self.operators().any(|(_, key)| key == first))
            .and_then(|_| counted(split_count(&typed[1..]).0));
        product(counted(digits), after)
    }

    /// Returns what can follow the keys typed so far, apart from the counts
    /// before them: the rest of each binding that they begin, with its
    /// action, in the order of the actions on the help page.  After an
    /// operator, it lists the motions as well, each with the operator that
    /// it completes.  A count alone waits for any command, so nothing in
    /// particular follows it.
    pub fn continuations<'a>(
        &'a self,
        pending: &'a [Press],
    ) -> impl Iterator<Item = (&'a [Press], Action, Option<Action>)> + 'a {
        let (_, typed) = split_count(pending);
        let operator = typed
            .first()
            .and_then(|&first| self.operators().find(|&(_, key)| key == first))
            .map(|(operator, _)| operator);
        let (_, motion) = split_count(typed.get(1..).unwrap_or_default());
        // Count after an operator is no part of the doubled binding
        let bare: Vec<Press> = match operator {
            Some(_) => typed.iter().take(1).chain(motion).copied().collect(),
            None => typed.to_vec(),
        };
        let plain: Vec<_> = self
            .typable()
            .filter(|_| !bare.is_empty())
            .filter_map(|(action, keys)| {
                keys.strip_prefix(&bare[..])
                    .filter(|rest| !rest.is_empty())
                    .map(|rest| (rest, action, None))
            })
            .collect();
        // Binding of the very keys wins over the operator, unless a count
        // after the operator comes between them
        let taken = |keys: &[Press]| {
            typed
                .get(1..)
                .is_some_and(|after| split_count(after).0.is_empty())
                && self.find(&[&typed[..1], keys].concat()).is_some()
        };
        let motions: Vec<_> = operator
            .into_iter()
            .flat_map(|operator| {
                let taken = &taken;
                self.motions()
                    .filter(move |&(_, keys)| !taken(keys))
                    .filter_map(move |(action, keys)| {
                        keys.strip_prefix(motion)
                            .filter(|rest| !rest.is_empty())
                            .map(|rest| (rest, action, Some(operator)))
                    })
            })
            .collect();
        plain.into_iter().chain(motions)
    }
}
