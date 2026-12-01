// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use mp4_atom::{Ctts, CttsEntry, Stbl};

use super::super::{
    boxes::revised,
    movie::{movie_bytes, saved},
};
use crate::back::video::track::Track;

/// Returns each sample of the video that `bytes` make, with the units of
/// time at which it shows, of which the test video holds 600 a second, and
/// whether decoding can start at it
fn timed(bytes: &[u8]) -> Vec<(i64, bool)> {
    let (_directory, path) = saved(bytes);
    let track = Track::open(&path).expect("the video plays");
    track
        .samples
        .iter()
        .map(|sample| ((sample.shows * 600.0).round() as i64, sample.sync))
        .collect()
}

#[test]
fn ctts_of_version_one_shows_samples_by_its_negative_offsets() {
    let entry = |(sample_count, sample_offset)| CttsEntry {
        sample_count,
        sample_offset,
    };
    let ctts = Ctts {
        entries: [(1, -40), (1, 20), (1, -20), (2, 0)].map(entry).to_vec(),
    };
    let bytes = revised(&movie_bytes(5, 5, &[]), &|stbl| Stbl {
        ctts: Some(ctts.clone()),
        ..stbl
    });
    // The samples decode every 20 units, so that they show 40 units before
    // and 20 after, and 20 before, and then as they decode, which counts
    // from the first picture to show
    let shown: Vec<i64> = timed(&bytes).into_iter().map(|(shows, _)| shows).collect();
    assert_eq!(shown, [0, 80, 60, 100, 120]);
}

#[test]
fn track_without_a_list_of_sync_samples_starts_decoding_at_every_sample() {
    let listed = timed(&movie_bytes(12, 4, &[]));
    assert_eq!(listed.iter().filter(|(_, sync)| *sync).count(), 3);
    let unlisted = timed(&revised(&movie_bytes(12, 4, &[]), &|stbl| Stbl {
        stss: None,
        ..stbl
    }));
    assert!(unlisted.len() == 12 && unlisted.iter().all(|(_, sync)| *sync));
}
