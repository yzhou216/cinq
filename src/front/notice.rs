// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the status bar tells before its keys, kept in the parts that it
//! shortens apart: the words, with the cue that they name set off from the
//! words before it, and the hints of the keys that answer them

use std::fmt;

use super::texts::LINE;
use crate::back::one_line;

/// Words of a notice.  A notice that names a cue keeps the words before the
/// cue apart from the cue and what follows it, so that the status bar can
/// give up the first and keep the second without reading either.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// Words up to the cue that they name, or all of them where they name none
    lead: String,
    /// The cue that they name and what follows it, as ` cue 6.5 into a group`
    named: Option<String>,
}

impl Words {
    /// Returns the words `text`, which name no cue
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            lead: text.into(),
            named: None,
        }
    }

    /// Returns the words `lead` followed by the cue numbered `number`
    pub fn naming(lead: impl Into<String>, number: &str) -> Self {
        Self {
            lead: lead.into(),
            named: Some(format!(" cue {number}")),
        }
    }

    /// Returns the words with `rest` at their end, after the cue where they
    /// name one
    pub fn then(self, rest: impl AsRef<str>) -> Self {
        match self.named {
            Some(named) => Self {
                named: Some(format!("{named}{}", rest.as_ref())),
                ..self
            },
            None => Self {
                lead: format!("{}{}", self.lead, rest.as_ref()),
                ..self
            },
        }
    }

    /// Returns the words with `lead` in place of the words before the cue,
    /// which it takes as they are
    pub fn map_lead(self, lead: impl FnOnce(&str) -> String) -> Self {
        Self {
            lead: lead(&self.lead),
            ..self
        }
    }

    /// Returns the words before the cue that they name, or all of them
    pub fn lead(&self) -> &str {
        &self.lead
    }

    /// Returns the cue that the words name and what follows it, if they name
    /// one
    pub fn named(&self) -> Option<&str> {
        self.named.as_deref()
    }
}

impl fmt::Display for Words {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}{}",
            self.lead,
            self.named().unwrap_or_default()
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub words: Words,
    /// Hints of the keys that answer the words, in the order they show
    pub keys: Vec<String>,
}

impl Notice {
    pub fn new(words: Words) -> Self {
        Self {
            words,
            keys: Vec::new(),
        }
    }

    /// Returns the notice of the words `text`, which name no cue
    pub fn plain(text: impl Into<String>) -> Self {
        Self::new(Words::plain(text))
    }

    /// Returns the notice of `text` on one line, since the name of a file in
    /// it can hold a line break
    pub fn on_one_line(text: &str) -> Self {
        Self::plain(one_line(text))
    }

    /// Returns the notice with `keys` after the hints that it has
    pub fn answered(self, keys: impl IntoIterator<Item = String>) -> Self {
        Self {
            keys: self.keys.into_iter().chain(keys).collect(),
            ..self
        }
    }

    /// Returns the hints of the keys, each set off by [`LINE`] from what
    /// comes before
    pub fn keys_after(&self) -> String {
        self.keys.iter().map(|key| format!("{LINE}{key}")).collect()
    }

    /// Returns the words followed by the hints, as the bar shows them
    pub fn joined(&self) -> String {
        format!("{}{}", self.words, self.keys_after())
    }
}
