// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Files that hold shows and their unsaved changes: the kept file of each
//! show, and removing files

use std::{
    fs, io,
    path::{Component, Path, PathBuf, PrefixComponent},
};

use super::{EXTENSION, named};
use crate::{back::Workspace, front::files::read, warn};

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

/// Reads the kept file, or returns none when there is none.  A file that
/// cannot be read, or that does not read as a show whose cue files go from
/// `directory`, is set aside, since the next change kept would replace it
/// and with it the only copy of the changes that it holds, and the reason
/// says where it went.  A file that holds the show as the `saved` text of
/// its file does, which a crash after a save leaves, is removed and read as
/// none, since it would undo a later edit of the show file by another
/// program.  A file that differs in any way stays.
pub(super) fn read_kept(
    file: &Path,
    directory: &Path,
    saved: Option<&str>,
) -> Result<Option<String>, String> {
    let saved = saved.and_then(|text| Workspace::from_show(text, directory).ok());
    read(file)
        .and_then(|kept| {
            kept.map(|text| Workspace::from_show(&text, directory).map(|kept| (text, kept)))
                .transpose()
        })
        .map(|kept| {
            kept.and_then(|(text, kept)| {
                let same = saved
                    .is_some_and(|saved| saved.show(Some(directory)) == kept.show(Some(directory)));
                (!(same && discarded(file))).then_some(text)
            })
        })
        .map_err(|reason| told_set_aside(file, &reason))
}

/// Sets `file` aside and returns `reason` with where it went, or with why
/// it stays, with standard error told as well
fn told_set_aside(file: &Path, reason: &str) -> String {
    match set_aside(file) {
        Ok(aside) => {
            warn::once(&format!(
                "set aside {} as {}",
                file.display(),
                aside.display()
            ));
            format!("{reason}, set aside as {}", named(&aside))
        }
        Err(error) => {
            warn::once(&format!("cannot set aside {}: {error}", file.display()));
            format!("{reason}, and cannot set it aside: {}", warn::words(&error))
        }
    }
}

/// Removes `file` and returns whether it is gone, with standard error told
/// why not
fn discarded(file: &Path) -> bool {
    remove(file)
        .inspect_err(|error| warn::once(&format!("cannot remove {}: {error}", file.display())))
        .is_ok()
}

/// Renames `file` to its own name followed by `.unreadable`, or by
/// `.unreadable.2`, `.unreadable.3`, and so on while those names are taken,
/// so that no earlier file that was set aside is lost.  Returns the new path.
/// Nothing lists or deletes these files later.
fn set_aside(file: &Path) -> io::Result<PathBuf> {
    let aside = (1..1000)
        .map(|count| {
            let mut name = file.as_os_str().to_owned();
            name.push(".unreadable");
            if count > 1 {
                name.push(format!(".{count}"));
            }
            PathBuf::from(name)
        })
        .find(|aside| fs::symlink_metadata(aside).is_err())
        .ok_or_else(|| io::Error::other("too many files set aside"))?;
    fs::rename(file, &aside).map(|()| aside)
}

pub(super) fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
