// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn typed_level_with_more_than_a_unit_after_it_reads_as_none() {
    assert_eq!(parse_level("-6 bdbd"), None);
    assert_eq!(parse_level("-6 dBdB"), None);
}

#[test]
fn typed_percent_with_more_than_one_sign_or_none_beside_it_reads_as_none() {
    assert_eq!(parse_percent("50%%"), None);
    assert_eq!(parse_percent("%"), None);
}

#[test]
fn unit_alone_reads_as_no_level_and_no_percent() {
    assert_eq!(parse_level("dB"), None);
    assert_eq!(parse_send("dB"), None);
    assert_eq!(parse_level("-"), None);
    assert_eq!(parse_percent("-"), None);
    assert_eq!(parse_percent("100.5"), None);
    assert_eq!(parse_percent("NaN"), None);
}

#[test]
fn a_level_reads_with_one_unit_in_any_case_after_it() {
    ["-6", "-6dB", "-6 db", "-6 DB", " -6 Db "]
        .iter()
        .for_each(|text| assert_eq!(parse_level(text), Some(-6.0), "{text:?}"));
    ["-6 d", "-6 b", "-6 dbb", "db-6"]
        .iter()
        .for_each(|text| assert_eq!(parse_level(text), None, "{text:?}"));
}

#[test]
fn a_percent_reads_with_one_sign_beside_a_number() {
    ["50", "50%", " 50 % "]
        .iter()
        .for_each(|text| assert_eq!(parse_percent(text), Some(Some(50.0)), "{text:?}"));
    assert_eq!(parse_percent(" "), Some(None));
    ["%%", "5%0", "% 50"]
        .iter()
        .for_each(|text| assert_eq!(parse_percent(text), None, "{text:?}"));
}
