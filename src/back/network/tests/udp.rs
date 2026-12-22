// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn udp_messages_go_out_as_one_datagram_each_also_to_a_host_name() {
    let socket = receiving();
    let to = socket.local_addr().unwrap();
    network().send(message(udp_to(&socket), 3));
    assert_eq!(datagram(&socket), [3; 4]);
    // Name that the resolver of the test gives the IPv4 address, since the
    // system resolver is slow or absent on some machines
    let named = message(Destination::Udp(format!("localhost:{}", to.port())), 4).remove(0);
    deliver(None, named, Instant::now(), PATIENT, |_| Ok(to)).unwrap();
    assert_eq!(datagram(&socket), [4; 4]);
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
    let socket = receiving();
    let to = socket.local_addr().unwrap();
    let lookups = Cell::new(0);
    let resolve = |_: &str| {
        lookups.set(lookups.get() + 1);
        Ok(to)
    };
    let destination = Destination::Udp("console.local:9000".to_owned());
    (0..3).fold(None, |kept, byte| {
        let outgoing = message(destination.clone(), byte).remove(0);
        let kept = Some(deliver(kept, outgoing, Instant::now(), PATIENT, resolve).unwrap());
        assert_eq!(datagram(&socket), [byte; 4]);
        kept
    });
    assert_eq!(lookups.get(), 1);
}

#[test]
fn a_message_on_its_way_goes_out_before_the_network_is_dropped() {
    let socket = receiving();
    let network = network();
    let shared = std::sync::Arc::clone(&network.shared);
    network.send(message(udp_to(&socket), 9));
    drop(network);
    // Dropping waits until the message has left, which loopback may take a
    // moment more to deliver on some systems
    assert!(!shared.pending.any());
    assert_eq!(datagram(&socket), [9; 4]);
}

#[test]
fn a_host_is_looked_up_again_for_the_first_message_after_a_quiet_spell() {
    let socket = receiving();
    let lookups = std::sync::Arc::new(AtomicUsize::new(0));
    let counted = {
        let lookups = std::sync::Arc::clone(&lookups);
        move |address: &str| {
            lookups.fetch_add(1, Ordering::Relaxed);
            ipv4_address(address)
        }
    };
    let shared = std::sync::Arc::new(crate::back::network::Shared::default());
    let patience = Patience {
        quiet: Duration::from_millis(50),
        ..PATIENT
    };
    let (queue, messages) = std::sync::mpsc::channel();
    let worker = {
        let shared = std::sync::Arc::clone(&shared);
        thread::spawn(move || {
            let named = Destination::Udp("test:1".to_owned());
            crate::back::network::worker::work(&named, &messages, &shared, patience, counted);
        })
    };
    let send = |byte, handed| {
        shared.pending.add(1);
        queue
            .send((handed, message(udp_to(&socket), byte).remove(0)))
            .unwrap();
        datagram(&socket)
    };
    assert_eq!(send(1, Instant::now()), [1; 4]);
    // The worker notes when it used the link before it takes the message off
    // the count, and judges the next message by the time it was handed over
    // at, which here lies past the quiet spell
    shared.pending.wait_idle(PATIENCE);
    assert!(!shared.pending.any(), "the first message is done");
    assert_eq!(send(2, Instant::now() + patience.quiet * 2), [2; 4]);
    drop(queue);
    worker.join().unwrap();
    assert_eq!(lookups.load(Ordering::Relaxed), 2);
}

#[test]
fn quiet_spell_is_judged_by_the_time_of_the_message() {
    let patience = Patience {
        quiet: Duration::from_millis(50),
        ..PATIENT
    };
    let used = Instant::now();
    let handed = |millis| used + Duration::from_millis(millis);
    assert!(!patience.outlasted(used, handed(50)));
    assert!(patience.outlasted(used, handed(51)));
    let earlier = used.checked_sub(Duration::from_secs(5)).unwrap();
    assert!(
        !patience.outlasted(used, earlier),
        "a message handed over while the last one was delivered finds the link fresh"
    );
}
