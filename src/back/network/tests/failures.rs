// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Waits until the problems of the `named` destinations number `count`, and
/// returns them, since a send that stops counting as pending says nothing
/// of when its outcome shows, and fails the test where they never do
fn problems_of<T: Copy>(
    network: &Network,
    named: &BTreeMap<String, T>,
    count: usize,
) -> Vec<(T, String)> {
    waiting::until(&format!("{count} problems"), || {
        Some(network.problems(named)).filter(|problems| problems.len() == count)
    })
}

#[test]
fn failure_to_reach_a_destination_shows_until_a_message_gets_there() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let destination = tcp_to(&listener);
    drop(listener);
    let named = named(std::slice::from_ref(&destination));
    let network = Network::open();
    network.send(message(destination.clone(), 5));
    let problems = problems_of(&network, &named, 1);
    // Windows tries a closed port again before it refuses, for longer than
    // a message waits
    let words = if cfg!(windows) {
        "connection timed out"
    } else {
        "connection refused"
    };
    assert_eq!(
        problems[0].1,
        format!("message not sent: {words}"),
        "the words without the destination or the error number"
    );
    let listener = TcpListener::bind(address).unwrap();
    network.send(message(destination, 6));
    assert_eq!(frame(&listener), framed(&[6; 4]));
    problems_of(&network, &named, 0);
}

#[test]
fn message_that_waited_past_its_second_is_dropped_rather_than_sent_late() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_millis(500)))
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let destinations = [udp_to(&socket), tcp_to(&listener)];
    let network = Network::open();
    let handed = Instant::now().checked_sub(Duration::from_secs(2)).unwrap();
    network.send_since(
        destinations
            .iter()
            .cloned()
            .flat_map(|to| message(to, 7))
            .collect(),
        handed,
    );
    let problems = problems_of(&network, &named(&destinations), 2);
    assert!(
        problems
            .iter()
            .all(|(_, problem)| { problem.ends_with(": more than a second late") })
    );
    assert!(socket.recv(&mut [0; 16]).is_err());
    listener.set_nonblocking(true).unwrap();
    assert!(
        listener
            .accept()
            .is_err_and(|error| error.kind() == ErrorKind::WouldBlock)
    );
}

fn named(destinations: &[Destination]) -> BTreeMap<String, ()> {
    destinations.iter().map(|to| (to.to_string(), ())).collect()
}

fn refusing() -> Destination {
    tcp_to(&TcpListener::bind("127.0.0.1:0").unwrap())
}

#[test]
fn warning_of_a_destination_that_no_cue_names_any_more_goes_away() {
    let destination = refusing();
    let network = Network::open();
    network.send(message(destination.clone(), 8));
    let named = named(&[destination]);
    problems_of(&network, &named, 1);
    assert!(network.problems(&BTreeMap::<String, ()>::new()).is_empty());
    assert!(network.problems(&named).is_empty());
}

#[test]
fn problem_comes_with_the_value_that_names_its_destination() {
    let destination = refusing();
    let network = Network::open();
    network.send(message(destination.clone(), 9));
    let named = BTreeMap::from([(destination.to_string(), 4_u8)]);
    let problems = problems_of(&network, &named, 1);
    assert_eq!(problems[0].0, 4);
}

#[test]
fn messages_to_a_thread_that_has_gone_are_not_left_counted() {
    let (sender, gone) = std::sync::mpsc::channel();
    drop(gone);
    let network = Network {
        sender,
        shared: Default::default(),
        patience: Patience::STANDARD,
    };
    network.send(message(Destination::Udp("127.0.0.1:9".to_owned()), 1));
    assert_eq!(network.shared.pending.load(Ordering::Relaxed), 0);
    assert_eq!(network.checks(), None);
}

#[test]
fn message_to_a_worker_that_has_gone_is_not_left_counted() {
    let (queue, gone) = std::sync::mpsc::channel();
    drop(gone);
    let shared = crate::back::network::Shared::default();
    shared.pending.store(1, Ordering::Relaxed);
    let outgoing = message(Destination::Udp("127.0.0.1:9".to_owned()), 1).remove(0);
    crate::back::network::dispatch::hand(&queue, (Instant::now(), outgoing), &shared);
    assert_eq!(shared.pending.load(Ordering::Relaxed), 0);
}

fn panicking_resolver(address: &str) -> std::io::Result<std::net::SocketAddr> {
    assert!(address != "panic.test:1", "the resolver failed");
    ipv4_address(address)
}

/// Waits until nothing is pending, and fails the test if that never happens
fn pending_gone(shared: &crate::back::network::Shared) {
    waiting::until("nothing pending", || {
        (shared.pending.load(Ordering::Relaxed) == 0).then_some(())
    });
}

#[test]
fn message_whose_delivery_panics_fails_alone_and_the_worker_sends_the_next() {
    let socket = receiving();
    let shared = std::sync::Arc::new(crate::back::network::Shared::default());
    let (queue, messages) = std::sync::mpsc::channel();
    let worker = {
        let shared = std::sync::Arc::clone(&shared);
        thread::spawn(move || {
            crate::back::network::worker::work(
                "test",
                &messages,
                &shared,
                Patience::STANDARD,
                panicking_resolver,
            );
        })
    };
    let outgoing = |destination, byte| (Instant::now(), message(destination, byte).remove(0));
    shared.pending.store(1, Ordering::Relaxed);
    queue
        .send(outgoing(Destination::Udp("panic.test:1".to_owned()), 1))
        .unwrap();
    pending_gone(&shared);
    assert_eq!(
        crate::lock::lock(&shared.problems)
            .get("test")
            .map(String::as_str),
        Some("internal error: the resolver failed")
    );
    shared.pending.store(1, Ordering::Relaxed);
    queue.send(outgoing(udp_to(&socket), 2)).unwrap();
    assert_eq!(datagram(&socket), [2; 4]);
    drop(queue);
    worker.join().expect("the worker survived the panic");
    assert_eq!(shared.pending.load(Ordering::Relaxed), 0);
    assert!(crate::lock::lock(&shared.problems).is_empty());
}
