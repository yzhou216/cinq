// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{channels::named, saved};
use crate::back::audio::probe;

/// Returns an Ogg page of `kind` that holds `packet` in one segment
fn page(kind: u8, packet: &[u8]) -> Vec<u8> {
    [
        b"OggS".as_slice(),
        &[0, kind],
        &[0; 20],
        &[
            1,
            u8::try_from(packet.len()).expect("the packet fits a segment"),
        ],
        packet,
    ]
    .concat()
}

fn vorbis(channels: u8) -> Vec<u8> {
    [b"\x01vorbis".as_slice(), &[0; 4], &[channels], &[0; 18]].concat()
}

fn ogg_flac(channels: u8) -> Vec<u8> {
    // Version 1.0, one header, the marker, and a block of type 0 whose 34
    // bytes name the channels less one in the three bits after 12 bytes
    let info = [vec![0; 12], vec![(channels - 1) << 1], vec![0; 21]].concat();
    [
        b"\x7fFLAC\x01\x00\x00\x01fLaC".as_slice(),
        &[0x80, 0, 0, 34],
        &info,
    ]
    .concat()
}

/// Returns a box of `kind` that holds `content`
fn boxed(kind: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let size = u32::try_from(content.len() + 8).expect("the box fits");
    [size.to_be_bytes().as_slice(), kind, content].concat()
}

/// Returns a description of sound in the layout that holds the channels in two
/// bytes, or in four after other fields where QuickTime sets version 2
fn sound(version: u16, channels: u16) -> Vec<u8> {
    let content = match version {
        2 => [
            vec![0; 8],
            2_u16.to_be_bytes().to_vec(),
            vec![0; 30],
            u32::from(channels).to_be_bytes().to_vec(),
            vec![0; 8],
        ],
        _ => [
            vec![0; 8],
            version.to_be_bytes().to_vec(),
            vec![0; 6],
            channels.to_be_bytes().to_vec(),
            vec![0; 10],
        ],
    }
    .concat();
    boxed(b"sowt", &content)
}

/// Returns a track of `handler` whose table of descriptions holds `entry`
fn track(handler: &[u8; 4], entry: &[u8]) -> Vec<u8> {
    let hdlr = boxed(b"hdlr", &[&[0_u8; 8][..], handler, &[0; 12]].concat());
    let stsd = boxed(
        b"stsd",
        &[&[0_u8; 4][..], &1_u32.to_be_bytes(), entry].concat(),
    );
    let minf = boxed(b"minf", &boxed(b"stbl", &stsd));
    boxed(b"trak", &boxed(b"mdia", &[hdlr, minf].concat()))
}

/// Returns a file of QuickTime whose movie box follows `sound` bytes of sound
fn movie(sound: usize, tracks: &[Vec<u8>]) -> Vec<u8> {
    [
        boxed(b"ftyp", b"qt  \0\0\0\0"),
        boxed(b"mdat", &vec![0; sound]),
        boxed(b"moov", &tracks.concat()),
    ]
    .concat()
}

#[test]
fn ogg_flac_names_its_channels() {
    (1..=8).for_each(|count| {
        assert_eq!(named(&page(2, &ogg_flac(count))), Some(u16::from(count)));
    });
}

#[test]
fn first_audio_stream_is_read_past_a_video_stream() {
    let theora = page(2, b"\x80theora\x03\x02\x01");
    let both = |audio: Vec<u8>| [theora.clone(), page(2, &audio)].concat();
    assert_eq!(named(&both(vorbis(6))), Some(6));
    assert_eq!(named(&both(ogg_flac(4))), Some(4));
    assert_eq!(named(&theora), None);
    // Only the pages that begin streams are looked at, and the first of two
    // audio streams is the one that plays
    let late = [theora.clone(), page(0, &vorbis(6))].concat();
    assert_eq!(named(&late), None);
    let two = [both(vorbis(2)), page(2, &vorbis(6))].concat();
    assert_eq!(named(&two), Some(2));
}

#[test]
fn movie_box_after_the_sound_names_the_channels_of_the_audio_track() {
    let video = track(b"vide", &boxed(b"avc1", &[0; 40]));
    (1..=8).for_each(|count| {
        let file = |entry: Vec<u8>| movie(70_000, &[video.clone(), track(b"soun", &entry)]);
        assert_eq!(named(&file(sound(0, count))), Some(count), "version 0");
        assert_eq!(named(&file(sound(1, count))), Some(count), "version 1");
        assert_eq!(named(&file(sound(2, count))), Some(count), "version 2");
    });
    assert_eq!(named(&movie(0, &[video])), None);
    assert_eq!(named(&movie(0, &[])), None);
}

#[test]
fn damaged_files_name_no_channels_and_do_not_panic() {
    let whole = movie(100, &[track(b"soun", &sound(0, 6))]);
    // Every cut of a file, and boxes of sizes that cannot be
    let cuts = (0..whole.len()).map(|end| whole[..end].to_vec());
    let sizes = [
        [&[0, 0, 0, 7][..], b"ftypmoov"].concat(),
        [&[0, 0, 0, 1][..], b"ftypmoov", &[0; 4]].concat(),
        [&[0, 0, 0, 1][..], b"ftypmoov", &[0xff; 8]].concat(),
        [&[0, 0, 0, 0][..], b"ftyp", &[0; 20]].concat(),
        [boxed(b"ftyp", b"qt  "), vec![0xff; 4], b"moov".to_vec()].concat(),
        [boxed(b"ftyp", b"qt  "), boxed(b"moov", &[0xff; 64])].concat(),
    ];
    cuts.chain(sizes).for_each(|bytes| {
        let found = named(&bytes);
        assert!(found.is_none() || bytes.len() == whole.len(), "{bytes:?}");
    });
}

#[test]
fn ogg_flac_and_movies_of_more_than_two_channels_are_refused_as_kira_would_spin_on_them() {
    let words = "holds more than two channels";
    [3, 4, 6, 8].into_iter().for_each(|count| {
        let refused = |name: &str, bytes: Vec<u8>| {
            let (_directory, path) = saved(name, &bytes);
            probe(&path).expect_err("the file cannot be played")
        };
        let audio = track(b"soun", &sound(0, u16::from(count)));
        assert_eq!(refused("a.oga", page(2, &ogg_flac(count))), words);
        assert_eq!(refused("a.mov", movie(100, &[audio])), words);
        let video = [page(2, b"\x80theora"), page(2, &vorbis(count))].concat();
        assert_eq!(refused("a.ogv", video), words);
    });
}
