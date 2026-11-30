// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn udp_messages_go_out_as_one_datagram_each_also_to_a_host_name() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(PATIENCE)).unwrap();
    let to = socket.local_addr().unwrap();
    let received = |byte: u8| {
        let mut datagram = [0; 16];
        let length = socket.recv(&mut datagram).unwrap();
        assert_eq!(datagram[..length], [byte; 4]);
    };
    network().send(message(udp_to(&socket), 3));
    received(3);
    // Name that the resolver of the test gives the IPv4 address, since the
    // system resolver is slow or absent on some machines
    let named = message(Destination::Udp(format!("localhost:{}", to.port())), 4).remove(0);
    deliver(None, named, Instant::now(), PATIENT, |_| Ok(to)).unwrap();
    received(4);
}

#[test]
fn localhost_gives_an_ipv4_address_where_it_resolves() {
    // Where the system has no `localhost`, there is nothing to check
    if let Ok(address) = ipv4_address("localhost:9") {
        assert!(address.is_ipv4());
        assert_eq!(address.port(), 9);
    }
}

#[test]
fn a_host_that_cannot_be_found_is_told_in_few_words() {
    // The words of the resolver, as getaddrinfo fails, are replaced, and no
    // lookup runs here since the outcome would depend on the system resolver
    let failed = |kind| {
        unfound(std::io::Error::new(
            kind,
            "failed to lookup address information",
        ))
    };
    assert_eq!(failed(ErrorKind::Other).to_string(), "cannot find the host");
    assert_eq!(
        failed(ErrorKind::NotFound).to_string(),
        "cannot find the host"
    );
    // An address that cannot be read keeps its own words
    assert_eq!(
        failed(ErrorKind::InvalidInput).kind(),
        ErrorKind::InvalidInput
    );
    let error = ipv4_address("no port").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
}

#[test]
fn udp_messages_may_go_to_a_broadcast_address() {
    assert!(udp_socket().unwrap().broadcast().unwrap());
}

#[test]
fn a_burst_to_a_host_name_resolves_it_once() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(PATIENCE)).unwrap();
    let to = socket.local_addr().unwrap();
    let lookups = Cell::new(0);
    let resolve = |_: &str| {
        lookups.set(lookups.get() + 1);
        Ok(to)
    };
    let destination = Destination::Udp("console.local:9000".to_owned());
    (0..3).fold(None, |kept, byte| {
        let outgoing = message(destination.clone(), byte).remove(0);
        let kept = deliver(kept, outgoing, Instant::now(), PATIENT, resolve).unwrap();
        let mut datagram = [0; 16];
        let length = socket.recv(&mut datagram).unwrap();
        assert_eq!(datagram[..length], [byte; 4]);
        kept
    });
    assert_eq!(lookups.get(), 1);
}

#[test]
fn a_message_on_its_way_goes_out_before_the_network_is_dropped() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let network = network();
    network.send(message(udp_to(&socket), 9));
    drop(network);
    // Nothing waits for the datagram now, so it has come or it never will
    socket.set_nonblocking(true).unwrap();
    let mut datagram = [0; 16];
    let length = socket.recv(&mut datagram).unwrap();
    assert_eq!(datagram[..length], [9; 4]);
}
