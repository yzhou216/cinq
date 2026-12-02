// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::read;
use crate::back::READY_AHEAD;

#[test]
fn ready_ahead_takes_any_notation_of_a_number_that_is_0_or_more() {
    let cases = [
        ("0x10", 16.0),
        ("0o7", 7.0),
        ("0b11", 3.0),
        ("1_000", 1000.0),
        ("+5", 5.0),
        ("1e3", 1000.0),
        ("-0", 0.0),
        ("-0.0", 0.0),
        ("9007199254740992", 9_007_199_254_740_992.0),
        ("99999999999999999999", 1e20),
    ];
    let faults: Vec<_> = cases
        .into_iter()
        .filter(|(value, seconds)| {
            let config = read(&format!("ready_ahead = {value}\n"));
            config.sound.ready_ahead != *seconds || !config.problems.is_empty()
        })
        .collect();
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn ready_ahead_that_is_no_finite_number_keeps_the_default_and_says_so() {
    [
        "inf",
        "-inf",
        "nan",
        "true",
        "[1]",
        "{ a = 1 }",
        "1979-05-27",
    ]
    .into_iter()
    .for_each(|value| {
        let config = read(&format!("ready_ahead = {value}\n"));
        assert_eq!(config.sound.ready_ahead, READY_AHEAD, "{value}");
        assert_eq!(config.problems.len(), 1, "{value}");
    });
}

#[test]
fn ready_ahead_past_every_integer_type_saturates() {
    let config = read(&format!("ready_ahead = {}\n", "9".repeat(60)));
    assert_eq!(config.sound.ready_ahead, f64::MAX);
    assert!(config.problems.is_empty(), "{:?}", config.problems);
}
