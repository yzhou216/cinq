// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod file;

use kira::sound::streaming::StreamingSoundData;

use super::saved;
use crate::back::{
    Clip,
    audio::{edit::opened, probe, sound::voice::clipped},
};
use file::file;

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
