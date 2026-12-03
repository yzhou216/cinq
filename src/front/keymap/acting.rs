// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The keys that act, which the help page, the box of next keys, and the
//! status bar name, so that none of them names a key that another action
//! holds, or that the place of the keyboard reads otherwise

use itertools::Itertools;

use super::{Action, Keymap, Press, shown, typing::Outcome};

/// How the keys that have the keyboard read a binding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// The cue list reads the keys of a sequence one after another
    Sequences,
    /// An open menu, a closed list, a checkbox, and a button read one press
    Presses,
    /// A text field reads one press and types every key that is a character,
    /// so that only a key that types nothing acts
    Typing,
}

impl Keymap {
    /// Returns the bindings of `action` that act, which leaves out those that
    /// an earlier action holds or whose sequence a shorter binding cuts
    /// short, as the configuration file reports them
    fn acting(&self, action: Action) -> impl Iterator<Item = &[Press]> {
        self.keys(action)
            .iter()
            .map(Vec::as_slice)
            .filter(move |keys| self.acts(action, keys))
    }

    fn acts(&self, action: Action, keys: &[Press]) -> bool {
        match keys {
            _ if action.acts_in_cue_list() => self.completes(keys) == Some(action),
            [press] => self.in_menu(*press) == Some(action),
            _ => false,
        }
    }

    /// Returns the action that typing `keys` one after another completes
    fn completes(&self, keys: &[Press]) -> Option<Action> {
        keys.iter()
            .fold(Outcome::default(), |outcome, &press| {
                self.parse(&outcome.pending, press)
            })
            .action
            .map(|(action, _)| action)
    }

    /// Returns whether `reading` reads `keys` as a binding
    fn read(keys: &[Press], reading: Reading) -> bool {
        match (reading, keys) {
            (Reading::Sequences, _) => true,
            (Reading::Presses, [_]) => true,
            (Reading::Typing, [press]) => !press.types_in_text(),
            _ => false,
        }
    }

    /// Writes the first key sequence bound to an action that acts, which
    /// stands for the rest where there is room for one
    pub fn key(&self, action: Action) -> Option<String> {
        self.acting(action).next().map(shown)
    }

    pub fn hint(&self, action: Action, label: &str) -> Option<String> {
        self.hint_in(action, label, Reading::Sequences)
    }

    /// Writes the hint of the first key of an action that acts and that
    /// `reading` reads
    pub fn hint_in(&self, action: Action, label: &str, reading: Reading) -> Option<String> {
        self.acting(action)
            .find(|keys| Self::read(keys, reading))
            .map(|keys| format!("{}: {label}", shown(keys)))
    }

    /// Writes the hint of the first binding of an action that acts and is one
    /// key press and no bare character, for the modes that read one press at
    /// a time and a bare character as a letter of their own, so that they
    /// never act on a chord or on a key like that
    pub fn hint_not_letter(&self, action: Action, label: &str) -> Option<String> {
        self.acting(action)
            .find(|keys| matches!(keys, [only] if only.letter().is_none()))
            .map(|keys| format!("{}: {label}", shown(keys)))
    }

    /// Writes every key of an action that acts, or `none`
    pub fn listed(&self, action: Action) -> String {
        match self.acting(action).map(shown).join(", ") {
            keys if keys.is_empty() => "none".to_owned(),
            keys => keys,
        }
    }

    /// Writes the keys that the file binds to an action, whether they act
    /// or not
    pub(in crate::front) fn bound_keys(&self, action: Action) -> Option<String> {
        Some(self.keys(action).iter().map(|keys| shown(keys)).join(", "))
            .filter(|keys| !keys.is_empty())
    }
}
