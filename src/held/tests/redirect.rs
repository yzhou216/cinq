// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    env,
    io::Write,
    process::{Command, Stdio},
};

use super::super::{drain, hold, release, terminal, write};

/// Variable that makes [`child`] run, in the process that the other test
/// starts
const CHILD: &str = "CINQ_HELD_TEST_CHILD";

/// Body of the child process: what is written to descriptor 2 and with
/// [`write()`] between [`hold`] and [`release`] must come out only at
/// [`release`], and what is written to [`terminal`] at once
#[test]
#[ignore = "body of a child process that output_to_descriptors_waits_for_the_release starts"]
fn child() {
    if env::var_os(CHILD).is_none() {
        return;
    }
    let descriptor = |bytes: &[u8]| {
        rustix::io::write(rustix::stdio::stderr(), bytes).expect("descriptor 2 takes bytes")
    };
    let screen = |bytes: &[u8]| {
        terminal()
            .and_then(|mut terminal| terminal.write_all(bytes))
            .expect("the terminal takes bytes");
    };
    screen(b"before\n");
    hold();
    descriptor(b"descriptor\n");
    write(b"own\n");
    screen(b"screen\n");
    release();
    // Descriptor 2 is written apart from the thread of standard error
    drain();
    descriptor(b"after\n");
}

#[test]
fn output_to_descriptors_waits_for_the_release() {
    let output = Command::new(env::current_exe().expect("the test binary has a path"))
        .args([
            "--exact",
            "held::tests::redirect::child",
            "--ignored",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .stdin(Stdio::null())
        .output()
        .expect("the test binary runs");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    // The thread of the redirect hands over descriptor 2 apart from the
    // writes of cinq, so those two come in either order
    assert!(
        matches!(
            &*error,
            "before\nscreen\ndescriptor\nown\nafter\n" | "before\nscreen\nown\ndescriptor\nafter\n"
        ),
        "{error:?}"
    );
}
