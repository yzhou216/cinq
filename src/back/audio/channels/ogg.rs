// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Channels of the first audio stream of an Ogg file, which the first page of
//! each of its streams tells

use std::iter;

/// Bit of the type of a page that marks the first page of a stream
const BEGINS: u8 = 0x02;

/// Returns the channels that the first audio stream of the Ogg file at the
/// start of `head` names, which holds Vorbis or FLAC.  The streams of a file
/// begin one after another before any other page, so that a video stream
/// may come first.
pub(super) fn channels(head: &[u8]) -> Option<u16> {
    iter::successors(page(head), |(_, _, rest)| page(rest))
        .take_while(|(kind, _, _)| kind & BEGINS != 0)
        .find_map(|(_, packet, _)| vorbis(packet).or_else(|| flac(packet)))
}

/// Returns the type, the packet, and what follows of the Ogg page at the start
/// of `data`
fn page(data: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    // After the 4 bytes of the capture pattern, 22 bytes of the page header
    // come before the count of segments, and a table of them follows it
    let page = data.strip_prefix(b"OggS")?;
    let table = page.get(23..23 + usize::from(*page.get(22)?))?;
    let body = page.get(23 + table.len()..)?;
    let length = table.iter().map(|&size| usize::from(size)).sum::<usize>();
    Some((
        *page.get(1)?,
        body.get(..length).unwrap_or(body),
        body.get(length..).unwrap_or_default(),
    ))
}

/// Returns the channels that a packet of identification of Vorbis names
fn vorbis(packet: &[u8]) -> Option<u16> {
    // After the 7 bytes that name the packet, 4 are the version of Vorbis
    packet
        .strip_prefix(b"\x01vorbis")?
        .get(4)
        .map(|&channels| u16::from(channels))
}

/// Returns the channels that the first packet of an Ogg FLAC stream names,
/// which holds the stream information as a FLAC file does
fn flac(packet: &[u8]) -> Option<u16> {
    // After the 5 bytes that name the packet, 2 are the version and 2 count
    // the headers, before the marker of FLAC and the stream information
    super::flac_channels(packet.strip_prefix(b"\x7fFLAC")?.get(4..)?)
}
