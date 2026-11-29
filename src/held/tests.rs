// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the buffer of held output and of what comes out of it

use super::buffer::{Buffer, CAP};

fn written(buffer: Buffer) -> String {
    String::from_utf8_lossy(&buffer.written()).into_owned()
}

/// Returns the line that tells how many bytes were dropped
fn notice(dropped: usize) -> String {
    let bytes = if dropped == 1 { "byte" } else { "bytes" };
    format!("cinq: {dropped} {bytes} of output written while the problems showed were dropped")
}

/// Returns the notice line of a buffer that dropped bytes, and what it kept
fn noticed(buffer: Buffer) -> (String, String) {
    let out = written(buffer);
    let (notice, kept) = out.split_once('\n').expect("a notice line comes first");
    (notice.to_owned(), kept.to_owned())
}

#[test]
fn bytes_come_out_in_the_order_they_were_held_and_nothing_held_as_nothing() {
    let buffer = Buffer::new()
        .pushed(b"first\n")
        .pushed(b"")
        .pushed(b"second\n");
    assert_eq!(written(buffer), "first\nsecond\n");
    assert_eq!(written(Buffer::new()), "");
}

#[test]
fn buffer_keeps_the_newest_bytes_and_counts_the_dropped() {
    let old = vec![b'a'; CAP - 2];
    let (line, kept) = noticed(Buffer::new().pushed(&old).pushed(b"bcdef"));
    assert_eq!(line, notice(3));
    assert_eq!(kept.len(), CAP);
    assert!(
        kept.starts_with('a') && kept.ends_with("abcdef"),
        "{kept:?}"
    );
}

#[test]
fn a_single_dropped_byte_is_told_in_the_singular() {
    let (line, _) = noticed(Buffer::new().pushed(&vec![b'a'; CAP + 1]));
    assert_eq!(
        line,
        "cinq: 1 byte of output written while the problems showed were dropped"
    );
}

#[test]
fn buffer_filled_to_its_cap_drops_nothing() {
    let buffer = Buffer::new().pushed(&vec![b'a'; CAP]);
    assert_eq!(written(buffer).len(), CAP);
}

#[test]
fn bytes_that_alone_exceed_the_cap_keep_their_end() {
    let big = [vec![b'a'; 10], vec![b'b'; CAP]].concat();
    let (line, kept) = noticed(Buffer::new().pushed(b"older").pushed(&big));
    assert_eq!(line, notice(5 + 10));
    assert_eq!(kept, "b".repeat(CAP));
}

#[test]
fn dropped_bytes_add_up_over_many_pushes() {
    let buffer = (0..4).fold(Buffer::new(), |buffer, _| {
        buffer.pushed(&vec![b'x'; CAP / 2])
    });
    assert_eq!(written(buffer).lines().next(), Some(notice(CAP).as_str()));
}

/// Tests that run in a process of their own, since they point the
/// descriptors of standard output and error at a pipe
#[cfg(unix)]
mod redirect {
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
                "before\nscreen\ndescriptor\nown\nafter\n"
                    | "before\nscreen\nown\ndescriptor\nafter\n"
            ),
            "{error:?}"
        );
    }
}

/// Tests of the thread that writes to standard error, with a sink of their
/// own in its place
mod writing {
    use std::{
        io::{self, Write},
        mem,
        sync::{
            Arc, Mutex,
            mpsc::{self, Sender},
        },
        time::Duration,
    };

    use super::super::{Held, Writer, apply_to, writing};
    use crate::lock::lock;

    /// Wait that a test gives `drain`, which returns as soon as the thread
    /// is done, so that it costs nothing unless the test is wrong
    const LONG: Duration = Duration::from_secs(60);

    /// Sink that hands each write to a closure, which says whether it worked
    struct Sink<F>(F);

    impl<F: FnMut(&[u8]) -> io::Result<()>> Write for Sink<F> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            (self.0)(bytes).map(|()| bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Returns a writer whose sink waits for a turn from the gate before each
    /// write and goes on without waiting once the gate is dropped, the gate,
    /// and what the sink wrote
    fn gated() -> (Writer, Sender<()>, Arc<Mutex<Vec<u8>>>) {
        let (gate, turns) = mpsc::channel();
        let out = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&out);
        let writer = Writer::start(Sink(move |bytes: &[u8]| {
            let _ = turns.recv();
            lock(&kept).extend(bytes);
            Ok(())
        }))
        .expect("the thread starts");
        (writer, gate, out)
    }

    fn text(out: &Mutex<Vec<u8>>) -> String {
        String::from_utf8_lossy(&lock(out)).into_owned()
    }

    #[test]
    fn writes_return_while_the_sink_is_blocked() {
        let (writer, gate, out) = gated();
        ["a", "b", "c"]
            .into_iter()
            .for_each(|bytes| writer.write(bytes.as_bytes().to_vec()));
        assert_eq!(text(&out), "");
        drop(gate);
        writer.drain(LONG);
        assert_eq!(text(&out), "abc");
    }

    #[test]
    fn drain_writes_what_is_queued() {
        let (writer, gate, out) = gated();
        writer.write(b"one\n".to_vec());
        writer.write(Vec::new());
        writer.write(b"two\n".to_vec());
        drop(gate);
        writer.drain(LONG);
        assert_eq!(text(&out), "one\ntwo\n");
    }

    #[test]
    fn drain_gives_up_while_the_sink_stays_blocked() {
        let (writer, gate, out) = gated();
        writer.write(b"a".to_vec());
        writer.drain(Duration::from_millis(20));
        assert_eq!(text(&out), "");
        drop(gate);
        writer.drain(LONG);
        assert_eq!(text(&out), "a");
    }

    #[test]
    fn bytes_come_out_in_the_order_written_through_hold_and_release() {
        let (writer, gate, out) = gated();
        // Own state, so that no descriptor of the test process moves
        let state = Mutex::new(Held::default());
        let step = |bytes: &'static [u8]| apply_to(&state, Some(&writer), writing(bytes));
        step(b"before\n");
        apply_to(&state, Some(&writer), |held| {
            (
                Held {
                    holding: true,
                    ..held
                },
                Vec::new(),
            )
        });
        step(b"held one\n");
        step(b"held two\n");
        assert_eq!(text(&out), "");
        apply_to(&state, Some(&writer), Held::released);
        step(b"after\n");
        drop(gate);
        writer.drain(LONG);
        assert_eq!(text(&out), "before\nheld one\nheld two\nafter\n");
    }

    #[test]
    fn a_panicking_sink_leaves_its_callers_as_they_were() {
        let writer = Writer::start(Sink(|_: &[u8]| -> io::Result<()> {
            panic!("the sink panics")
        }))
        .expect("the thread starts");
        writer.write(b"a".to_vec());
        writer.drain(LONG);
        writer.write(b"b".to_vec());
        writer.drain(LONG);
    }

    #[test]
    fn a_closed_sink_is_ignored() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&out);
        // Fails its first write as a closed standard error does, and keeps the
        // bytes of the next
        let mut failed = false;
        let writer = Writer::start(Sink(move |bytes: &[u8]| -> io::Result<()> {
            if mem::replace(&mut failed, true) {
                lock(&kept).extend(bytes);
                Ok(())
            } else {
                Err(io::ErrorKind::BrokenPipe.into())
            }
        }))
        .expect("the thread starts");
        writer.write(b"lost".to_vec());
        writer.write(b"kept".to_vec());
        writer.drain(LONG);
        assert_eq!(text(&out), "kept");
    }
}
