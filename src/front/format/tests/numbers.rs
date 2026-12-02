// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{
    back::{SILENCE, dmx, parse_level},
    front::format::{clock, decibels, light_now, number, silences, span},
};

/// Returns the pre-wait that a field reads `text` as
fn read(text: String) -> f64 {
    let workspace = fresh(vec![memo(1)]).apply(Command::Edit(CueId(1), Edit::PreWait(text.into())));
    f64::from(workspace.cue(CueId(1)).expect("it exists").pre_wait.value())
}

#[test]
fn times_past_an_hour_and_a_day_are_told_in_minutes_that_a_field_reads_back() {
    [3_725.0, 86_461.5, 90_000.0]
        .into_iter()
        .for_each(|seconds| {
            let told = clock(seconds);
            assert!((read(told.clone()) - seconds).abs() < 0.051, "{told}");
        });
    assert_eq!(clock(3_725.0), "62:05.0");
}

#[test]
fn a_time_ahead_rounds_to_the_nearest_tenth_and_never_reads_sixty_seconds() {
    assert_eq!(span(9.96), "10.0s");
    assert_eq!(span(59.94), "59.9s");
    assert_eq!(span(59.96), "1:00.0");
    assert_eq!(clock(59.96), "1:00.0");
    assert_eq!(clock(0.04), "0:00.0");
    assert_eq!(clock(f64::NAN), "0:00.0");
}

#[test]
fn a_level_that_rounds_to_zero_never_reads_negative() {
    let typed = parse_level("-0").expect("a level");
    [typed, -0.0, -0.04].into_iter().for_each(|level| {
        assert_eq!(decibels(level), "+0.0", "{level}");
    });
    assert_eq!(decibels(0.0), "+0.0");
    assert_eq!(decibels(-0.06), "-0.1");
}

#[test]
fn a_level_above_silence_never_reads_as_the_silence_that_a_field_shows_as_inf() {
    assert_eq!(decibels(SILENCE), "-inf");
    assert_eq!(decibels(-59.96), "-59.9");
    assert_eq!(decibels(-59.94), "-59.9");
    [-59.99, -59.96, -59.9].into_iter().for_each(|level| {
        let read = parse_level(&decibels(level)).expect("a level");
        assert!(read > SILENCE, "{level} reads as {read}");
    });
}

#[test]
fn a_cue_name_that_says_where_it_plays_does_not_silence_a_notice_about_it() {
    let cue = Cue::new(CueId(1), "", Kind::Memo, "Sent to no output").build();
    let workspace =
        fresh(vec![cue]).apply(Command::Edit(CueId(1), Edit::Notes("a note".to_owned())));
    assert_eq!(
        told(&workspace),
        "changed the notes of cue \"Sent to no output\""
    );
    let (_, latest) = workspace.latest_change().expect("a change");
    assert!(!silences(&workspace, latest));
}

#[test]
fn two_huge_times_that_differ_never_read_the_same() {
    assert_ne!(clock(1e25), clock(1e30));
    assert_eq!(clock(1e30), "1e30");
    assert_eq!(clock(8.9e14), "14833333333333:20.0");
    assert_eq!(clock(9e14), "9e14");
}

#[test]
fn the_number_of_a_cue_is_told_on_one_line() {
    let cue = Cue::new(CueId(1), "1\n2", Kind::Memo, "Note").build();
    assert_eq!(number(&cue), "1 2");
}

#[test]
fn a_light_level_never_reads_zero_percent_for_a_channel_that_is_not_zero() {
    (0..=1_000)
        .map(|tenths| f64::from(tenths) as f32 / 10.0)
        .for_each(|percent| {
            let told = light_now(percent);
            assert_eq!(told == "0%", dmx(percent) == 0, "{percent}: {told}");
        });
    assert_eq!(light_now(0.2), "0.2%");
    assert_eq!(light_now(0.5), "0.5%");
    assert_eq!(light_now(0.1), "0%");
    assert_eq!(light_now(0.0), "0%");
    assert_eq!(light_now(0.6), "1%");
    assert_eq!(light_now(100.0), "100%");
}
