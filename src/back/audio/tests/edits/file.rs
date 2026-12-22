// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use mp4_atom::{
    Audio, Codec, Dinf, Dref, DrefEntry, Edts, Elst, ElstEntry, Encode, FixedPoint, Ftyp, Hdlr,
    Mdat, Mdhd, Mdia, Minf, Moov, Mvhd, Smhd, Stbl, Stco, Stsc, StscEntry, Stsd, Stsz, StszSamples,
    Stts, SttsEntry, Tkhd, Trak, Url,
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
pub(super) fn file(edits: &[(u64, Option<u64>, i16)]) -> Vec<u8> {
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
            duration: Some(1000),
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
                    duration: Some(u64::from(RATE)),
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
                ..Mdia::default()
            },
            ..Trak::default()
        }],
        ..Moov::default()
    });
    [ftyp, mdat, moov].concat()
}
