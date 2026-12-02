// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Order of the writes of the audio device, which threads make

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

use super::keep_audio_device;
use crate::lock::lock;

/// Number of the latest choice that each file has taken
static KEPT: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());

/// Keeps the audio device as [`keep_audio_device`] does, unless `file` has
/// taken a later choice already, so that the latest choice wins whichever
/// thread reaches the file first.  The interface numbers the choices as it
/// makes them, in order, and the threads that write them have no order.
pub fn keep_latest_audio_device(
    file: &Path,
    device: Option<&str>,
    choice: u64,
) -> Result<(), String> {
    let mut kept = lock(&KEPT);
    if kept.get(file).is_some_and(|latest| *latest > choice) {
        return Ok(());
    }
    kept.insert(file.to_owned(), choice);
    keep_audio_device(file, device)
}
