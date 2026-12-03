// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the tables and the description of a track give the decoder: the times
//! of its samples and its parameter sets

use std::{iter, num::NonZeroU32};

use mp4_atom::{Avcc, Stbl};

use super::timing::{Sample, timeline};
use crate::back::edit::Cut;

/// Returns the `count` samples of the track that `stbl` describes, with the
/// seconds that the picture lasts.  The tables hold runs of equal values for
/// the time each sample takes to decode and its offset from there to the
/// time it shows, and list the samples that decoding can start at.  A `cut`
/// makes the picture start and end as the edit list of the track says.
pub(super) fn timed(
    stbl: &Stbl,
    count: usize,
    timescale: NonZeroU32,
    cut: Option<Cut>,
) -> (Vec<Sample>, f64) {
    let deltas = stbl
        .stts
        .entries
        .iter()
        .flat_map(|entry| iter::repeat_n(entry.sample_delta, entry.sample_count as usize))
        .take(count);
    let offsets = stbl
        .ctts
        .iter()
        .flat_map(|ctts| &ctts.entries)
        .flat_map(|entry| iter::repeat_n(signed(entry.sample_offset), entry.sample_count as usize));
    let syncs = stbl.stss.as_ref().map(|stss| stss.entries.as_slice());
    timeline(deltas, offsets, syncs, timescale, cut)
}

/// Returns the sequence and picture parameter sets of `avc`, each after its
/// length in [`super::PARAMETER_LENGTH`] bytes
pub(super) fn parameters(avc: &Avcc) -> Vec<u8> {
    avc.sequence_parameter_sets
        .iter()
        .chain(&avc.picture_parameter_sets)
        // avcC counts the bytes of each set in two bytes, so that the length
        // always fits
        .filter_map(|set| Some((u32::try_from(set.len()).ok()?, set)))
        .flat_map(|(length, set)| length.to_be_bytes().into_iter().chain(set.iter().copied()))
        .collect()
}

/// Returns the offset of a sample, which both versions of the box hold in 32
/// bits that mp4-atom widens, as a signed number.  Version 0 holds a time
/// before the picture shows as a number that wrapped, which encoders write.
fn signed(offset: i64) -> i32 {
    i32::try_from(offset)
        .or_else(|_| u32::try_from(offset).map(u32::cast_signed))
        .unwrap_or_default()
}
