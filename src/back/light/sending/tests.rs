// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the loop of the light thread, whose packets go to sockets of the
//! loopback address that the tests hold, as a console's would

use std::{
    array, iter,
    net::{Ipv4Addr, UdpSocket},
    sync::mpsc,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use ::sacn::packet::{AcnRootLayerProtocol, E131RootLayerData};
use iced::futures::channel::mpsc::{self as reporting, UnboundedReceiver};

use super::run;
use crate::back::light::{Interface, Universe, Universes, binding};

/// Time that a test gives the thread before it fails instead of hanging
const LIMIT: Duration = Duration::from_secs(10);

/// Quiet time that no test waits for, so that only changes cause rounds
const LONG: Duration = Duration::from_secs(60);

/// What the sACN socket heard
#[derive(Debug, PartialEq)]
enum Heard {
    Data(Data),
    Universes(Vec<u16>),
}

#[derive(Debug, PartialEq)]
struct Data {
    universe: u16,
    sequence: u8,
    terminated: bool,
    levels: Vec<u8>,
}

/// Sockets that stand for the nodes of the network, which the thread reaches
/// through the loopback interface
struct Console {
    artnet: UdpSocket,
    sacn: UdpSocket,
}

impl Console {
    fn open() -> Self {
        let socket = || {
            let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            socket.set_read_timeout(Some(LIMIT)).unwrap();
            socket
        };
        Self {
            artnet: socket(),
            sacn: socket(),
        }
    }

    /// Returns a list of the one interface that reaches the sockets
    fn interfaces(&self) -> impl Fn() -> Vec<Interface> + Send + 'static + use<> {
        let port = |socket: &UdpSocket| socket.local_addr().unwrap().port();
        let (artnet_port, sacn_port) = (port(&self.artnet), port(&self.sacn));
        move || {
            vec![Interface {
                address: Ipv4Addr::LOCALHOST,
                broadcast: None,
                loopback: true,
                artnet_port,
                sacn_port,
            }]
        }
    }

    /// Waits for the next sACN packet, which fails the test after the limit
    fn heard(&self) -> Heard {
        let datagram = datagram(&self.sacn);
        match AcnRootLayerProtocol::parse(&datagram).unwrap().pdu.data {
            E131RootLayerData::DataPacket(framing) => Heard::Data(Data {
                universe: framing.universe,
                sequence: framing.sequence_number,
                terminated: framing.stream_terminated,
                // Start code comes first
                levels: framing.data.property_values[1..].to_vec(),
            }),
            E131RootLayerData::UniverseDiscoveryPacket(framing) => {
                Heard::Universes(framing.data.universes.into_owned())
            }
            other => panic!("{other:?} is not sent"),
        }
    }

    /// Waits for the next sACN packet of levels, past any list of universes
    fn data(&self) -> Data {
        iter::repeat_with(|| self.heard())
            .find_map(|heard| match heard {
                Heard::Data(data) => Some(data),
                Heard::Universes(_) => None,
            })
            .expect("endless")
    }

    /// Waits for the next Art-Net packet and returns its Port-Address and
    /// levels
    fn artnet(&self) -> (u16, Vec<u8>) {
        let packet = datagram(&self.artnet);
        // Port-Address follows the 8-byte ID, opcode, protocol version,
        // sequence, and physical port, and the levels follow its length
        (
            u16::from_le_bytes([packet[14], packet[15]]),
            packet[18..].to_vec(),
        )
    }
}

fn datagram(socket: &UdpSocket) -> Vec<u8> {
    let mut buffer = [0; 1024];
    let length = socket.recv(&mut buffer).expect("a packet before the limit");
    buffer[..length].to_vec()
}

/// The thread under test, with the channels around it
struct Running {
    levels: mpsc::Sender<Universes>,
    reports: UnboundedReceiver<Option<String>>,
    thread: JoinHandle<()>,
}

impl Running {
    fn start(list: impl Fn() -> Vec<Interface> + Send + 'static, refresh: Duration) -> Self {
        let (levels, received) = mpsc::channel();
        let (reporter, reports) = reporting::unbounded();
        Self {
            levels,
            reports,
            thread: thread::spawn(move || {
                run(
                    &received,
                    &reporter,
                    binding::open,
                    list,
                    binding::RETRY,
                    refresh,
                )
            }),
        }
    }

    fn send(&self, universes: &[(u16, Universe)]) {
        self.levels
            .send(universes.iter().copied().collect())
            .expect("the thread is running");
    }

    /// Waits for the next report, which fails the test after the limit
    fn report(&mut self) -> Option<String> {
        let start = Instant::now();
        iter::repeat_with(|| self.reports.try_recv().ok())
            .find_map(|report| {
                assert!(start.elapsed() < LIMIT, "no report before the limit");
                if report.is_none() {
                    thread::sleep(Duration::from_millis(1));
                }
                report
            })
            .expect("endless")
    }

    /// Drops the sender, waits for the thread to return, which fails the test
    /// after the limit, and returns the reports that it made at the end
    fn ended(self) -> Vec<Option<String>> {
        drop(self.levels);
        let start = Instant::now();
        while !self.thread.is_finished() {
            assert!(start.elapsed() < LIMIT, "the thread runs on");
            thread::sleep(Duration::from_millis(1));
        }
        self.thread.join().expect("the thread does not panic");
        let mut reports = self.reports;
        iter::from_fn(|| reports.try_recv().ok()).collect()
    }
}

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
    let mut running = Running::start(Vec::new, LONG);
    running.send(&[(1, levels())]);
    let problem = Some("no network interface".to_owned());
    assert_eq!(running.report(), problem);
    // The thread takes this change before it sees the sender dropped
    running.send(&[(1, [9; 512])]);
    assert!(running.ended().is_empty(), "the problem is told once");
}

#[test]
fn thread_ends_when_the_sender_is_dropped_idle_or_sending() {
    Running::start(Vec::new, LONG).ended();
    let console = Console::open();
    let running = Running::start(console.interfaces(), LONG);
    running.send(&[(1, levels())]);
    console.data();
    running.ended();
}
