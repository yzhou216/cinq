// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Channels of a sound file, which its header tells
//!
//! kira decodes mono and stereo sound alone.  Given more channels, its
//! decoder fails on every chunk and its thread asks for the chunk again
//! without end, so that it spins a core for good, even once the sound is let
//! go.  The sound has to be refused before kira sees it, and kira does not
//! tell the channels of a file, so the header is read here for the formats
//! that carry more than two: WAV, FLAC, Ogg Vorbis and Ogg FLAC, and the PCM or
//! AAC of MP4 and QuickTime files.  MP3 holds two at most.

pub(super) mod mp4;
mod ogg;

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    iter,
    path::Path,
};

/// Bytes of the start of a file that hold the header that names the channels,
/// as they do unless chunks of other kinds of an unusual size come before it
const HEAD: u64 = 64 * 1024;

/// Returns the channels that the header of the sound file at `path` names, or
/// none for a file of another format or whose header does not hold them
pub(super) fn of(path: &Path) -> io::Result<Option<u16>> {
    let mut file = File::open(path)?;
    let head = read_head(&mut file)?;
    // A tag of ID3 may lead a FLAC file, and may be larger than the head
    let head = match id3_length(&head) {
        Some(tag) => {
            file.seek(SeekFrom::Start(tag))?;
            read_head(&mut file)?
        }
        None => head,
    };
    match wav_channels(&head)
        .or_else(|| flac_channels(&head))
        .or_else(|| ogg::channels(&head))
    {
        Some(channels) => Ok(Some(channels)),
        // The box that describes the tracks may lie anywhere in the file
        None if head.get(4..8) == Some(b"ftyp".as_slice()) => mp4::channels(&mut file),
        None => Ok(None),
    }
}

fn read_head(file: &mut File) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    file.take(HEAD).read_to_end(&mut head)?;
    Ok(head)
}

/// Returns the bytes of a tag of ID3 at the start of `head`, with its header,
/// where one leads
fn id3_length(head: &[u8]) -> Option<u64> {
    let size = head.strip_prefix(b"ID3")?.get(3..7)?;
    // Four bytes of seven bits each, which count what follows the header
    Some(
        size.iter()
            .fold(0_u64, |length, byte| (length << 7) | u64::from(byte & 0x7f))
            + 10,
    )
}

/// Returns the channels that the format chunk of a WAV file at the start of
/// `head` names
fn wav_channels(head: &[u8]) -> Option<u16> {
    let chunks = head
        .strip_prefix(b"RIFF")?
        .get(4..)?
        .strip_prefix(b"WAVE")?;
    iter::successors(Some(chunks), |chunk| {
        let size = u32::from_le_bytes(chunk.get(4..8)?.try_into().ok()?) as usize;
        // Chunks hold an even number of bytes, and a size says how many
        // before the byte that pads an odd one
        chunk.get(size.saturating_add(8 + size % 2)..)
    })
    .find(|chunk| chunk.starts_with(b"fmt "))
    .and_then(|chunk| Some(u16::from_le_bytes(chunk.get(10..12)?.try_into().ok()?)))
}

/// Returns the channels that the stream information of a FLAC file at the
/// start of `head` names, which is the first block of metadata
fn flac_channels(head: &[u8]) -> Option<u16> {
    let block = head.strip_prefix(b"fLaC")?;
    // The type of a block is the low seven bits of its first byte, and the
    // channels less one are three bits after the 10 bytes of sizes and the
    // 20 bits of the rate
    block.first().filter(|kind| *kind % 128 == 0)?;
    Some(u16::from((block.get(4 + 12)? >> 1) & 7) + 1)
}
