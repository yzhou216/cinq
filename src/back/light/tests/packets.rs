// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use ::sacn::packet::{AcnRootLayerProtocol, E131RootLayerData};
use uuid::Uuid;

use super::super::{artnet, sacn};

// Port-Address follows the 8-byte ID, opcode, protocol version, sequence,
// and physical port of an ArtDmx packet
fn port_address(packet: &[u8]) -> u16 {
    u16::from_le_bytes([packet[14], packet[15]])
}

#[test]
fn universes_go_out_as_the_port_address_before_them_as_consoles_send_them() {
    let channels = [0; 512];
    let address = |universe| artnet::packet(universe, &channels).map(|p| port_address(&p));
    assert_eq!(address(1), Some(0));
    assert_eq!(address(17), Some(16));
    assert_eq!(address(0), None);
}

#[test]
fn sacn_data_packet_holds_its_universe_levels_and_the_lengths_of_its_layers() {
    let channels = std::array::from_fn(|i| i as u8);
    let packet = sacn::packet(Uuid::from_bytes([7; 16]), 300, 9, &channels, false);
    let word = |at: usize| u16::from_be_bytes([packet[at], packet[at + 1]]);
    assert_eq!(packet.len(), 638);
    assert_eq!(&packet[4..16], b"ASC-E1.17\0\0\0");
    assert_eq!(
        [word(16), word(38), word(115)],
        [0x7000 | 622, 0x7000 | 600, 0x7000 | 523]
    );
    assert_eq!(&packet[44..48], b"cinq");
    assert_eq!([packet[108], packet[111]], [100, 9]);
    assert_eq!([word(113), word(123)], [300, 513]);
    assert_eq!(&packet[125..129], [0, 0, 1, 2]);
    assert_eq!(
        sacn::group(300).map(|group| group.to_string()).as_deref(),
        Some("239.255.1.44:5568")
    );
}

#[test]
fn universes_are_listed_for_discovery_on_pages_of_512() {
    let universes: Vec<u16> = (1..=600).collect();
    let pages = sacn::discovery(Uuid::nil(), &universes);
    let listed: Vec<(u8, u8, Vec<u16>)> = pages
        .iter()
        .map(
            |page| match AcnRootLayerProtocol::parse(page).unwrap().pdu.data {
                E131RootLayerData::UniverseDiscoveryPacket(framing) => (
                    framing.data.page,
                    framing.data.last_page,
                    framing.data.universes.into_owned(),
                ),
                other => panic!("{other:?} is not universe discovery"),
            },
        )
        .collect();
    assert_eq!(
        listed,
        [
            (0, 1, universes[..512].to_vec()),
            (1, 1, universes[512..].to_vec())
        ]
    );
    assert_eq!(
        sacn::group(sacn::DISCOVERY)
            .map(|group| group.to_string())
            .as_deref(),
        Some("239.255.250.214:5568")
    );
}

#[test]
fn terminated_packet_sets_the_terminated_option_of_its_framing_layer() {
    let framing = |terminated| {
        let packet = sacn::packet(Uuid::nil(), 1, 0, &[0; 512], terminated);
        match AcnRootLayerProtocol::parse(&packet).unwrap().pdu.data {
            E131RootLayerData::DataPacket(framing) => framing.stream_terminated,
            other => panic!("{other:?} is not a data packet"),
        }
    };
    assert!(framing(true));
    assert!(!framing(false));
}

#[test]
fn art_net_packet_lays_out_its_header_and_the_highest_universe_as_its_last_port_address() {
    let packet = artnet::packet(1, &[9; 512]).expect("universe 1 has a Port-Address");
    assert_eq!(&packet[..8], b"Art-Net\0");
    // Opcode of ArtDmx goes out low byte first, the protocol version and the
    // length high byte first
    assert_eq!(&packet[8..10], [0x00, 0x50]);
    assert_eq!(&packet[10..12], [0, 14]);
    assert_eq!(&packet[16..18], [0x02, 0x00]);
    assert_eq!((packet.len(), &packet[18..]), (530, [9; 512].as_slice()));
    let last = artnet::packet(32_768, &[0; 512]).expect("the Port-Address fits");
    assert_eq!(port_address(&last), 32_767);
    assert_eq!(artnet::packet(32_769, &[0; 512]), None);
}

#[test]
fn sacn_groups_of_the_first_and_the_last_universe_follow_the_universe_in_their_last_two_bytes() {
    let group = |universe| sacn::group(universe).map(|group| group.to_string());
    assert_eq!(group(1).as_deref(), Some("239.255.0.1:5568"));
    assert_eq!(group(32_768).as_deref(), Some("239.255.128.0:5568"));
    assert_eq!(group(0), None);
}

#[test]
fn sacn_packet_of_the_last_universe_names_it_and_carries_the_terminated_option_only_when_asked() {
    let packet = sacn::packet(Uuid::nil(), 32_768, 255, &[0; 512], false);
    let word = |at: usize| u16::from_be_bytes([packet[at], packet[at + 1]]);
    assert_eq!((word(113), packet[111]), (32_768, 255));
    // Options byte of the framing layer, whose bit 6 is the terminated option
    assert_eq!(packet[112] & 0x40, 0);
    let ended = sacn::packet(Uuid::nil(), 1, 0, &[0; 512], true);
    assert_eq!(ended[112] & 0x40, 0x40);
}
