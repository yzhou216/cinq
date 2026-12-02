// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.01
}

/// Returns a light cue that waits `pre_wait` seconds before it fades
fn after(id: u32, pre_wait: f32, levels: &[(u32, f32)]) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Light, "Light")
        .pre_wait(pre_wait)
        .duration(4.0)
        .lights(
            levels
                .iter()
                .map(|&(instrument, level)| (InstrumentId(instrument), level))
                .collect(),
        )
        .build()
}

#[test]
fn panic_in_the_pre_wait_of_a_light_cue_leaves_its_instruments_dark() {
    let panicked = lit(vec![after(1, 2.0, &[(1, 80.0)])])
        .apply(GO)
        .apply(tick(1.0))
        .apply(Command::Panic)
        .apply(tick(5.0));
    assert!(panicked.active().is_empty());
    assert_eq!(level(&panicked, 1), 0.0);
}

#[test]
fn light_cue_in_its_pre_wait_takes_over_from_the_older_fade_only_once_it_acts() {
    let first = lit(vec![light(1, &[(1, 100.0)]), after(2, 2.0, &[(1, 0.0)])])
        .apply(GO)
        .apply(tick(2.0));
    assert_eq!(level(&first, 1), 50.0);
    let waiting = first.apply(GO).apply(tick(1.0));
    assert_eq!(level(&waiting, 1), 75.0);
    // The older fade ends in the tick where the newer cue acts, so that
    // the newer one fades on from where the older one had brought it
    let taken = waiting.apply(tick(1.0));
    assert_eq!(level(&taken, 1), 75.0);
    assert_eq!(level(&taken.apply(tick(4.0)), 1), 0.0);
}

#[test]
fn stop_cue_and_deleting_the_cue_leave_a_fading_light_where_it_is() {
    let fading = lit(vec![light(1, &[(1, 80.0)]), stop_cue(2, 1)])
        .apply(GO)
        .apply(tick(2.0));
    let stopped = fading.clone().apply(GO).apply(tick(0.025)).apply(tick(4.0));
    assert!(stopped.active().is_empty());
    assert_eq!(level(&stopped, 1), 40.0);
    let deleted = fading.apply(delete(&[1])).apply(tick(4.0));
    assert!(deleted.active().is_empty());
    assert_eq!(level(&deleted, 1), 40.0);
}

#[test]
fn light_cue_fired_again_fades_on_from_where_the_instrument_is() {
    let again = lit(vec![light(1, &[(1, 80.0)])])
        .apply(GO)
        .apply(tick(2.0))
        .apply(move_standby(1))
        .apply(GO)
        .apply(tick(1.0));
    assert_eq!(again.active().len(), 1);
    assert!(near(level(&again, 1), 50.0));
    assert_eq!(level(&again.apply(tick(3.0)), 1), 80.0);
}

#[test]
fn later_cue_of_a_chain_that_acts_in_the_same_tick_decides_the_instrument() {
    let chain = Cue::new(CueId(1), "1", Kind::Light, "Light")
        .duration(4.0)
        .advance(Advance::Continue)
        .lights([(InstrumentId(1), 100.0)].into())
        .build();
    let workspace = lit(vec![chain, light(2, &[(1, 0.0)])])
        .apply(GO)
        .apply(tick(2.0));
    assert_eq!(level(&workspace, 1), 0.0);
    assert_eq!(level(&workspace.apply(tick(4.0)), 1), 0.0);
}

#[test]
fn levels_reach_the_wire_as_dmx_rounded_to_the_nearest() {
    let wire = |percent: f32| {
        let done = lit(vec![light(1, &[(1, percent)])])
            .apply(GO)
            .apply(tick(4.0));
        done.universes()[&1][0]
    };
    assert_eq!(
        [0.0, 0.19, 0.2, 1.0, 50.0, 99.8, 100.0].map(wire),
        [0, 0, 1, 3, 128, 254, 255]
    );
}

#[test]
fn light_cue_that_names_an_instrument_the_patch_lacks_still_fires_and_lights_nothing() {
    let fired = lit(vec![light(1, &[(1, 50.0), (99, 100.0)])])
        .apply(GO)
        .apply(tick(4.0));
    assert!(fired.active().is_empty());
    assert_eq!(level(&fired, 1), 50.0);
    assert_eq!(level(&fired, 99), 100.0);
    assert_eq!(fired.universes()[&1][..3], [128, 0, 0]);
}
