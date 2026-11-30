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
    panic::{self, AssertUnwindSafe},
};

use crate::warn;

/// Returns what `work` returns, or the reason where it panics, which also
/// goes to standard error, once, as a warning that names `worker`
pub fn survived<T>(worker: &str, work: impl FnOnce() -> T) -> Result<T, String> {
    panic::catch_unwind(AssertUnwindSafe(work)).map_err(|payload| {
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
