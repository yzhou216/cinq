// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Names of show files, and the chooser that picks them

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

use super::{Chooser, Filter, Purpose};

pub(super) const EXTENSION: &str = "cinq.toml";

/// Returns the chooser of a show file for `purpose`, titled `title`, which
/// offers only shows and starts in `directory` where there is one
pub(super) fn chooser(title: &'static str, directory: Option<&Path>, purpose: Purpose) -> Chooser {
    Chooser {
        title,
        filters: vec![Filter {
            name: "Shows",
            endings: vec![EXTENSION.to_owned()],
        }],
        directory: directory.map(Path::to_owned),
        purpose,
    }
}

/// Returns the name of `file`, or the whole path where it has none, which
/// the sidebar shows rather than a path that it would cut short
pub(super) fn named(file: &Path) -> Cow<'_, str> {
    file.file_name()
        .map_or_else(|| file.to_string_lossy(), |name| name.to_string_lossy())
}

/// Returns `file` with the ending of a show in place of any `.toml` or
/// `.cinq.toml` that it has, so that a typed name saves the same file with
/// or without the ending.  The save panel of Darwin may add a `.toml` to the
/// ending that the operator typed, which this takes away.  A typed
/// `NAME.toml` therefore saves `NAME.cinq.toml`.
pub(in crate::front::update) fn with_extension(file: &Path) -> PathBuf {
    match file.file_name().and_then(|name| name.to_str()) {
        Some(name) => file.with_file_name(format!("{}.{EXTENSION}", without_ending(name))),
        None => file.with_added_extension(EXTENSION),
    }
}

/// Returns `name` without its `.toml` endings and the `.cinq` before them, or
/// `name` whole where that leaves nothing.  Other dotted names, such as
/// `storm.v2`, keep their dot.
fn without_ending(name: &str) -> &str {
    let untoml = name.trim_end_matches(".toml");
    let bare = if untoml.len() == name.len() {
        name
    } else {
        untoml.strip_suffix(".cinq").unwrap_or(untoml)
    };
    if bare.is_empty() { name } else { bare }
}
