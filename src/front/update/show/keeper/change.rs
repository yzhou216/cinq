// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Jobs that the keeper sends to its thread, and the changes to the kept
//! files that they make

use std::path::{Path, PathBuf};

use super::drafts::{Slot, Waiting, locked};
use crate::{
    atomic::{Durability::Cached, write},
    front::update::show::{file::remove, named},
    survive::{self, Worker},
};

pub(super) type Then = Box<dyn FnOnce() + Send>;

pub(super) enum Job {
    Change(Change),
    /// Runs once every change sent before it is made
    After(Then),
}

pub(super) enum Change {
    /// Writes out the draft that waits for the file, if it is still the one
    /// that the count names, since a removal between drops the draft
    Write(PathBuf, u64),
    Remove(PathBuf),
}

impl Change {
    pub(super) fn file(&self) -> &Path {
        match self {
            Change::Write(file, ..) | Change::Remove(file) => file,
        }
    }

    /// A failure names the show by its kept file, which goes by the name of
    /// the show's file.  A write does not wait for the disk, since a kept
    /// file only has to outlast a crash of the program.  A panic fails the
    /// change like an error, since the thread must go on to the next.
    pub(super) fn made(&self, waiting: &Waiting) -> Result<(), String> {
        survive::survived(Worker::UnsavedChanges, || match self {
            Change::Write(file, started) => {
                let slot = {
                    let mut waiting = locked(waiting);
                    (waiting.get(file).map(|slot| slot.started) == Some(*started))
                        .then(|| waiting.remove(file))
                        .flatten()
                };
                slot.map_or(
                    Ok(()),
                    |Slot {
                         draft, directory, ..
                     }| {
                        write(file, &draft.kept(directory.as_deref()), Cached)
                            .map_err(|error| error.to_string())
                    },
                )
            }
            Change::Remove(file) => remove(file).map_err(|error| error.to_string()),
        })
        .unwrap_or_else(|reason| Err(format!("internal error: {reason}")))
        .map_err(|error| {
            let name = named(self.file());
            format!("Cannot keep the unsaved changes to {name}: {error}")
        })
    }
}
