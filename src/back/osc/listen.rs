// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Listening for OSC commands on a UDP port, one packet to a datagram
//!
//! A thread of its own receives the datagrams, since a blocking receive
//! must not take a worker of iced's executor, and hands each command to
//! the stream that [`listen`] returns.  A packet that is not OSC, and an
//! address that cinq does not know, go to standard error once for each
//! sender and address, until [`warn`] has written so many lines that it
//! ends them, so that a flood does not fill the terminal or the memory.

mod bind;
mod datagram;
mod notes;
#[cfg(test)]
mod tests;

use std::{
    io,
    net::{IpAddr, SocketAddr, UdpSocket},
    thread,
    time::{Duration, Instant},
};

use futures::{Stream, channel::mpsc};

use super::remote::Remote;
use crate::warn;
use bind::bound;
use datagram::{commands, heard};
use notes::Notes;

/// Longest that the thread waits for a datagram before it looks whether
/// the stream has gone, which frees the port for the next setting
const LOOK: Duration = Duration::from_millis(250);

/// Time between tries to bind an address that failed
const RETRY: Duration = Duration::from_secs(2);

/// Time that the thread of the setting before may hold its port after the
/// stream has gone: one wait for a datagram and the time to see the stream
/// closed
const RELEASE: Duration = Duration::from_millis(500);

const DATAGRAM: usize = 65535;

/// Most messages that one datagram gives commands for.  A real remote sends
/// a few together, while a bundle of thousands fits in one datagram, and
/// each of its messages would fire GO again.
const MESSAGES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    Command(IpAddr, Remote),
    /// Packet or message from the host at the address that is no command,
    /// as the warnings tell it
    Ignored(String),
    /// Why the address could not be listened on, as the sidebar tells it
    Failed(String),
    /// Address that failed, and was told to fail, is listened on now
    Listening,
}

/// Returns the commands that arrive at `address`, or one failure when the
/// address cannot be bound.  The channel has no bound for commands, since the
/// interface takes them as fast as they come and a dropped GO would be worse
/// than the memory of a flood.  What was no command goes on at most once a
/// second, since the sidebar keeps one line of it.
pub fn listen(address: SocketAddr) -> impl Stream<Item = Heard> {
    listen_paced(address, RELEASE, RETRY)
}

/// Listens as [`listen`] does, with the waits of a failed bind given, which
/// lets a test wait for less than a real one
fn listen_paced(
    address: SocketAddr,
    release: Duration,
    retry: Duration,
) -> impl Stream<Item = Heard> {
    let (sender, receiver) = mpsc::unbounded();
    thread::spawn(move || {
        if let Some(socket) = bound(address, &sender, release, retry) {
            receive(&socket, &sender);
        }
    });
    receiver
}

fn tell(sender: &mpsc::UnboundedSender<Heard>, heard: Heard) {
    // Receiver has gone only when the subscription has
    let _ = sender.unbounded_send(heard);
}

fn receive(socket: &UdpSocket, sender: &mpsc::UnboundedSender<Heard>) {
    let mut buffer = vec![0; DATAGRAM];
    let notes = Notes::default();
    while !sender.is_closed() {
        match socket.recv_from(&mut buffer) {
            Ok((length, from)) => heard(|| commands(&buffer[..length], from.ip()))
                .into_iter()
                .filter(|heard| notes.allow(heard, Instant::now()))
                .for_each(|heard| tell(sender, heard)),
            // Error that returns at once would spin the loop
            Err(error) if pauses(&error) => thread::sleep(LOOK),
            // Read timeout, which ends each wait of the socket so that the
            // loop sees a closed stream, means no datagram
            Err(_) => {}
        }
    }
}

/// Returns the reason of a failed bind in words, the kind of the error when
/// it has a plain one and the text of the system otherwise, as a kind such
/// as "uncategorized error" tells nothing
fn reason(error: &io::Error) -> String {
    match error.kind() {
        kind @ (io::ErrorKind::AddrInUse
        | io::ErrorKind::AddrNotAvailable
        | io::ErrorKind::PermissionDenied) => kind.to_string(),
        _ => warn::words(error),
    }
}

/// Returns whether a failed receive may repeat at once, as any error may but
/// a timeout, which has waited already, and a refusal, which the system
/// reports only for a datagram that this socket sent, so that a listener
/// that sends nothing never gets it, and which would delay the next command
/// if waited out
fn pauses(error: &io::Error) -> bool {
    !matches!(
        error.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::ConnectionRefused
    )
}
