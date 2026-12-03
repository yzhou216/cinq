// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Formatting of the file after it changes, as taplo formats TOML
//!
//! Formatting follows taplo's defaults, which even out spaces and blank
//! lines, line up trailing comments, and fold arrays to fit 80 columns, but
//! never reorders keys or the items of arrays and inline tables, and the
//! line endings stay as they were.  A file that is not TOML stays as it is.

#[cfg(test)]
mod tests;

use std::{fs, path::Path};

use taplo::{
    formatter::{self, Options},
    parser,
};
use toml::de::DeTable;

use crate::front::config::{Rewriter, write};

pub(super) fn reformat(rewriter: &Rewriter, file: &Path) {
    let _rewriting = rewriter.holding();
    if let Ok(text) = fs::read_to_string(file)
        && let Some(formatted) = formatted(&text)
        // Save that came in while formatting is newer than the text formatted
        && fs::read_to_string(file).is_ok_and(|now| now == text)
    {
        // File that cannot be written, as in a read-only Nix store, stays
        let _ = write(file, &formatted);
    }
}

fn formatted(text: &str) -> Option<String> {
    // Taplo recurses once for each level of nesting, so that a file of thousands
    // of brackets would overflow the stack of the thread that formats it and
    // abort the program, while the toml crate stops at a depth of its own
    DeTable::parse(text).ok()?;
    let parsed = parser::parse(text);
    let options = Options {
        reorder_keys: false,
        reorder_arrays: false,
        reorder_inline_tables: false,
        crlf: text.contains("\r\n"),
        ..Options::default()
    };
    parsed
        .errors
        .is_empty()
        .then(|| formatter::format_syntax(parsed.into_syntax(), options))
        .filter(|formatted| formatted != text)
}
