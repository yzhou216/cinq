// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod binding;
mod datagrams;
mod notes;

use std::{
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    time::Duration,
};

use futures::{FutureExt, Stream, StreamExt};

use super::Heard;
use crate::waiting;

const LOOPBACK: Ipv4Addr = Ipv4Addr::LOCALHOST;

/// Returns an address on the loopback that nothing listens on
fn free() -> SocketAddr {
    UdpSocket::bind((LOOPBACK, 0))
        .unwrap()
        .local_addr()
        .unwrap()
}

/// Returns what `stream` holds now, without waiting for more
fn ready(stream: &mut (impl Stream<Item = Heard> + Unpin)) -> Option<Heard> {
    stream.next().now_or_never().flatten()
}

/// Sends `datagram` from `sender` to `address`, again every fifty
/// milliseconds, until `stream` gives something, since the thread may not
/// have bound the socket yet
fn heard_from(
    stream: &mut (impl Stream<Item = Heard> + Unpin),
    sender: &UdpSocket,
    address: SocketAddr,
    datagram: &[u8],
) -> Heard {
    waiting::until("the stream giving something", || {
        sender.send_to(datagram, address).unwrap();
        waiting::within(Duration::from_millis(50), || ready(stream))
    })
}

fn heard_after(stream: impl Stream<Item = Heard>, address: SocketAddr, datagram: &[u8]) -> Heard {
    let sender = UdpSocket::bind((LOOPBACK, 0)).unwrap();
    heard_from(&mut Box::pin(stream), &sender, address, datagram)
}
