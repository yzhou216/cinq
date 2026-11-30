// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::saved;
use crate::back::audio::{channels, probe};

fn flac(channels: u8) -> Vec<u8> {
    // Block of type 0, the last, of 34 bytes, and in it 10 bytes of sizes,
    // then the rate of 20 bits, and the channels less one in the next three
    let info = [vec![0; 12], vec![(channels - 1) << 1], vec![0; 21]].concat();
    [b"fLaC".as_slice(), &[0x80, 0, 0, 34], &info].concat()
}

fn vorbis(channels: u8) -> Vec<u8> {
    let packet = [b"\x01vorbis".as_slice(), &[0; 4], &[channels], &[0; 18]].concat();
    // Capture pattern, 22 bytes of page header of which the type marks the
    // first page of a stream, and one segment of the packet
    [
        b"OggS".as_slice(),
        &[0, 2],
        &[0; 20],
        &[
            1,
            u8::try_from(packet.len()).expect("the packet fits a segment"),
        ],
        &packet,
    ]
    .concat()
}

/// Returns the channels that the header of the file that holds `bytes` names
pub(super) fn named(bytes: &[u8]) -> Option<u16> {
    let (_directory, path) = saved("sound", bytes);
    channels::of(&path).expect("the file reads")
}

#[test]
fn header_of_flac_or_vorbis_names_its_channels() {
    (1..=8).for_each(|count| {
        assert_eq!(named(&flac(count)), Some(u16::from(count)), "flac");
        assert_eq!(named(&vorbis(count)), Some(u16::from(count)), "vorbis");
    });
}

#[test]
fn file_of_another_format_names_no_channels() {
    assert_eq!(named(b"not a sound"), None);
    assert_eq!(named(&[]), None);
    // Ogg stream of another codec, and a FLAC file that starts with another
    // block of metadata than the stream information
    let opus = [b"OggS".as_slice(), &[0; 22], &[1, 8], b"OpusHead"].concat();
    assert_eq!(named(&opus), None);
    let comment = [b"fLaC".as_slice(), &[0x84, 0, 0, 34], &[0; 34]].concat();
    assert_eq!(named(&comment), None);
    // Headers cut off before they name the channels
    assert_eq!(named(&flac(6)[..20]), None);
    assert_eq!(named(&vorbis(6)[..30]), None);
}

#[test]
fn tag_of_id3_before_flac_is_skipped_even_past_the_head() {
    // A tag of 70000 bytes, which counts as the 7-bit groups 0, 4, 0x22, 0x70
    let tag = [
        b"ID3\x04\x00\x00".as_slice(),
        &[0, 4, 0x22, 0x70],
        &vec![0; 70_000],
    ]
    .concat();
    assert_eq!(named(&[tag, flac(6)].concat()), Some(6));
}

#[test]
fn flac_or_vorbis_of_more_than_two_channels_is_refused_as_kira_would_spin_on_it() {
    let words = "holds more than two channels";
    [3, 4, 6, 8].into_iter().for_each(|count| {
        let refused = |bytes: Vec<u8>| {
            let (_directory, path) = saved("sound", &bytes);
            probe(&path).expect_err("the file cannot be played")
        };
        assert_eq!(refused(flac(count)), words, "flac of {count}");
        assert_eq!(refused(vorbis(count)), words, "vorbis of {count}");
    });
}
