// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{Duration, Instant};

use iced::Size;
use iced_runtime::user_interface::{Cache, UserInterface};

use super::{WINDOW, app};
use crate::front::view::{
    cue_table::{SCROLL_BAR, VIRTUAL_FROM, list},
    widget::probe,
};

/// Builds and lays out the cue list of `count` cues, as iced does after each
/// message, and returns the shortest of a few tries, with the list building
/// whole from `limit` rows on
fn built(count: u32, limit: usize) -> Duration {
    let app = app(count, 1);
    let mut renderer = probe::renderer();
    (0..3)
        .map(|_| {
            let start = Instant::now();
            let interface = UserInterface::build(
                list(&app, WINDOW.width - SCROLL_BAR, limit),
                Size::new(1920.0, 1080.0),
                Cache::new(),
                &mut renderer,
            );
            let took = start.elapsed();
            drop(interface);
            took
        })
        .min()
        .expect("three tries")
}

#[test]
// Run by hand: `cargo test --release timing -- --ignored --nocapture`
#[ignore = "timing, run by hand"]
fn the_cue_list_builds_in_a_time_that_stays_flat_with_the_cues() {
    let times: Vec<_> = [1_000, 5_000]
        .into_iter()
        .map(|count| {
            let (whole, near) = (built(count, usize::MAX), built(count, VIRTUAL_FROM));
            println!("{count} cues: whole {whole:?}, near the window {near:?}");
            (whole, near)
        })
        .collect();
    let (whole, near) = times[1];
    assert!(
        near * 2 < whole,
        "5,000 cues build in {near:?}, not {whole:?}"
    );
    assert!(
        times[1].1 < times[0].1 * 3,
        "5 times the cues take {:?} for {:?}",
        times[1].1,
        times[0].1
    );
}
