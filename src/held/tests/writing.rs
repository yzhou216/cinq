// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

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
