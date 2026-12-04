// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::thread;

use super::RATE;
use crate::back::audio::sound::mixer::Mixer;

#[test]
fn lost_stream_tells_its_error_although_a_thread_panicked_holding_the_lock() {
    let (mixer, _mix) = Mixer::bench(2, 2, RATE, 16);
    let error = mixer.tells.error.clone();
    // Panic of the thread that holds the lock, which poisons it
    let _ = thread::spawn(move || {
        let _held = error.lock();
        panic!("a thread dies holding the error of a stream");
    })
    .join();
    mixer.lose("the device went away");
    assert_eq!(mixer.failure().as_deref(), Some("the device went away"));
}
