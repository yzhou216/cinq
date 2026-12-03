// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use mp4_atom::{Decode, Encode, Moov, Mvex, Stbl, Trex};

use super::{
    boxes::{narrow, revised, reworked},
    damaged::bytes,
    tracks::plays,
};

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
