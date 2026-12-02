// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{super::leaving::Leaving, universes};

#[test]
fn universe_that_leaves_goes_out_as_zeros_and_then_as_a_terminated_stream() {
    let mut leaving = Leaving::default().changed(&universes(&[1, 2]), &universes(&[2]));
    let frames: Vec<Vec<(u16, bool)>> = std::iter::from_fn(|| {
        (!leaving.is_empty()).then(|| {
            let frame = leaving.frame().collect();
            leaving = std::mem::take(&mut leaving).next();
            frame
        })
    })
    .collect();
    let terminated: Vec<bool> = frames.iter().map(|frame| frame[0].1).collect();
    assert_eq!(terminated, [false, false, false, true, true, true]);
    assert!(frames.iter().flatten().all(|&(universe, _)| universe == 1));
}

#[test]
fn universe_that_returns_is_no_longer_ended() {
    let leaving = Leaving::default()
        .changed(&universes(&[1]), &universes(&[]))
        .changed(&universes(&[]), &universes(&[1]));
    assert!(leaving.is_empty());
}

#[test]
fn closing_a_show_ends_every_universe_and_a_second_change_keeps_the_first_going() {
    let leaving = Leaving::default()
        .changed(&universes(&[1, 2]), &universes(&[]))
        .next()
        .changed(&universes(&[]), &universes(&[]));
    assert_eq!(leaving.frame().count(), 2);
}

#[test]
fn universe_that_left_earlier_ends_its_stream_before_one_that_left_later() {
    let leaving = Leaving::default()
        .changed(&universes(&[1, 2]), &universes(&[2]))
        .next()
        .next()
        .next()
        .changed(&universes(&[2]), &universes(&[]));
    assert_eq!(leaving.frame().collect::<Vec<_>>(), [(1, true), (2, false)]);
}

#[test]
fn universe_that_leaves_again_after_returning_starts_its_ending_over() {
    let mut leaving = Leaving::default()
        .changed(&universes(&[1]), &universes(&[]))
        .next()
        .next()
        .next()
        .next()
        .changed(&universes(&[]), &universes(&[1]))
        .changed(&universes(&[1]), &universes(&[]));
    assert_eq!(leaving.frame().collect::<Vec<_>>(), [(1, false)]);
    let frames = std::iter::from_fn(|| {
        (!leaving.is_empty()).then(|| {
            leaving = std::mem::take(&mut leaving).next();
        })
    })
    .count();
    assert_eq!(frames, 6);
}
