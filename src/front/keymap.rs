// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Key bindings, which turn key presses into the messages that buttons send

mod action;
mod clashes;
#[cfg(test)]
mod desk;
mod press;
#[cfg(test)]
mod tests;
mod typing;
pub(super) mod vi;

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
};

use itertools::Itertools;
use strum::VariantArray;

pub use action::{Action, Rows};
#[cfg(test)]
pub(super) use desk::{declared, desk};
#[cfg(test)]
pub use press::sequence;
pub use press::{KeyPress, Press, shown, written};

#[derive(Debug, Clone)]
pub struct Keymap {
    name: String,
    /// Shared, so that cloning a keymap copies no bindings
    bindings: Arc<HashMap<Action, Vec<Vec<Press>>>>,
}

/// Vi keymap, parsed once, since a default is built whenever the state of
/// the interface is taken out of its place for an update
static VI: LazyLock<Keymap> = LazyLock::new(|| {
    let bindings = Action::VARIANTS.iter().map(|&action| {
        let keys = vi::keys(action).iter();
        (action, keys.filter_map(|keys| binding(keys).ok()).collect())
    });
    Keymap {
        name: vi::NAME.to_owned(),
        bindings: Arc::new(bindings.collect()),
    }
});

impl Default for Keymap {
    fn default() -> Self {
        VI.clone()
    }
}

impl Keymap {
    pub(super) fn empty(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            bindings: Arc::default(),
        }
    }

    pub(super) fn named(self, name: &str) -> Self {
        Self {
            name: name.to_owned(),
            ..self
        }
    }

    pub(super) fn with(self, action: Action, keys: Vec<Vec<Press>>) -> Self {
        // Pair chained last wins over the keys that the action had
        let bindings = Arc::unwrap_or_clone(self.bindings)
            .into_iter()
            .chain([(action, keys)])
            .collect();
        Self {
            bindings: Arc::new(bindings),
            ..self
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    fn keys(&self, action: Action) -> &[Vec<Press>] {
        self.bindings.get(&action).map_or(&[], Vec::as_slice)
    }

    /// Writes the first key sequence bound to an action, which stands for
    /// the rest where there is room for one
    pub fn key(&self, action: Action) -> Option<String> {
        self.keys(action).first().map(|keys| shown(keys))
    }

    pub fn hint(&self, action: Action, label: &str) -> Option<String> {
        self.key(action).map(|keys| format!("{keys}: {label}"))
    }

    /// Writes the hint of the first binding of an action that is one key
    /// press and no bare character, for the modes that read one press at a
    /// time and a bare character as a letter of their own, so that they
    /// never act on a chord or on a key like that
    pub fn hint_not_letter(&self, action: Action, label: &str) -> Option<String> {
        self.keys(action)
            .iter()
            .find(|keys| matches!(keys.as_slice(), [only] if only.letter().is_none()))
            .map(|keys| format!("{}: {label}", shown(keys)))
    }

    pub fn listed(&self, action: Action) -> String {
        match self.keys(action) {
            [] => "none".to_owned(),
            keys => keys.iter().map(|keys| shown(keys)).join(", "),
        }
    }

    /// Returns the bindings that a key typed in the cue list reads, which
    /// leaves out those of an open menu
    fn typable(&self) -> impl Iterator<Item = Binding<'_>> + Clone {
        self.bound().filter(|(action, _)| action.acts_in_cue_list())
    }

    fn bound(&self) -> impl Iterator<Item = Binding<'_>> + Clone {
        Action::VARIANTS.iter().flat_map(move |&action| {
            self.keys(action)
                .iter()
                .map(move |keys| (action, keys.as_slice()))
        })
    }
}

type Binding<'a> = (Action, &'a [Press]);

/// A binding cannot start with a digit, since digits typed first count the
/// command.
pub(super) fn binding(text: &str) -> Result<Vec<Press>, String> {
    let keys = press::sequence(text)?;
    match keys.first() {
        None => Err("a binding needs at least one key".to_owned()),
        Some(key) if key.digit().is_some() => {
            Err(format!("`{text}` starts with a digit, which counts"))
        }
        Some(_) => Ok(keys),
    }
}
