// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures of the runs that GO has fired and that have yet to show, beside
//! those that the next GO would start

use image::Rgba;

use super::{GO, readied, showing_cues, still::slide};
use crate::back::{Advance, Command, Cue, CueId, Kind, Video};

/// Returns a picture cue of the slide that goes on to the next cue `gap`
/// seconds after it starts, as `advance` says
fn slide_cue(id: u32, gap: f32, advance: Advance) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Picture, "Slide")
        .file("slide.png")
        .post_wait(gap)
        .advance(advance)
        .build()
}

/// Returns whether `video` holds a player for the picture of cue 2, as the
/// player of its run or one made ready for it
fn held(video: &Video) -> bool {
    video.runs.contains_key(&CueId(2)) || video.ready.contains_key(&CueId(2))
}

#[test]
fn picture_of_a_fired_run_is_ready_though_the_next_go_starts_as_many_at_once() {
    let (_directory, path) = slide(Rgba([0, 0, 255, 255]));
    // Chain of two slides, the second 2 seconds after the first, and after
    // it a chain of 8 slides that start together, as many as are made ready
    // at a time
    let cues = [
        slide_cue(1, 2.0, Advance::Continue),
        slide_cue(2, 0.0, Advance::Manual),
    ]
    .into_iter()
    .chain((3..10).map(|id| slide_cue(id, 0.0, Advance::Continue)))
    .chain([slide_cue(10, 0.0, Advance::Manual)])
    .collect();
    let mut video = Video::default();
    let waiting = readied(&mut video, showing_cues(&path, cues));
    // GO fires the first two slides and puts standby on the chain of 8
    let fired = readied(&mut video, waiting.apply(GO));
    assert!(held(&video), "no player for the second slide after GO");
    // A second before the second slide shows, well within ready_ahead
    readied(&mut video, fired.apply(Command::Tick(1.0)));
    assert!(
        held(&video),
        "no player for the second slide a second before it shows"
    );
}
