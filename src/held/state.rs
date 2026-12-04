// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! State of held output, and the steps that change it under one lock

#[cfg(unix)]
use super::redirect::Redirect;
use super::{buffer::Buffer, writer::Writer};
use crate::lock::lock;
use std::{mem, sync::Mutex};

/// Whether standard error is held, and the redirect that holds it
///
/// A static for the same reason as [`WRITER`](super::WRITER): the descriptors that the
/// redirect moves belong to the process.
pub(super) static HELD: Mutex<Held> = Mutex::new(Held {
    holding: false,
    #[cfg(unix)]
    redirect: None,
});

/// Bytes that wait for the main screen, which the thread of the redirect
/// fills too and so cannot sit with the state of [`HELD`]
static BUFFER: Mutex<Buffer> = Mutex::new(Buffer::new());

#[derive(Default)]
pub(super) struct Held {
    pub(super) holding: bool,
    /// Descriptors that point at the buffer, or none where they could not be
    /// set up, which leaves standard error as it was, and a line to tell why
    /// would spoil the screen that the hold is there to keep
    #[cfg(unix)]
    pub(super) redirect: Option<Redirect>,
}

impl Held {
    pub(super) fn hold(self) -> Self {
        if self.holding {
            return self;
        }
        Self {
            holding: true,
            #[cfg(unix)]
            redirect: Redirect::start(retain).ok(),
        }
    }

    /// Returns the state once the main screen shows again, and the bytes
    /// that waited for it
    pub(super) fn released(self) -> (Self, Vec<u8>) {
        #[cfg(unix)]
        if let Some(redirect) = self.redirect {
            redirect.stop();
        }
        (Self::default(), mem::take(&mut *lock(&BUFFER)).written())
    }
}

/// Steps the state and queues what the step returns while the lock is held,
/// so that no line comes between a switch of screens and the hold or release
/// that goes with it
pub(super) fn apply(step: impl FnOnce(Held) -> (Held, Vec<u8>)) {
    apply_to(&HELD, super::writer(), step);
}

pub(super) fn apply_to(
    state: &Mutex<Held>,
    writer: Option<&Writer>,
    step: impl FnOnce(Held) -> (Held, Vec<u8>),
) {
    let mut held = lock(state);
    let (next, bytes) = step(mem::take(&mut *held));
    *held = next;
    if let Some(writer) = writer {
        writer.write(bytes);
    }
}

/// Returns the step that holds `bytes`, or writes them when output is not
/// held
pub(super) fn writing(bytes: &[u8]) -> impl FnOnce(Held) -> (Held, Vec<u8>) {
    move |held| {
        if held.holding {
            retain(bytes);
            (held, Vec::new())
        } else {
            (held, bytes.to_vec())
        }
    }
}

fn retain(bytes: &[u8]) {
    let mut buffer = lock(&BUFFER);
    *buffer = mem::take(&mut *buffer).pushed(bytes);
}
