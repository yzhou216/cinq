// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    io::{self, Write},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

use super::write;

/// Terminal that takes no byte until it is let, as one paused with Control+s
struct Paused(mpsc::Receiver<()>);

impl Write for Paused {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = self.0.recv();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Terminal that keeps what it takes
struct Open(Arc<Mutex<Vec<u8>>>);

impl Write for Open {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("the bytes can be locked")
            .extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn paused_terminal_holds_the_caller_no_longer_than_the_patience() {
    let (let_go, paused) = mpsc::channel();
    let start = Instant::now();
    write(
        move || Ok(Paused(paused)),
        "bytes".to_owned(),
        Duration::from_millis(100),
    );
    assert!(start.elapsed() < Duration::from_secs(5));
    // Lets the thread left behind end
    let _ = let_go.send(());
}

#[test]
fn open_terminal_has_the_bytes_before_the_call_returns() {
    let taken = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&taken);
    write(
        move || Ok(Open(kept)),
        "bytes".to_owned(),
        Duration::from_secs(10),
    );
    assert_eq!(*taken.lock().expect("the bytes can be locked"), b"bytes");
}
