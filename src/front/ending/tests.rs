// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests that run in a process of their own, since a signal ends it

use std::{
    env,
    io::{BufRead, BufReader, Read},
    process::{Child, Command, Stdio},
    thread,
    time::Duration,
};

use super::{Settler, handle};
use crate::{
    held,
    waiting::{LIMIT, within},
};

/// Variable that makes [`child`] run
const CHILD: &str = "CINQ_ENDING_CHILD";

const LINES: usize = 64;

/// Body of the child process that the test below starts: it queues far more
/// than a pipe holds for standard error, says so, and waits for a signal
#[test]
#[ignore = "body of a child process that a test of ending starts"]
fn child() {
    if env::var_os(CHILD).is_some() {
        handle(Settler::default());
        (0..LINES).for_each(|_| held::write(&[b'x'; 4096]));
        println!("queued");
        thread::sleep(LIMIT);
    }
}

/// Body of the child process that the second test below starts: another
/// handler is in place by the time cinq asks for its own
#[test]
#[ignore = "body of a child process that a test of ending starts"]
fn child_with_a_handler_already_set() {
    if env::var_os(CHILD).is_some() {
        ctrlc::set_handler(|| ()).expect("the first handler of the process");
        handle(Settler::default());
        held::drain();
    }
}

/// Starts the test binary on the ignored test `name`, which is the body of a
/// child process, with its standard output and error piped
fn child_of(name: &str) -> Child {
    Command::new(env::current_exe().expect("the test binary has a path"))
        .args(["--exact", name, "--ignored", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the test binary runs")
}

#[test]
fn a_handler_that_cannot_be_set_is_told_on_standard_error() {
    let output = child_of("front::ending::tests::child_with_a_handler_already_set")
        .wait_with_output()
        .expect("the child ends");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("cinq: cannot catch signals"),
        "standard error holds {error:?}"
    );
}

/// Waits for the line that says the child has queued its bytes
fn queued(child: &mut Child) {
    let output = child.stdout.take().expect("standard output is piped");
    let seen = BufReader::new(output)
        .lines()
        .map_while(Result::ok)
        .any(|line| line == "queued");
    assert!(seen, "the child never queued its bytes");
}

#[test]
fn a_signal_waits_for_the_standard_error_that_is_queued_and_ends_with_130() {
    let mut child = child_of("front::ending::tests::child");
    queued(&mut child);
    let signalled = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(signalled.success());
    // Reader that comes late, as a terminal that was paused does
    thread::sleep(Duration::from_millis(300));
    let mut error = Vec::new();
    child
        .stderr
        .take()
        .expect("standard error is piped")
        .read_to_end(&mut error)
        .expect("standard error reads");
    let status = within(LIMIT, || child.try_wait().ok().flatten());
    let _ = child.kill();
    let written = error.iter().filter(|byte| **byte == b'x').count();
    assert_eq!(written, LINES * 4096);
    assert_eq!(status.and_then(|status| status.code()), Some(130));
}
