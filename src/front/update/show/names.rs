// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Names of show files, and the chooser that picks them

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

pub(super) const EXTENSION: &str = "cinq.toml";

pub(super) fn chooser(directory: Option<&Path>) -> rfd::AsyncFileDialog {
    let chooser = rfd::AsyncFileDialog::new().add_filter("Shows", &[EXTENSION]);
    match directory {
        Some(directory) => chooser.set_directory(directory),
        None => chooser,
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
pub(super) fn with_extension(file: &Path) -> PathBuf {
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
