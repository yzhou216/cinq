// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! When the samples of a track show, and which samples decoding a part of
//! the picture reads
//!
//! In a closed group of pictures, which most encoders make, every picture
//! of the group shows no sooner than the sync sample that starts it.  In an
//! open one, the pictures that decode after its sync sample can show before
//! it, and refer to the group before it, so that decoding them has to start
//! at an earlier sync sample.

use std::{collections::BTreeSet, iter, num::NonZeroU32};

use crate::back::edit::{Cut, seconds};

#[derive(Debug, PartialEq)]
pub(in crate::back::video) struct Sample {
    /// Seconds into the picture at which the sample shows
    pub(in crate::back::video) shows: f64,
    /// Whether decoding can start at the sample
    pub(in crate::back::video) sync: bool,
}

/// Returns the samples of a track in the order of decoding, each with the
/// time at which it shows, counted in seconds from the first picture to
/// show, along with the time at which the picture ends.  Each sample takes
/// the time of its `deltas` to decode and shows its `offsets` after it
/// decodes, which are none past the end of the offsets, in units of which
/// `timescale` make a second.  Decoding can start at the samples whose
/// numbers, counted from one, `syncs` lists, or at every sample without the
/// list.  A `cut` of the track makes the picture start and end where it
/// does, so that pictures that it cuts from the start show before zero.
pub(super) fn timeline(
    deltas: impl Iterator<Item = u32>,
    offsets: impl Iterator<Item = i32>,
    syncs: Option<&[u32]>,
    timescale: NonZeroU32,
    cut: Option<Cut>,
) -> (Vec<Sample>, f64) {
    let shown = shown_times(deltas, offsets);
    let shown_first = shown.iter().map(|&(shows, _)| shows).min().unwrap_or(0);
    let shown_end = shown.iter().map(|&(_, ends)| ends).max().unwrap_or(0);
    let first = cut.map_or(shown_first, |cut| {
        i64::try_from(cut.start).unwrap_or(i64::MAX)
    });
    let end = cut.map_or(shown_end, |cut| {
        shown_end.min(first.saturating_add(i64::try_from(cut.length).unwrap_or(i64::MAX)))
    });
    let at = |time: i64| seconds(time.saturating_sub(first), timescale);
    // A crafted file can list the sync samples out of order, which a binary
    // search would lose
    let syncs: Option<BTreeSet<u32>> = syncs.map(|syncs| syncs.iter().copied().collect());
    let sync = |number: u32| syncs.as_ref().is_none_or(|syncs| syncs.contains(&number));
    let samples = shown
        .iter()
        .zip(1..)
        .map(|(&(shows, _), number)| Sample {
            shows: at(shows),
            sync: sync(number),
        })
        .collect();
    (samples, at(end))
}

/// Returns the time at which each sample shows and then stops showing, in
/// units of the timescale, where each sample takes the time of its delta to
/// decode and shows its offset after it decodes
fn shown_times(
    deltas: impl Iterator<Item = u32>,
    offsets: impl Iterator<Item = i32>,
) -> Vec<(i64, i64)> {
    deltas
        .scan(0_i64, |decoded, delta| {
            let at = *decoded;
            *decoded += i64::from(delta);
            Some((at, i64::from(delta)))
        })
        .zip(offsets.chain(iter::repeat(0)))
        .map(|((decoded, delta), offset)| {
            let shows = decoded + i64::from(offset);
            (shows, shows + delta)
        })
        .collect()
}

/// Samples that decoding a part of the picture reads
#[derive(Debug, PartialEq)]
pub(in crate::back::video) struct Span {
    /// Index in the order of decoding of the sample at which decoding starts
    pub(in crate::back::video) from: usize,
    /// Index of the last sample that shows within the part
    pub(in crate::back::video) to: usize,
    /// Seconds at which the first picture of the part shows
    pub(in crate::back::video) shows: f64,
}

/// Returns the samples that decoding the picture from `start` to `end`
/// seconds reads, by their indices in the order of decoding: from the last
/// sync sample before the picture that shows at `start` that shows no later
/// than that picture, which decoding has to start at, to the last sample
/// that shows before `end`.  The span holds the time at which the
/// picture that shows at `start` shows, which is the first of the part, as well.
pub(super) fn span(samples: &[Sample], start: f64, end: f64) -> Option<Span> {
    let by_time = |a: &(usize, &Sample), b: &(usize, &Sample)| a.1.shows.total_cmp(&b.1.shows);
    let indexed = || samples.iter().enumerate();
    let (first, shown) = indexed()
        .filter(|(_, sample)| sample.shows <= start)
        .max_by(by_time)
        .or_else(|| indexed().min_by(by_time))?;
    let from = samples[..=first]
        .iter()
        .rposition(|sample| sample.sync && sample.shows <= shown.shows)
        .unwrap_or(0);
    let to = samples
        .iter()
        .rposition(|sample| sample.shows < end)
        .unwrap_or(first);
    Some(Span {
        from,
        to: to.max(first),
        shows: shown.shows,
    })
}
