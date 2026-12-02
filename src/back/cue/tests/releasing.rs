// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns clips whose loops lie in every place that a loop can, with times
/// that `f64` holds exactly
fn shapes() -> Vec<Clip> {
    [
        (0.0, 10.0, 0.0, 4.0),
        (1.0, 9.0, 3.0, 5.0),
        (0.0, 10.0, 2.0, 10.0),
        (2.0, 6.0, 2.0, 3.0),
        (0.0, 10.0, 0.0, 10.0),
        (1.0, 9.0, 1.0, 1.125),
    ]
    .map(|(start, end, from, to)| Clip {
        start,
        end,
        looping: Some(Loop {
            start: from,
            end: to,
            released: None,
            ahead: 0.0,
        }),
    })
    .to_vec()
}

/// Returns each shape with the seconds played and the notice that a devamp
/// cue gives, as far as a show of a minute goes
fn releases() -> impl Iterator<Item = (Clip, f64, f64)> {
    shapes().into_iter().flat_map(|clip| {
        (0..480).flat_map(move |step| {
            [0.5, 0.375, 1.0]
                .into_iter()
                .map(move |notice| (clip, f64::from(step) * 0.125, notice))
        })
    })
}

fn section(clip: Clip) -> Loop {
    clip.looping.expect("the clip loops")
}

#[test]
fn release_leaves_at_the_first_pass_end_more_than_the_notice_ahead() {
    releases().for_each(|(clip, played, notice)| {
        let looping = section(clip);
        let lead = looping.start - clip.start;
        let length = looping.end - looping.start;
        let planned = (1..)
            .map(|pass| lead + f64::from(pass) * length)
            .find(|end| *end > played + notice);
        let released = section(clip.released(played, notice, 0.0)).released;
        assert_eq!(released, planned, "{clip:?} after {played} with {notice}");
    });
}

#[test]
fn passes_of_a_released_clip_follow_one_another_from_its_start_to_its_end() {
    releases().for_each(|(clip, played, notice)| {
        let free = clip.released(played, notice, 0.0);
        let passes: Vec<Pass> = (0..).map_while(|index| free.pass(index)).collect();
        let first = passes.first().expect("a clip has a pass");
        assert_eq!((first.from, first.at), (clip.start, 0.0), "{free:?}");
        let joined = passes
            .windows(2)
            .all(|pair| (pair[1].at - pair[0].at - (pair[0].to - pair[0].from)).abs() < 1e-9);
        assert!(joined, "{free:?} after {played}: {passes:?}");
        let last = passes.last().expect("a clip has a pass");
        assert_eq!(last.to, clip.end, "{free:?}");
        let lasts = free.lasts().expect("a released clip ends");
        assert!((last.at + last.to - last.from - lasts).abs() < 1e-9);
    });
}

#[test]
fn released_clip_has_played_as_far_as_the_sound_has_reached_whichever_pass_it_is_in() {
    releases().step_by(7).for_each(|(clip, played, notice)| {
        let free = clip.released(played, notice, 0.0);
        let lasts = free.lasts().expect("a released clip ends");
        assert_eq!(free.position(lasts), clip.end, "{free:?}");
        (0..)
            .map(|step| f64::from(step) * 0.0625)
            .take_while(|time| *time <= lasts)
            .for_each(|time| {
                let back = free.played_at(free.position(time), time);
                assert!((back - time).abs() < 1e-9, "{free:?} at {time}: {back}");
            });
    });
}

#[test]
fn loop_of_a_millisecond_goes_round_for_hours_and_leaves_at_a_pass_end() {
    let clip = Clip {
        start: 0.0,
        end: 10.0,
        looping: Some(Loop {
            start: 5.0,
            end: 5.001,
            released: None,
            ahead: 0.0,
        }),
    };
    let (played, notice) = (36_000.0, 0.5);
    let free = clip.released(played, notice, 0.0);
    let leaves = free.lasts().expect("a released clip ends") - (clip.end - 5.001);
    let length = 0.001;
    assert!(leaves > played + notice && leaves - length <= played + notice + 1e-6);
    let last = free.last_pass().expect("the loop has a last pass");
    assert!((last - (leaves - length)).abs() < 1e-9);
    let index = ((last - 5.0) / length).round() as u32;
    let looped = free.pass(index).expect("the last pass goes round the loop");
    assert_eq!((looped.from, looped.to), (5.0, 5.001));
    let ending = free
        .pass(index + 1)
        .expect("the clip goes on from its loop");
    assert_eq!((ending.from, ending.to), (5.001, 10.0));
    assert_eq!(free.pass(index + 2), None);
}
