// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// follow a cue 1 that holds `number`
fn number_added_after(number: &str, others: Vec<Cue>) -> String {
    let numbered = Cue {
        number: number.to_owned(),
        ..audio(1)
    };
    let added = workspace([vec![numbered], others].concat()).apply(add(0, Kind::Memo, Place::End));
    added.cues().last().expect("a cue was added").number.clone()
}

#[test]
fn new_numbers_read_spaced_and_large_numbers_exactly_and_do_not_overflow() {
    let after = |number: &str| number_added_after(number, Vec::new());
    assert_eq!(after(" 12 "), "13");
    assert_eq!(after("16777217"), "16777218");
    assert_eq!(after("1e300"), u64::MAX.to_string());
}

#[test]
fn numbers_that_are_words_for_infinity_or_not_a_number_are_text_and_not_counted() {
    ["inf", "-inf", "Infinity", "INF", "NaN"]
        .into_iter()
        .for_each(|word| assert_eq!(number_added_after(word, vec![audio(2)]), "3", "{word}"));
}
