// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Files that hold shows and their unsaved changes: the kept file of each
//! show, and removing files

use std::{
    fs, io,
    path::{Component, Path, PathBuf, PrefixComponent},
};

use super::EXTENSION;

/// Returns the file in `unsaved_directory` that keeps the unsaved changes
/// of the show in `file`, or of a new show without one: by the path of the
/// show's file under `shows`, in which `..` takes away the directory before
/// it and a Windows drive or network share leads the path, or as
/// `untitled.cinq.toml` for a new show
pub(super) fn kept_file(unsaved_directory: &Path, file: Option<&Path>) -> PathBuf {
    match file {
        Some(file) => unsaved_directory.join("shows").join(file.components().fold(
            PathBuf::new(),
            |path, component| match component {
                Component::Prefix(prefix) => path.join(drive(prefix)),
                Component::Normal(name) => path.join(name),
                Component::ParentDir => path.parent().map_or_else(PathBuf::new, Path::to_owned),
                _ => path,
            },
        )),
        None => unsaved_directory.join(format!("untitled.{EXTENSION}")),
    }
}

/// Returns the name that a Windows drive, as `C:`, or a network share, as
/// `\\server\share`, takes at the start of a kept path: `C` or
/// `server\share`, so that the same path on two drives has two kept files.
/// The colon goes, since no file name may hold one, and so do the marks of
/// `\\?\` and `\\.\`, which only tell Windows how to read the path.
fn drive(prefix: PrefixComponent<'_>) -> String {
    prefix
        .as_os_str()
        .to_string_lossy()
        .trim_start_matches(['\\', '?', '.'])
        .replace(':', "")
}

pub(super) fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
