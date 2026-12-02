// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use kira::sound::streaming::StreamingSoundData;
use mp4_atom::{
    Audio, Codec, Dinf, Dref, DrefEntry, Edts, Elst, ElstEntry, Encode, FixedPoint, Ftyp, Hdlr,
    Mdat, Mdhd, Mdia, Minf, Moov, Mvhd, Smhd, Stbl, Stco, Stsc, StscEntry, Stsd, Stsz, StszSamples,
    Stts, SttsEntry, Tkhd, Trak, Url,
};

use super::saved;
use crate::back::{
    Clip,
    audio::{edit::opened, probe, sound::voice::clipped},
};

/// Frames a second of the test sound, and in its file, which holds a second
const RATE: u32 = 8000;

/// Units of time a second in the movie of the test file
const MOVIE: u32 = 1000;

/// Returns the bytes of `atom` with its header
fn encoded(atom: &impl Encode) -> Vec<u8> {
    let mut bytes = Vec::new();
    atom.encode(&mut bytes).expect("the box can be encoded");
    bytes
}

/// Returns the bytes of an MP4 file of a second of 16-bit sound, with an
/// edit list of `edits`, whose lengths count thousandths of a second
fn file(edits: &[(u64, Option<u64>, i16)]) -> Vec<u8> {
    let ftyp = encoded(&Ftyp {
        major_brand: b"isom".into(),
        minor_version: 512,
        compatible_brands: vec![b"isom".into()],
    });
    let mdat = encoded(&Mdat {
        data: vec![0; RATE as usize * 2],
    });
    let edts = (!edits.is_empty()).then(|| Edts {
        elst: Some(Elst {
            entries: edits
                .iter()
                .map(|&(segment_duration, media_time, rate)| ElstEntry {
                    segment_duration,
                    media_time,
                    media_rate: FixedPoint::from(rate),
                })
                .collect(),
        }),
    });
    let stbl = Stbl {
        stsd: Stsd {
            codecs: vec![Codec::Sowt(mp4_atom::Sowt {
                audio: Audio {
                    data_reference_index: 1,
                    channel_count: 1,
                    sample_size: 16,
                    sample_rate: FixedPoint::from(RATE as u16),
                },
                pcmc: None,
                chnl: None,
                btrt: None,
            })],
        },
        stts: Stts {
            entries: vec![SttsEntry {
                sample_count: RATE,
                sample_delta: 1,
            }],
        },
        stsc: Stsc {
            entries: vec![StscEntry {
                first_chunk: 1,
                samples_per_chunk: RATE,
                sample_description_index: 1,
            }],
        },
        stsz: Stsz {
            samples: StszSamples::Identical {
                count: RATE,
                size: 2,
            },
        },
        stco: Some(Stco {
            entries: vec![u32::try_from(ftyp.len() + 8).expect("the file is small")],
        }),
        ..Stbl::default()
    };
    let moov = encoded(&Moov {
        mvhd: Mvhd {
            timescale: MOVIE,
            duration: 1000,
            next_track_id: 2,
            ..Mvhd::default()
        },
        trak: vec![Trak {
            tkhd: Tkhd {
                track_id: 1,
                enabled: true,
                in_movie: true,
                ..Tkhd::default()
            },
            edts: edts.clone(),
            mdia: Mdia {
                mdhd: Mdhd {
                    timescale: RATE,
                    duration: u64::from(RATE),
                    language: "und".into(),
                    ..Mdhd::default()
                },
                hdlr: Hdlr {
                    handler: b"soun".into(),
                    name: String::new(),
                },
                minf: Minf {
                    smhd: Some(Smhd::default()),
                    dinf: Dinf {
                        dref: Dref {
                            entries: vec![DrefEntry::Url(Url::default())],
                        },
                    },
                    stbl: stbl.clone(),
                    ..Minf::default()
                },
            },
            ..Trak::default()
        }],
        ..Moov::default()
    });
    [ftyp, mdat, moov].concat()
}

/// Returns the first and last frame of the file that the sound made from
/// `edits` plays, and how many seconds the probe says that it lasts
fn played(edits: &[(u64, Option<u64>, i16)]) -> (Option<(usize, usize)>, f32) {
    let (_directory, path) = saved("sound.mp4", &file(edits));
    let data = opened(&path).expect("the sound opens");
    let seconds = probe(&path).expect("the sound probes").duration;
    (data.slice, seconds)
}

#[test]
fn edit_list_that_cuts_the_start_and_the_end_leaves_what_it_plays() {
    // From a quarter of a second, for half of one, in thousandths
    let (slice, seconds) = played(&[(500, Some(2000), 1)]);
    assert_eq!(slice, Some((2000, 6000)));
    assert!((seconds - 0.5).abs() < 1e-3, "{seconds}");
}

#[test]
fn edit_list_that_ends_past_the_file_plays_to_its_end() {
    let (slice, _) = played(&[(5000, Some(2000), 1)]);
    assert_eq!(slice, Some((2000, 8000)));
    let (slice, _) = played(&[(0, Some(2000), 1)]);
    assert_eq!(slice, Some((2000, 8000)));
}

#[test]
fn edit_lists_that_are_not_read_leave_the_whole_file() {
    let cases = [
        // Empty edit before the media, two edits, an edit at twice the rate,
        // one that holds a frame, one that starts past the file, and an
        // empty one alone
        vec![(1000, None, 1), (500, Some(2000), 1)],
        vec![(300, Some(0), 1), (300, Some(4000), 1)],
        vec![(500, Some(2000), 2)],
        vec![(500, Some(2000), 0)],
        vec![(500, Some(80_000), 1)],
        vec![(1000, None, 1)],
    ];
    cases.iter().for_each(|edits| {
        let (slice, seconds) = played(edits);
        assert_eq!(slice, None, "{edits:?}");
        assert!((seconds - 1.0).abs() < 1e-3, "{edits:?}: {seconds}");
    });
}

#[test]
fn file_without_an_edit_list_plays_whole() {
    let (slice, seconds) = played(&[]);
    assert_eq!(slice, None);
    assert!((seconds - 1.0).abs() < 1e-3, "{seconds}");
}

#[test]
fn clip_of_an_edited_sound_ends_in_the_part_that_plays() {
    let (_directory, path) = saved("sound.mp4", &file(&[(500, Some(2000), 1)]));
    let clip = Clip {
        start: 0.0,
        end: 0.3,
        looping: None,
    };
    let data = clipped(opened(&path).expect("the sound opens"), clip, 0.0, 0.0);
    assert_eq!(data.slice, Some((2000, 4400)));
}

#[test]
fn clip_of_a_whole_sound_ends_as_it_did() {
    let (_directory, path) = saved("sound.mp4", &file(&[]));
    let clip = Clip {
        start: 0.0,
        end: 0.3,
        looping: None,
    };
    let data = StreamingSoundData::from_file(&path).expect("the sound opens");
    assert_eq!(clipped(data, clip, 0.0, 0.0).slice, Some((0, 2400)));
}
