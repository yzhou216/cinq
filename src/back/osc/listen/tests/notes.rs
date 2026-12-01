// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    iter,
    net::UdpSocket,
    time::{Duration, Instant},
};

use super::{
    super::{
        Heard, Remote, listen,
        notes::{NOTE, Notes},
    },
    LOOPBACK, free, heard_from, ready,
};
use crate::{back::osc, waiting};

#[test]
fn notes_of_what_was_no_command_pass_once_a_second_and_commands_always() {
    let notes = Notes::default();
    let now = Instant::now();
    let ignored = Heard::Ignored("OSC: not an OSC packet".into());
    let command = Heard::Command(LOOPBACK.into(), Remote::Go);
    assert!(notes.allow(&ignored, now));
    assert!(!notes.allow(&ignored, now));
    assert!(notes.allow(&command, now));
    assert!(!notes.allow(&ignored, now + NOTE - Duration::from_millis(1)));
    assert!(notes.allow(&ignored, now + NOTE));
    assert!(!notes.allow(&ignored, now + NOTE));
}

#[test]
fn flood_of_junk_gives_the_stream_one_note_and_still_the_command_after_it() {
    let address = free();
    let go = osc::packet("/go").unwrap();
    let mut stream = Box::pin(listen(address));
    let sender = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    // Junk until the thread has bound the socket and the first note comes
    let first = heard_from(&mut stream, &sender, address, b"junk");
    assert!(matches!(first, Heard::Ignored(_)));
    (0..50).for_each(|_| {
        sender.send_to(b"junk", address).unwrap();
    });
    sender.send_to(&go, address).unwrap();
    // Everything that comes up to and with the command
    let mut heard = Vec::new();
    waiting::until("the command", || {
        heard.extend(iter::from_fn(|| ready(&mut stream)));
        heard
            .iter()
            .any(|one| matches!(one, Heard::Command(..)))
            .then_some(())
    });
    let notes = heard
        .iter()
        .filter(|one| matches!(one, Heard::Ignored(_)))
        .count();
    assert!(notes <= 1, "{notes} notes of fifty datagrams");
}
