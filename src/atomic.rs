// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writing a file so that a reader sees the old text or the new, never a
//! part of it

#[cfg(test)]
mod tests;

use std::{
    fs,
    io::{self, Write},
    iter,
    path::{Path, PathBuf},
};

/// Writes `text` to a file next to `file`, which then takes its place, so
/// that a failure halfway leaves the file as it was.  The file keeps its
/// permissions, and a link to it stays a link, since the text goes to the
/// file that the link names.  A new file gets the permissions of any file
/// that the program creates.  Waiting for the disk, as saving a show does,
/// makes the text outlast a power cut as well.
pub fn write(file: &Path, text: &str, wait_for_disk: bool) -> io::Result<()> {
    let file = target(file);
    let directory = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(directory)?;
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
    temporary.persist(file).map(drop).map_err(io::Error::from)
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
