// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drafts that wait for the thread of the keeper, the newest for each file

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use crate::back::Draft;

/// Newest draft that waits for each file
pub(super) type Waiting = Arc<Mutex<HashMap<PathBuf, Slot>>>;

/// Draft that waits to be written, with the count that its token carries and
/// the directory that the show of a file would hold it from, or none for a
/// show without a file, which keeps the relative paths of its draft
pub(super) struct Slot {
    pub(super) started: u64,
    pub(super) draft: Box<Draft>,
    pub(super) directory: Option<PathBuf>,
}

/// Locks `waiting` through a panic of the thread that held it, since the
/// map stays whole
pub(super) fn locked(waiting: &Waiting) -> std::sync::MutexGuard<'_, HashMap<PathBuf, Slot>> {
    waiting.lock().unwrap_or_else(PoisonError::into_inner)
}
