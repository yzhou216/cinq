// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests that run in a process of their own, since a signal ends it

use std::{
    env,
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

use super::*;
use crate::{
    front::ending::handle,
    waiting::{LIMIT, within},
};

/// Variable that makes [`child`] run, and names the directory of the kept
/// files
const CHILD: &str = "CINQ_KEEPER_ENDING_CHILD";

/// Body of the child process that the test below starts: it keeps a change
/// that waits behind a slow disk, says so, and waits for a signal
#[test]
#[ignore = "body of a child process that a test of ending starts"]
fn child() {
    if let Some(directory) = env::var_os(CHILD) {
        let settler = Settler::default();
        handle(settler.clone());
        let mut keeper = Keeper::new(Some(PathBuf::from(directory)));
        settler.watch(&keeper);
        let (started, running) = mpsc::channel();
        keeper.after(move || {
            let _ = started.send(());
            thread::sleep(Duration::from_secs(1));
        });
        // The change must come after the thread has taken the job that holds
        // it, or both would be made before it sleeps
        let _ = running.recv();
        kept_by(&mut keeper, &renamed(storm(), "Cue"));
        println!("kept");
        thread::sleep(LIMIT);
    }
}

#[test]
fn a_signal_waits_for_the_keeper_to_make_the_changes_that_wait() {
    let directory = temporary();
    let mut child = Command::new(env::current_exe().expect("the test binary has a path"))
        .args([
            "--exact",
            "front::update::show::tests::keeper::ending::child",
            "--ignored",
            "--nocapture",
        ])
        .env(CHILD, directory.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the test binary runs");
    let output = child.stdout.take().expect("standard output is piped");
    let seen = BufReader::new(output)
        .lines()
        .map_while(Result::ok)
        .any(|line| line == "kept");
    assert!(seen, "the child never kept the change");
    let signalled = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(signalled.success());
    let status = within(LIMIT, || child.try_wait().ok().flatten());
    let _ = child.kill();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    assert!(
        fs::read_to_string(kept).is_ok_and(|text| text.contains("Cue")),
        "the kept file holds the change"
    );
    assert_eq!(status.and_then(|status| status.code()), Some(130));
}
