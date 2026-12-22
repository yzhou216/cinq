// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Watch started anew while a look of the watch before it still goes on, as
//! a subscription that iced replaces does while its last pass waits

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};

use super::recheck::{directory, read};
use crate::{
    back::{
        bounded::Claims,
        load::watch::{Watch, looked},
    },
    lock::lock,
    waiting,
};

#[test]
fn file_whose_look_goes_on_is_not_looked_at_by_a_watch_started_anew() {
    static BUSY: Claims<PathBuf> = Claims::new();
    let directory = directory();
    let workspace = read(&directory, &["good.wav"]);
    let files: Arc<[Watch]> = Watch::all(&workspace, workspace.to_recheck()).into();
    // Each look tells that it began and then waits until the test ends, as a
    // stat on a dead mount does
    let (told, events) = mpsc::channel();
    let (held, blocked) = mpsc::channel::<()>();
    let blocked = Arc::new(Mutex::new(blocked));
    let look = {
        let told = told.clone();
        move |_: &Watch| {
            let _ = told.send("look");
            let _ = lock(&blocked).recv();
            true
        }
    };
    // Waits of both watches outlast the test, so that neither gives up on
    // its look while the test runs
    let patience = waiting::LIMIT * 3;
    let first = {
        let (files, look) = (Arc::clone(&files), look.clone());
        thread::spawn(move || looked(&BUSY, &files, patience, look))
    };
    assert_eq!(events.recv_timeout(waiting::LIMIT), Ok("look"));
    let anew = thread::spawn(move || {
        let changed = looked(&BUSY, &files, patience, look);
        let _ = told.send("done");
        changed
    });
    let next = events.recv_timeout(waiting::LIMIT);
    drop(held);
    let ended = (first.join().ok(), anew.join().ok());
    assert_eq!(
        next,
        Ok("done"),
        "the file was looked at again while its first look went on"
    );
    assert_eq!(ended, (Some(true), Some(false)));
}
