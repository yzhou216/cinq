// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    cell::Cell,
    io,
    net::UdpSocket,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use super::{
    super::{Universes, leaving::Leaving, listing::Listing, sending, status::Round},
    universes,
};

/// Quiet time of the idle sender that the test waits ten times
const REFRESH: Duration = Duration::from_millis(20);

#[test]
fn interfaces_are_read_again_only_once_a_second() {
    let start = Instant::now();
    let reads = Cell::new(0);
    let read = || {
        reads.set(reads.get() + 1);
        Ok(vec![reads.get()])
    };
    let at = |seconds: f32| start + Duration::from_secs_f32(seconds);
    let listing = [0.0, 0.025, 0.5, 0.999]
        .into_iter()
        .fold(Listing::new(), |listing, seconds| {
            listing.at(at(seconds), read)
        });
    assert_eq!((reads.get(), listing.items()), (1, [1].as_slice()));
    let listing = listing.at(at(1.0), read).at(at(1.5), read);
    assert_eq!((reads.get(), listing.items()), (2, [2].as_slice()));
}

#[test]
fn interfaces_that_the_system_would_not_list_are_kept_as_the_reason() {
    let listing = Listing::<u8>::new().at(Instant::now(), || {
        Err(io::ErrorKind::PermissionDenied.into())
    });
    assert_eq!(listing.items(), [].as_slice());
    assert_eq!(
        listing.count().map_err(io::Error::kind),
        Err(io::ErrorKind::PermissionDenied)
    );
}

fn refused() -> io::Result<usize> {
    Err(io::ErrorKind::NetworkUnreachable.into())
}

#[test]
fn a_round_is_out_idle_or_stuck_in_words() {
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    [
        // A list that the system would not give is no list that was empty
        (
            Round::of(Err(&denied), true, &[]),
            Round::Stuck("cannot list the network interfaces: permission denied".to_owned()),
        ),
        // One packet out is out whatever the others do
        (Round::of(Ok(2), true, &[refused(), Ok(512)]), Round::Out),
        // Nothing due tells nothing
        (Round::of(Ok(0), false, &[]), Round::Idle),
        (Round::of(Ok(2), false, &[refused()]), Round::Idle),
        (
            Round::of(Ok(0), true, &[]),
            Round::Stuck("no network interface".to_owned()),
        ),
        (
            Round::of(Ok(1), true, &[refused(), refused()]),
            Round::Stuck("not sent: network unreachable".to_owned()),
        ),
    ]
    .into_iter()
    .for_each(|(round, wanted)| assert_eq!(round, wanted));
}

#[test]
fn a_problem_is_told_when_it_starts_and_when_it_ends_but_not_in_between() {
    let stuck = Round::Stuck("no network interface".to_owned());
    let problem = Some("no network interface".to_owned());
    assert_eq!(stuck.told(None), Some(problem.clone()));
    assert_eq!(stuck.told(problem.as_deref()), None);
    assert_eq!(Round::Out.told(problem.as_deref()), Some(None));
    assert_eq!(Round::Out.told(None), None);
    assert_eq!(Round::Idle.told(problem.as_deref()), None);
}

#[test]
fn sender_with_nothing_to_send_sleeps_until_the_patch_changes() {
    let (sender, levels) = mpsc::channel();
    let change = thread::spawn(move || {
        // Ten refreshes, which an idle sender must not wake for
        thread::sleep(10 * REFRESH);
        sender.send(Universes::from([(1, [0; 512])]))
    });
    let (latest, leaving) =
        sending::receive(&levels, Universes::new(), Leaving::default(), REFRESH)
            .expect("the sender is still there");
    assert_eq!((latest.len(), leaving.is_empty()), (1, true));
    change.join().expect("the thread ends").expect("it sends");
}

#[test]
fn a_round_that_panics_costs_that_round_and_not_the_thread() {
    let (sender, levels) = mpsc::channel();
    let (reporter, mut reports) = futures::channel::mpsc::unbounded();
    let reads = Cell::new(0);
    let sending = thread::spawn(move || {
        let read = || {
            reads.set(reads.get() + 1);
            assert!(reads.get() > 1, "the interface list failed");
            Ok(Vec::new())
        };
        let bind = || UdpSocket::bind(("127.0.0.1", 0));
        let retry = Duration::from_millis(20);
        sending::run(
            &levels,
            &reporter,
            bind,
            read,
            retry,
            Duration::from_secs(1),
        );
    });
    sender.send(universes(&[1])).expect("the thread is held");
    sender.send(universes(&[1, 2])).expect("the thread is held");
    drop(sender);
    sending.join().expect("the panic of a round is survived");
    // Only the round after the panic gets to tell, and it finds no interface
    let told: Vec<_> = std::iter::from_fn(|| reports.try_recv().ok()).collect();
    assert_eq!(told, [Some("no network interface".to_owned())]);
}
