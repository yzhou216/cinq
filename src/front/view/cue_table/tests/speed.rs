// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use super::super::{fitting::fitting, layout::Layout};
use crate::{
    back::{Cue, CueId, Kind, Workspace},
    front::fixtures::app_of,
    testing::fresh,
};

/// Returns a show of `count` cues, every other one a fade that aims at the
/// cue 101 rows back, as a show of fades and starts that aim near them does
fn long(count: u32) -> Workspace {
    let aimed = |id: u32| (id > 101 && id.is_multiple_of(2)).then(|| CueId(id - 101));
    fresh(
        (1..=count)
            .map(|id| match aimed(id) {
                Some(target) => Cue::new(CueId(id), id.to_string(), Kind::Fade, "Fade")
                    .target(target)
                    .build(),
                None => Cue::new(CueId(id), id.to_string(), Kind::Audio, "Rain")
                    .file("rain.ogg")
                    .build(),
            })
            .collect(),
    )
}

/// Returns the shortest of three runs of `work`
fn best(work: impl Fn()) -> Duration {
    (0..3)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .min()
        .unwrap_or_default()
}

#[test]
// Run with `cargo test -- --ignored --nocapture speed`
#[ignore = "timing"]
fn speed_of_the_columns_and_problems_of_a_long_list_grows_in_step_with_its_cues() {
    let time = |count: u32| {
        let app = app_of(long(count));
        let took = best(|| {
            let layout = Layout::of(&app.workspace, app.current());
            black_box(fitting(&app, &layout, 1000.0));
            black_box(app.workspace.problems().count());
        });
        println!("{count} cues: columns and problems {took:?}");
        took
    };
    let (half, whole) = (time(2_500), time(5_000));
    assert!(
        whole < half * 3,
        "twice the cues took {whole:?} for {half:?}"
    );
}
