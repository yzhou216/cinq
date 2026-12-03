// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use mp4_atom::{
    Decode, Edts, Elst, ElstEntry, Encode, FixedPoint, Matrix, Mdhd, Mdia, Moov, Mvex, Stbl, Stts,
    SttsEntry, Tkhd, Trak, Trex,
};

use super::{
    boxes::{narrow, retracked, revised, reworked},
    damaged::bytes,
    movie::saved,
};
use crate::back::video::{
    decoder::Turn,
    track::{Track, probe},
};

/// Probes the video that `bytes` make, and returns how many seconds it plays
fn plays(bytes: &[u8]) -> Result<f32, String> {
    let (_directory, path) = saved(bytes);
    probe(&path).map(|(seconds, _)| seconds)
}

/// Returns the test video, which plays five pictures of 20 units in 600 a
/// second, with an edit list of `entries`, whose durations count the 1000
/// units a second of the movie
fn edited(entries: &[(u64, Option<u64>)]) -> Vec<u8> {
    let entries = entries
        .iter()
        .map(|&(segment_duration, media_time)| ElstEntry {
            segment_duration,
            media_time,
            media_rate: FixedPoint::from(1_i16),
        });
    let elst = Elst {
        entries: entries.collect(),
    };
    retracked(&bytes(), &|trak| Trak {
        edts: Some(Edts {
            elst: Some(elst.clone()),
        }),
        ..trak
    })
}

/// Returns the test video with a second track of the same picture whose
/// identity is higher, which turns its picture by a quarter, and with the
/// first track disabled
fn with_enabled_track_after_a_disabled_one() -> Vec<u8> {
    let quarter = Matrix {
        a: 0,
        b: 1 << 16,
        u: 0,
        c: -(1 << 16),
        d: 0,
        v: 0,
        x: 0,
        y: 0,
        w: 1 << 30,
    };
    reworked(&bytes(), &[b"moov"], &|body| {
        let boxed = narrow(&(*b"moov", body));
        let moov = Moov::decode(&mut boxed.as_slice()).expect("the movie decodes");
        let first = moov.trak[0].clone();
        let second = Trak {
            tkhd: Tkhd {
                track_id: first.tkhd.track_id + 1,
                matrix: quarter.clone(),
                ..first.tkhd.clone()
            },
            ..first.clone()
        };
        let first = Trak {
            tkhd: Tkhd {
                enabled: false,
                ..first.tkhd
            },
            ..first
        };
        let mut encoded = Vec::new();
        Moov {
            trak: vec![first, second],
            ..moov
        }
        .encode(&mut encoded)
        .expect("the movie encodes");
        encoded[8..].to_vec()
    })
}

#[test]
fn video_whose_pictures_all_last_no_time_is_refused() {
    let still = revised(&bytes(), &|stbl| Stbl {
        stts: Stts {
            entries: vec![SttsEntry {
                sample_count: 5,
                sample_delta: 0,
            }],
        },
        ..stbl
    });
    assert_eq!(plays(&still), Err("holds no H.264 video".to_owned()));
}

#[test]
fn video_whose_timescale_is_zero_is_refused() {
    // The five pictures last 100 units, which a timescale of one would make
    // 100 seconds, for a video that no timescale makes longer than a second
    let zero = retracked(&bytes(), &|trak| Trak {
        mdia: Mdia {
            mdhd: Mdhd {
                timescale: 0,
                ..trak.mdia.mdhd
            },
            ..trak.mdia
        },
        ..trak
    });
    assert!(plays(&zero).is_err(), "{:?}", plays(&zero));
}

#[test]
fn video_whose_edit_list_cuts_its_start_and_end_plays_what_is_left() {
    // Two of the five pictures cut from the start, one from the end, which
    // leaves three of 20 units, or a tenth of a second, as 100 units of
    // the movie
    let seconds = plays(&edited(&[(100, Some(40))])).expect("the video plays");
    assert!((seconds - 0.1).abs() < 1e-3, "{seconds}");
}

#[test]
fn video_whose_edit_list_cuts_its_start_shows_the_first_picture_that_is_left_first() {
    let (_directory, path) = saved(&edited(&[(100, Some(40))]));
    let track = Track::open(&path).expect("the video plays");
    // The two pictures before the cut show before the start of the video
    let units: Vec<i64> = track
        .samples
        .iter()
        .map(|sample| (sample.shows * 600.0).round() as i64)
        .collect();
    assert_eq!(units, [-40, -20, 0, 20, 40]);
    // Decoding starts at the one sync sample, whatever shows before the start
    let part = track.span(0.0, 0.1).expect("the part has pictures");
    assert_eq!((part.from, part.to, part.shows), (0, 4, 0.0));
}

#[test]
fn video_whose_edit_list_is_of_several_edits_plays_whole() {
    let seconds = plays(&edited(&[(50, Some(0)), (50, Some(60))])).expect("the video plays");
    assert!((seconds - 1.0 / 6.0).abs() < 1e-3, "{seconds}");
}

#[test]
#[ignore = "an empty edit that delays the start is not read, as no sound could follow it"]
fn video_whose_edit_list_starts_with_an_empty_edit_plays_late() {
    // A second of nothing, then the five pictures of a sixth of a second
    let seconds = plays(&edited(&[(1000, None), (167, Some(0))])).expect("the video plays");
    assert!((seconds - 1.167).abs() < 1e-3, "{seconds}");
}

#[test]
fn enabled_track_plays_in_place_of_a_disabled_one_that_comes_first() {
    let (_directory, path) = saved(&with_enabled_track_after_a_disabled_one());
    let track = Track::open(&path).expect("the video plays");
    assert_eq!(track.turn, Turn::Quarter);
}

#[test]
fn fragmented_file_is_said_to_be_unsupported() {
    // The tables of the track are empty, and a moof box after the movie
    // holds the samples, as a fragmented file lays them out
    let emptied = revised(&bytes(), &|stbl| Stbl {
        stsd: stbl.stsd,
        ..Stbl::default()
    });
    let moof = narrow(&(*b"moof", Vec::new()));
    let fragmented = [
        reworked(&emptied, &[b"moov"], &|body| {
            let boxed = narrow(&(*b"moov", body));
            let moov = Moov::decode(&mut boxed.as_slice()).expect("the movie decodes");
            let mut encoded = Vec::new();
            Moov {
                mvex: Some(Mvex {
                    mehd: None,
                    trex: vec![Trex {
                        track_id: 1,
                        default_sample_description_index: 1,
                        ..Trex::default()
                    }],
                }),
                ..moov
            }
            .encode(&mut encoded)
            .expect("the movie encodes");
            encoded[8..].to_vec()
        }),
        moof,
    ]
    .concat();
    let Err(reason) = plays(&fragmented) else {
        panic!("a fragmented file plays");
    };
    assert_eq!(
        reason,
        "is a fragmented MP4 file, which cinq does not support"
    );
}
