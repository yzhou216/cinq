// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading of one datagram into the commands and the notes that it gives

use std::net::IpAddr;

use super::{Heard, MESSAGES};
use crate::{
    back::osc::{
        incoming::{self, Message},
        remote::Reading,
    },
    survive::{self, Worker},
    warn,
};

/// Most characters of an unknown address that a warning holds
const ADDRESS: usize = 64;

/// Returns what a datagram from `sender` gives, in order, a command for each
/// message that is one and a note for each part that is not, and warns of
/// the parts that are not
pub(super) fn commands(datagram: &[u8], sender: IpAddr) -> Vec<Heard> {
    let ignored = |what: String| {
        let line = format!("OSC from {sender}: {what}");
        warn::once(&line);
        Heard::Ignored(line)
    };
    let Some(messages) = incoming::packet(datagram) else {
        return vec![ignored("not an OSC packet".to_owned())];
    };
    let dropped = (messages.len() > MESSAGES)
        .then(|| ignored(format!("more than {MESSAGES} messages, the rest dropped")));
    messages
        .iter()
        .take(MESSAGES)
        .filter_map(|message| match message {
            Some(message) => match message.reading() {
                Reading::Command(remote) => Some(Heard::Command(sender, remote)),
                Reading::Released => None,
                Reading::Unknown => Some(ignored(format!("unknown {}", address(message)))),
            },
            None => Some(ignored(
                "part of the packet that is not OSC, ignored".to_owned(),
            )),
        })
        .chain(dropped)
        .collect()
}

/// Returns the address of a message as the terminal may show it, quoted
/// with control characters escaped, and cut short, since anyone on the
/// network can send it
fn address(message: &Message) -> String {
    let shown: String = message.address.chars().take(ADDRESS).collect();
    format!("address {shown:?}")
}

/// Returns what `work` hears of one datagram, or nothing where it panics, so
/// that the datagram costs itself and the listener goes on, since anyone on
/// the network can send one
pub(super) fn heard(work: impl FnOnce() -> Vec<Heard>) -> Vec<Heard> {
    survive::survived(Worker::OscListener, work).unwrap_or_default()
}
