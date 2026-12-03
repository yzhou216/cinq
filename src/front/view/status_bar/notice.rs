// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the status bar tells before its keys, kept in the parts that it
//! shortens apart: the words, and the hints of the keys that answer them

use super::LINE;

#[derive(Clone, Debug)]
pub(super) struct Notice {
    pub(super) words: String,
    /// Hints of the keys that answer the words, in the order they show
    pub(super) keys: Vec<String>,
}

impl Notice {
    pub(super) fn new(words: impl Into<String>) -> Self {
        Self {
            words: words.into(),
            keys: Vec::new(),
        }
    }

    /// Returns the notice with `keys` after the hints that it has
    pub(super) fn answered(self, keys: impl IntoIterator<Item = String>) -> Self {
        Self {
            keys: self.keys.into_iter().chain(keys).collect(),
            ..self
        }
    }

    /// Returns the notice that the text `stored` holds, which the app keeps
    /// in one piece with the hint of the key that answers it after [`LINE`]
    pub(super) fn stored(stored: &str) -> Self {
        let mut parts = stored.split(LINE).map(str::to_owned);
        Self {
            words: parts.next().unwrap_or_default(),
            keys: parts.collect(),
        }
    }

    /// Returns the hints of the keys, each set off by [`LINE`] from what
    /// comes before
    pub(super) fn keys_after(&self) -> String {
        self.keys.iter().map(|key| format!("{LINE}{key}")).collect()
    }

    /// Returns the words followed by the hints, as the bar shows them
    pub(super) fn joined(&self) -> String {
        format!("{}{}", self.words, self.keys_after())
    }
}
