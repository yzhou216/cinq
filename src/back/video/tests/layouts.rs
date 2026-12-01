// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod avc3;
mod timing;

use std::path::Path;

use super::{
    boxes::{Part, ilst_udta, narrow, shifted, split, wide},
    movie::{movie_bytes, saved},
};
use crate::back::video::track::Track;

/// Returns the bytes of each sample of the video at `path`, or why it
/// cannot play
fn played(path: &Path) -> Result<Vec<Vec<u8>>, String> {
    let mut track = Track::open(path)?;
    (0..track.samples.len())
        .map(|index| track.sample(index))
        .collect()
}

/// Returns the boxes of a test video, `ftyp`, `mdat`, and `moov` in that
/// order, along with the samples that it plays
fn parts() -> ([Part; 3], Vec<Vec<u8>>) {
    let bytes = movie_bytes(5, 5, &[]);
    let parts = split(&bytes).try_into().expect("the boxes are three");
    (parts, written(&bytes).expect("the video plays"))
}

/// Writes `bytes` as a video and returns the samples that it plays
fn written(bytes: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    let (_directory, path) = saved(bytes);
    played(&path)
}

#[test]
fn files_whose_boxes_lie_in_the_other_ways_that_the_format_allows_play() {
    let ([ftyp, mdat, (moov, body)], samples) = parts();
    let with_wide_header = |kind: [u8; 4]| {
        split(&body)
            .iter()
            .flat_map(|part| {
                if part.0 == kind {
                    wide(part)
                } else {
                    narrow(part)
                }
            })
            .collect::<Vec<u8>>()
    };
    // A media data box with a header of sixteen bytes, which moves the
    // samples that the moov box locates
    let wide_mdat = [
        narrow(&ftyp),
        wide(&mdat),
        narrow(&(moov, shifted(&body, 8))),
    ];
    // Moov box and its trak box with such headers
    let wide_moov = [
        narrow(&ftyp),
        narrow(&mdat),
        wide(&(moov, with_wide_header(*b"trak"))),
    ];
    // Media data box that claims no bytes, after the moov box
    let (_, data) = &mdat;
    let to_the_end = [
        narrow(&ftyp),
        narrow(&(moov, shifted(&body, body.len() + 8))),
        [&[0; 4][..], b"mdat", data].concat(),
    ];
    // Udta and meta boxes that ffmpeg writes
    let tagged = (
        moov,
        [body.clone(), narrow(&(*b"udta", ilst_udta()))].concat(),
    );
    let with_tags = [narrow(&ftyp), narrow(&mdat), narrow(&tagged)];
    // No ftyp box, a box that the reader skips taking its place so that the
    // samples stay where the moov box locates them
    let no_ftyp = [
        narrow(&(*b"free", ftyp.1)),
        narrow(&mdat),
        narrow(&(moov, body)),
    ];
    [wide_mdat, wide_moov, to_the_end, with_tags, no_ftyp]
        .iter()
        .enumerate()
        .for_each(|(layout, boxes)| {
            assert_eq!(written(&boxes.concat()), Ok(samples.clone()), "{layout}")
        });
}
