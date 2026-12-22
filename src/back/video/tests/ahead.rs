// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures made ready ahead, as far as `ready_ahead` reaches and no more
//! than the most that are made ready at a time

use std::path::Path;

use image::Rgba;
use itertools::Itertools;

use super::{GO, readied, showing_cues, still::slide};
use crate::back::{
    Advance, Command, Cue, CueId, Kind, Video, Workspace, video::ahead::READY_PICTURES,
};

/// Returns a list of `count` picture cues of the slide at `path`, each of
/// which goes on to the next `gap` seconds after it starts, with standby on
/// the first
fn slide_show(path: &Path, count: usize, gap: f32) -> Workspace {
    let cues = (1..)
        .take(count)
        .map(|id| {
            Cue::new(CueId(id), id.to_string(), Kind::Picture, "Slide")
                .file("slide.png")
                .post_wait(gap)
                .advance(Advance::Continue)
                .build()
        })
        .collect();
    showing_cues(path, cues)
}

/// Returns the cues whose pictures `video` holds made ready, in order
fn made_ready(video: &Video) -> Vec<u32> {
    video.ready.keys().map(|cue| cue.0).sorted().collect()
}

#[test]
fn long_chain_of_pictures_is_made_ready_only_as_far_as_ready_ahead_reaches() {
    let (_directory, path) = slide(Rgba([0, 0, 255, 255]));
    let mut video = Video::default();
    readied(&mut video, slide_show(&path, 100, 2.0));
    // Slides at 0, 2, 4, 6, 8, and 10 seconds, of the 10 seconds by default
    assert_eq!(made_ready(&video), [1, 2, 3, 4, 5, 6]);
}

#[test]
fn pictures_made_ready_within_ready_ahead_are_the_soonest_few() {
    let (_directory, path) = slide(Rgba([0, 0, 255, 255]));
    let mut video = Video::default();
    // Slides every half second, 21 of them within 10 seconds
    readied(&mut video, slide_show(&path, 30, 0.5));
    let soonest: Vec<u32> = (1..).take(READY_PICTURES).collect();
    assert_eq!(made_ready(&video), soonest);
}

#[test]
fn pictures_that_start_at_the_instant_of_go_are_all_made_ready() {
    let (_directory, path) = slide(Rgba([0, 0, 255, 255]));
    let mut video = Video::default();
    let count = READY_PICTURES + 4;
    readied(&mut video, slide_show(&path, count, 0.0));
    let all: Vec<u32> = (1..).take(count).collect();
    assert_eq!(made_ready(&video), all);
}

#[test]
fn pictures_of_a_fired_chain_are_made_ready_as_they_come_within_ready_ahead() {
    let (_directory, path) = slide(Rgba([0, 0, 255, 255]));
    let mut video = Video::default();
    let waiting = readied(&mut video, slide_show(&path, 100, 2.0));
    // The first slide shows, and the slides that follow it within 10
    // seconds wait made ready, without a player of their run
    let fired = readied(&mut video, waiting.apply(GO));
    assert_eq!(video.runs.len(), 1);
    assert_eq!(made_ready(&video), [2, 3, 4, 5, 6]);
    readied(&mut video, fired.apply(Command::Tick(2.0)));
    assert_eq!(video.runs.len(), 2);
    assert_eq!(made_ready(&video), [3, 4, 5, 6, 7]);
}
