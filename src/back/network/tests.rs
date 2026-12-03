// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod failures;
mod tcp;
mod udp;

use std::{
    cell::Cell,
    collections::BTreeMap,
    io::{ErrorKind, Read, Write},
    iter,
    net::{TcpListener, TcpStream, UdpSocket},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

use super::{
    Network, Patience,
    address::{ipv4_address, udp_socket, unfound},
    connection,
    worker::deliver,
};
use crate::{
    back::osc::{Destination, Outgoing, framed},
    waiting,
};

/// Longest that a test waits, which only a broken test reaches
const PATIENCE: Duration = Duration::from_secs(10);

/// Limits that a loaded machine cannot reach, so that no test races the
/// clock of the sender
const PATIENT: Patience = Patience {
    late: PATIENCE,
    quiet: PATIENCE,
};

fn network() -> Network {
    Network::with_patience(PATIENT)
}

fn tcp_to(listener: &TcpListener) -> Destination {
    Destination::Tcp(listener.local_addr().unwrap().to_string())
}

fn udp_to(socket: &UdpSocket) -> Destination {
    Destination::Udp(socket.local_addr().unwrap().to_string())
}

fn receiving() -> UdpSocket {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(PATIENCE)).unwrap();
    socket
}

fn datagram(socket: &UdpSocket) -> Vec<u8> {
    let mut bytes = [0; 16];
    let length = socket.recv(&mut bytes).unwrap();
    bytes[..length].to_vec()
}

fn message(destination: Destination, byte: u8) -> Vec<Outgoing> {
    vec![Outgoing {
        destination,
        packet: vec![byte; 4],
    }]
}

fn accepted(listener: &TcpListener) -> TcpStream {
    listener.set_nonblocking(true).unwrap();
    let (stream, _) = waiting::within(PATIENCE, || listener.accept().ok())
        .expect("a connection arrives before the patience runs out");
    // Taken from a listener that does not block, which some systems pass on
    stream.set_nonblocking(false).unwrap();
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    stream
}

fn next(mut stream: &TcpStream) -> Vec<u8> {
    let mut frame = vec![0; framed(&[0; 4]).len()];
    stream.read_exact(&mut frame).unwrap();
    frame
}

fn frame(listener: &TcpListener) -> Vec<u8> {
    next(&accepted(listener))
}
