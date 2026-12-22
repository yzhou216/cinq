// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Panics that a worker thread survives
//!
//! A thread that works through items from a channel dies with the first
//! item that panics, and the channel then fails every later send without a
//! word.  [`survived`] runs the work on one item, so that a panic costs that
//! item and not the thread, and says so on standard error.

#[cfg(test)]
mod tests;

use std::{
    any::Any,
    collections::BTreeSet,
    panic::{self, AssertUnwindSafe},
    sync::Mutex,
};

use crate::{lock::lock, warn};

/// Workers whose latest item panicked, which the sidebar tells of
///
/// A static, since a panic ends on a worker thread that has no way to the
/// interface of its own, and the sidebar asks for the set on each update.
static FAILED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Returns what `work` returns, or the reason where it panics, which also
/// goes to standard error, once, as a warning that names `worker`.  A panic
/// also marks `worker` in [`failed`] until it next finishes an item.
pub fn survived<T>(worker: &str, work: impl FnOnce() -> T) -> Result<T, String> {
    panic::catch_unwind(AssertUnwindSafe(work))
        .inspect(|_| {
            lock(&FAILED).remove(worker);
        })
        .map_err(|payload| {
            lock(&FAILED).insert(worker.to_owned());
            let reason = reason(payload.as_ref());
            warn::once(&format!(
                "{worker} panicked on one item and goes on: {reason}"
            ));
            reason
        })
}

/// Returns the message of a panic, which is a string unless the panic gave
/// something else
fn reason(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "no message".to_owned())
}

/// Returns the workers whose latest item panicked, in order of name
pub fn failed() -> Vec<String> {
    lock(&FAILED).iter().cloned().collect()
}
