// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use super::*;

/// Returns `layers` chains of `width` start cues, each of which starts the
/// chain of the next layer, followed by `pad` plain cues.  The pre-waits
/// differ, so that a cue is reached again at sooner delays.
fn lattice(layers: u32, width: u32, pad: u32) -> Vec<Cue> {
    let per = width + 1;
    let head = |layer: u32| layer * per + 1;
    let chains = (0..layers).flat_map(|layer| {
        let next = if layer + 1 < layers { layer + 1 } else { layer };
        (0..width)
            .map(move |slot| {
                let id = head(layer) + slot;
                let cue = continued(start_cue(id, head(next)));
                Cue {
                    pre_wait: (f32::from(u8::try_from(slot % 7).unwrap()) * 0.1).into(),
                    ..cue
                }
            })
            .chain(std::iter::once(audio(head(layer) + width)))
    });
    let padding = (0..pad).map(|index| audio(layers * per + 1 + index));
    chains.chain(padding).collect()
}

fn measure(label: &str, cues: Vec<Cue>) -> String {
    let workspace = workspace(cues).apply(GO);
    let rounds = 20;
    let begun = Instant::now();
    let reached = (0..rounds)
        .map(|_| workspace.ahead().len())
        .next_back()
        .unwrap_or_default();
    format!(
        "{label}: {:?} per call, {reached} cues\n",
        begun.elapsed() / rounds
    )
}

#[test]
// Run with `cargo test -- --ignored ahead_cost --nocapture`
#[ignore = "timing"]
fn ahead_cost() {
    let report = [
        measure("diamond 10x50 in 3000", lattice(10, 50, 2_500)),
        measure("diamond 250x2 in 3000", lattice(250, 2, 2_500)),
        measure("plain 5000", (1..=5_000).map(audio).collect()),
    ]
    .concat();
    eprintln!("\n{report}");
}
