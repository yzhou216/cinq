// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writing a file so that a reader sees the old text or the new, never a
//! part of it

#[cfg(test)]
mod tests;

use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    iter,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

/// Writes `text` to a file next to `file`, which then takes its place, so
/// that a failure halfway leaves the file as it was.  The file keeps its
/// permissions, and a link to it stays a link, since the text goes to the
/// file that the link names.  The directory of the file is created when it
/// is not there.  A new file gets the permissions of any file that the
/// program creates.  Waiting for the disk, as saving a show does, makes the
/// text outlast a power cut as well.
pub fn write(file: &Path, text: &str, wait_for_disk: bool) -> io::Result<()> {
    target(file).parent().map_or(Ok(()), fs::create_dir_all)?;
    let (temporary, file) = staged(file, text, wait_for_disk)?;
    temporary.persist(file).map(drop).map_err(io::Error::from)
}

/// Serial of the newest write that took the place of each file
static RENAMED: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());

/// Writes as `write` does for the save with `serial`, where a larger serial
/// is a newer save.  A write that is slow to reach the disk can be overtaken
/// by a newer one, and its rename must not follow the newer rename, which
/// would bring the older text back.  A write that finds a newer one in place
/// leaves its file alone and returns without an error, since the file
/// already holds newer text.  A directory that is gone is an error and stays
/// gone, since a show whose drive was taken out must not be written to the
/// disk of the system as saved.
pub fn write_ordered(file: &Path, text: &str, wait_for_disk: bool, serial: u64) -> io::Result<()> {
    write_ordered_after(file, text, wait_for_disk, serial, || ())
}

/// Calls `before_rename` once the text is ready, which lets a test hold a
/// write at the point where it can be overtaken
fn write_ordered_after(
    file: &Path,
    text: &str,
    wait_for_disk: bool,
    serial: u64,
    before_rename: impl FnOnce(),
) -> io::Result<()> {
    let (temporary, file) = staged(file, text, wait_for_disk)?;
    before_rename();
    // Renaming under the lock keeps an older rename from following a newer
    let mut renamed = RENAMED.lock().unwrap_or_else(PoisonError::into_inner);
    if renamed.get(&file).is_some_and(|&newer| newer > serial) {
        return temporary.close();
    }
    temporary.persist(&file).map_err(io::Error::from)?;
    renamed.insert(file, serial);
    Ok(())
}

/// Writes `text` to a new file next to the file that `file` names, and
/// returns it with the name of that file
fn staged(
    file: &Path,
    text: &str,
    wait_for_disk: bool,
) -> io::Result<(tempfile::NamedTempFile, PathBuf)> {
    let file = target(file);
    let directory = file.parent().unwrap_or(Path::new("."));
    let temporary = created_in(directory)?;
    if let Ok(metadata) = fs::metadata(&file) {
        temporary
            .as_file()
            .set_permissions(metadata.permissions())?;
    }
    temporary.as_file().write_all(text.as_bytes())?;
    if wait_for_disk {
        temporary.as_file().sync_all()?;
    }
    Ok((temporary, file))
}

/// Returns the file that `file` names through its links, as far as they go
/// even where the last names a file that is not there, so that saving
/// through a dangling link creates that file rather than replacing the link.
/// A chain of links stops at the forty that a system follows at most.
fn target(file: &Path) -> PathBuf {
    fs::canonicalize(file).unwrap_or_else(|_| {
        iter::successors(Some(file.to_owned()), |link| {
            let named = fs::read_link(link).ok()?;
            Some(link.parent().unwrap_or(Path::new(".")).join(named))
        })
        .take(40)
        .last()
        .unwrap_or_else(|| file.to_owned())
    })
}

/// Returns a new, empty file in `directory` that asks for the permissions
/// any created file asks for, so that the umask narrows them as it does for
/// every other file, where tempfile on its own makes the file private
#[cfg(unix)]
fn created_in(directory: &Path) -> io::Result<tempfile::NamedTempFile> {
    use std::os::unix::fs::PermissionsExt;
    tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o666))
        .tempfile_in(directory)
}

#[cfg(not(unix))]
fn created_in(directory: &Path) -> io::Result<tempfile::NamedTempFile> {
    tempfile::NamedTempFile::new_in(directory)
}
