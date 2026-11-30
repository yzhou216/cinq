// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, atomic::AtomicBool},
    time::{Duration, Instant},
};

use super::{stamped, unreadable};
use crate::back::Stamp;

#[test]
fn unreadable_file_is_told_without_its_error_number() {
    // EACCES on POSIX systems, ERROR_ACCESS_DENIED on Windows
    let denied = std::io::Error::from_raw_os_error(if cfg!(windows) { 5 } else { 13 });
    assert_eq!(unreadable(denied), "permission denied");
}

#[test]
fn stat_that_never_answers_gives_no_stamp_within_the_wait() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (_held, blocked) = std::sync::mpsc::channel::<()>();
    let started = Instant::now();
    let seen = stamped(
        &BUSY,
        PathBuf::from("gone"),
        Duration::from_millis(20),
        move |_| {
            // Waits until the test ends, as a stat on a dead mount does
            let _ = blocked.recv();
            None
        },
    );
    assert_eq!(seen, None);
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn many_files_on_a_hung_drive_wait_once_in_all() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (_held, blocked) = std::sync::mpsc::channel::<()>();
    let blocked = Arc::new(Mutex::new(blocked));
    let started = Instant::now();
    let wait = Duration::from_millis(200);
    let seen = (0..50)
        .map(|n| {
            let blocked = Arc::clone(&blocked);
            stamped(&BUSY, PathBuf::from(format!("gone{n}")), wait, move |_| {
                let _ = blocked.lock().map(|held| held.recv());
                None
            })
        })
        .collect::<Vec<_>>();
    assert!(seen.iter().all(Option::is_none));
    // One wait for the first file, none for the other forty-nine
    assert!(started.elapsed() < wait * 3);
}

#[test]
fn quick_stat_keeps_its_stamp() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("a.wav");
    std::fs::write(&path, b"x").expect("the file can be written");
    let stamp = Stamp::of(&path);
    assert!(stamp.is_some());
    assert_eq!(
        stamped(&BUSY, path, Duration::from_secs(5), Stamp::of),
        stamp
    );
}
