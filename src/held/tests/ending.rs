// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    env,
    process::{Command, Stdio},
    time::Duration,
};

use super::super::{Drain, write, writer};
use crate::waiting::{LIMIT, within};

/// Variable that makes [`child`] run, and names what it does
const CHILD: &str = "CINQ_HELD_ENDING_CHILD";

/// Longest that the stalled child waits for its queue to drain, far shorter
/// than the [`PATIENCE`](super::super::PATIENCE) of the program, which the
/// test would wait out as well
const STALLED: Duration = Duration::from_millis(100);

/// Body of the child process that the other tests start: with `panic`, it
/// queues a line and ends by a panic, and with `stalled`, it queues far more
/// than a pipe holds and then drains for [`STALLED`]
#[test]
#[ignore = "body of a child process that the other tests of ending start"]
fn child() {
    match env::var(CHILD).as_deref() {
        Ok("panic") => {
            let _drain = Drain;
            write(b"queued\n");
            panic!("the program ends");
        }
        Ok("stalled") => {
            (0..64).for_each(|_| write(&[b'x'; 4096]));
            writer()
                .expect("standard error has a writer")
                .drain(STALLED);
        }
        _ => {}
    }
}

fn started(mode: &str) -> Command {
    let mut command = Command::new(env::current_exe().expect("the test binary has a path"));
    command
        .args([
            "--exact",
            "held::tests::ending::child",
            "--ignored",
            "--nocapture",
        ])
        .env(CHILD, mode)
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    command
}

#[test]
fn a_panic_that_ends_the_program_loses_no_queued_line() {
    let output = started("panic").output().expect("the test binary runs");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{error}");
    assert!(error.contains("queued\n"), "{error:?}");
}

#[test]
fn drain_returns_while_standard_error_has_a_reader_that_never_reads() {
    let mut child = started("stalled")
        .stderr(Stdio::piped())
        .spawn()
        .expect("the test binary runs");
    let ended = within(LIMIT, || child.try_wait().ok().flatten());
    let _ = child.kill();
    assert!(ended.is_some_and(|status| status.success()), "{ended:?}");
}
