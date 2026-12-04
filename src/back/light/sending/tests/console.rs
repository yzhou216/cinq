// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sockets that stand for the nodes of the network, and what they hear

use std::{
    io, iter,
    net::{Ipv4Addr, UdpSocket},
};

use ::sacn::packet::{AcnRootLayerProtocol, E131RootLayerData};

use super::LIMIT;
use crate::back::light::Interface;

/// What the sACN socket heard
#[derive(Debug, PartialEq)]
pub(super) enum Heard {
    Data(Data),
    Universes(Vec<u16>),
}

#[derive(Debug, PartialEq)]
pub(super) struct Data {
    pub(super) universe: u16,
    pub(super) sequence: u8,
    pub(super) terminated: bool,
    pub(super) levels: Vec<u8>,
}

/// Sockets that stand for the nodes of the network, which the thread reaches
/// through the loopback interface
pub(super) struct Console {
    artnet: UdpSocket,
    sacn: UdpSocket,
}

impl Console {
    pub(super) fn open() -> Self {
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
    pub(super) fn interfaces(
        &self,
    ) -> impl Fn() -> io::Result<Vec<Interface>> + Send + 'static + use<> {
        let port = |socket: &UdpSocket| socket.local_addr().unwrap().port();
        let (artnet_port, sacn_port) = (port(&self.artnet), port(&self.sacn));
        move || {
            Ok(vec![Interface {
                address: Ipv4Addr::LOCALHOST,
                broadcast: None,
                loopback: true,
                artnet_port,
                sacn_port,
            }])
        }
    }

    /// Waits for the next sACN packet, which fails the test after the limit
    pub(super) fn heard(&self) -> Heard {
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
    pub(super) fn data(&self) -> Data {
        iter::repeat_with(|| self.heard())
            .find_map(|heard| match heard {
                Heard::Data(data) => Some(data),
                Heard::Universes(_) => None,
            })
            .expect("endless")
    }

    /// Waits for the next Art-Net packet and returns its Port-Address and
    /// levels
    pub(super) fn artnet(&self) -> (u16, Vec<u8>) {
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
