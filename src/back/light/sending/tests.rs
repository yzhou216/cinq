// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod console;
mod ending;
mod running;

use std::{array, iter, time::Duration};

use console::{Console, Data, Heard};
use running::Running;

use crate::back::light::Universe;

/// Time that a test gives the thread before it fails instead of hanging
const LIMIT: Duration = Duration::from_secs(10);

/// Quiet time that no test waits for, so that only changes cause rounds
const LONG: Duration = Duration::from_secs(60);

/// Levels that tell their channels apart, the first of them full
fn levels() -> Universe {
    array::from_fn(|channel| 255_u8.wrapping_sub(channel as u8))
}

fn data(universe: u16, sequence: u8, terminated: bool, levels: &Universe) -> Data {
    Data {
        universe,
        sequence,
        terminated,
        levels: levels.to_vec(),
    }
}

#[test]
fn levels_go_out_as_art_net_and_sacn_followed_by_the_list_of_universes() {
    let console = Console::open();
    let running = Running::start(console.interfaces(), LONG);
    running.send(&[(1, levels())]);
    assert_eq!(console.heard(), Heard::Data(data(1, 0, false, &levels())));
    assert_eq!(console.heard(), Heard::Universes(vec![1]));
    assert_eq!(console.artnet(), (0, levels().to_vec()));
    assert!(
        running.ended().is_empty(),
        "light that gets out tells nothing"
    );
}

#[test]
fn unchanged_levels_go_out_again_and_the_sequence_wraps_from_255_to_0() {
    let console = Console::open();
    let running = Running::start(console.interfaces(), Duration::from_millis(2));
    running.send(&[(1, levels())]);
    let heard: Vec<Data> = iter::repeat_with(|| console.data()).take(260).collect();
    let wanted: Vec<Data> = (0..=u8::MAX)
        .cycle()
        .take(260)
        .map(|sequence| data(1, sequence, false, &levels()))
        .collect();
    assert_eq!(heard, wanted);
    // Art-Net goes out in the same rounds
    assert_eq!(console.artnet(), (0, levels().to_vec()));
    running.ended();
}

#[test]
fn universe_that_leaves_goes_out_as_zeros_then_as_a_terminated_stream_then_stops() {
    let console = Console::open();
    let running = Running::start(console.interfaces(), LONG);
    running.send(&[(1, levels())]);
    assert_eq!(console.data(), data(1, 0, false, &levels()));
    running.send(&[]);
    let zeros = [0; 512];
    let ending: Vec<Data> = iter::repeat_with(|| console.data()).take(6).collect();
    let wanted: Vec<Data> = [false, false, false, true, true, true]
        .into_iter()
        .zip(1..)
        .map(|(terminated, sequence)| data(1, sequence, terminated, &zeros))
        .collect();
    assert_eq!(ending, wanted);
    // Art-Net has no end to say, so its zeros follow the levels
    assert_eq!(console.artnet(), (0, levels().to_vec()));
    (0..6).for_each(|_| assert_eq!(console.artnet(), (0, zeros.to_vec())));
    // A packet of the next universe is the next one that goes out, which
    // shows that the first has stopped
    running.send(&[(2, [7; 512])]);
    assert_eq!(console.data(), data(2, 7, false, &[7; 512]));
    assert_eq!(console.artnet(), (1, vec![7; 512]));
    running.ended();
}

#[test]
fn thread_without_an_interface_tells_that_once() {
    let mut running = Running::start(|| Ok(Vec::new()), LONG);
    running.send(&[(1, levels())]);
    let problem = Some("no network interface".to_owned());
    assert_eq!(running.report(), problem);
    // The thread takes this change before it sees the sender dropped
    running.send(&[(1, [9; 512])]);
    assert!(running.ended().is_empty(), "the problem is told once");
}

#[test]
fn thread_that_cannot_list_the_interfaces_tells_why() {
    let mut running = Running::start(|| Err(std::io::ErrorKind::PermissionDenied.into()), LONG);
    running.send(&[(1, levels())]);
    let problem = Some("cannot list the network interfaces: permission denied".to_owned());
    assert_eq!(running.report(), problem);
    running.ended();
}

#[test]
fn thread_ends_when_the_sender_is_dropped_idle_or_sending() {
    Running::start(|| Ok(Vec::new()), LONG).ended();
    let console = Console::open();
    let running = Running::start(console.interfaces(), LONG);
    running.send(&[(1, levels())]);
    console.data();
    running.ended();
}
