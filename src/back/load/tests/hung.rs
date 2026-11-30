// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs,
    process::{Command as Process, ExitStatus},
    thread,
    time::{Duration, Instant},
};

use iced::futures::channel::mpsc::{self, TryRecvError, UnboundedReceiver};
use tempfile::TempDir;

use super::{findings, playing};
use crate::back::{
    Command, Kind, Media,
    audio::tests::silence,
    load::{Load, load_each},
    workspace::tests::fresh,
};

/// Returns what the next file read found, or none once every file is done
/// or when a minute has passed
fn next(receiver: &mut UnboundedReceiver<Vec<Command>>) -> Option<Vec<Command>> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        match receiver.try_recv() {
            Ok(found) => return Some(found),
            Err(TryRecvError::Empty) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }
}

#[test]
fn file_that_never_reads_holds_back_only_its_own_cue() {
    let directory = TempDir::new().expect("a temporary directory can be made");
    let hung = directory.path().join("hung.wav");
    // Opening a pipe that nothing writes to waits for good
    let made = Process::new("mkfifo").arg(&hung).status();
    assert!(made.as_ref().is_ok_and(ExitStatus::success), "{made:?}");
    fs::write(directory.path().join("good.wav"), silence(1.0)).expect("the file can be written");
    let workspace = fresh(vec![
        playing(1, Kind::Audio, "hung.wav"),
        playing(2, Kind::Audio, "good.wav"),
    ])
    .directory(directory.path());
    let loads = Load::all(&workspace, workspace.unloaded());
    let (sender, mut receiver) = mpsc::unbounded();
    // Not joined, as the read of the pipe ends with the test program
    thread::spawn(move || load_each(loads, sender));
    let found = next(&mut receiver).map(findings);
    assert!(
        matches!(found.as_deref(), Some([(2, Media::Loaded { .. })])),
        "{found:?}"
    );
    // The file that hangs has told nothing, and the load is not over
    assert!(matches!(receiver.try_recv(), Err(TryRecvError::Empty)));
}
