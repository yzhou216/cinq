// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

use super::{
    super::{restored_on_panic, screen::written},
    broken,
};
use crate::front::config::Config;

/// Returns the problems of `shown` that a panic of the thread named `thread`
/// takes back, or none when it takes nothing, after waiting `patience` at
/// most for the lock
fn taken_within(
    thread: Option<&str>,
    shown: &Mutex<Option<Config>>,
    patience: Duration,
) -> Option<Config> {
    let mut taken = None;
    restored_on_panic(thread, shown, patience, |shown| taken = shown.take());
    taken
}

/// Returns what [`taken_within`] does with a patience that no test reaches
fn taken_on_panic(thread: Option<&str>, shown: &Mutex<Option<Config>>) -> Option<Config> {
    taken_within(thread, shown, Duration::from_secs(10))
}

#[test]
fn panic_of_the_main_thread_switches_back_from_the_problems_screen() {
    let shown = Mutex::new(Some(broken()));
    let taken = taken_on_panic(Some("main"), &shown).expect("the problems are taken");
    assert_eq!(written(&taken), written(&broken()));
    assert!(shown.lock().expect("the lock is free").is_none());
}

#[test]
fn panic_of_another_thread_leaves_the_problems_screen_alone() {
    let shown = Mutex::new(Some(broken()));
    assert!(taken_on_panic(Some("decoder"), &shown).is_none());
    assert!(taken_on_panic(None, &shown).is_none());
    assert!(shown.lock().expect("the lock is free").is_some());
}

#[test]
fn panic_after_a_poisoned_lock_still_switches_back() {
    let shown = Arc::new(Mutex::new(Some(broken())));
    let poisoner = Arc::clone(&shown);
    let _ = thread::spawn(move || {
        let _held = poisoner.lock().expect("the lock is free");
        panic!("poisons the lock");
    })
    .join();
    assert!(shown.is_poisoned());
    assert!(taken_on_panic(Some("main"), &shown).is_some());
}

#[test]
fn panic_while_the_lock_stays_held_gives_up_after_the_patience() {
    let shown = Mutex::new(Some(broken()));
    let _held = shown.lock().expect("the lock is free");
    let patience = Duration::from_millis(50);
    let started = Instant::now();
    assert!(taken_within(Some("main"), &shown, patience).is_none());
    assert!(started.elapsed() >= patience);
}

#[test]
fn panic_while_the_problems_screen_draws_switches_back_once_it_lets_go() {
    let shown = Arc::new(Mutex::new(Some(broken())));
    let drawing = Arc::clone(&shown);
    let (locked, ready) = mpsc::channel();
    let drawer = thread::spawn(move || {
        let _held = drawing.lock().expect("the lock is free");
        let _ = locked.send(());
        thread::sleep(Duration::from_millis(200));
    });
    ready.recv().expect("the screen thread takes the lock");
    assert!(taken_on_panic(Some("main"), &shown).is_some());
    drawer.join().expect("the screen thread ends");
}
