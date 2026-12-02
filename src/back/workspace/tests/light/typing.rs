// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::back::{parse_address, parse_percent};

#[test]
fn a_lone_percent_sign_is_no_empty_field_and_clears_no_level() {
    assert_eq!(parse_percent(""), Some(None));
    assert_eq!(parse_percent("%"), None);
}

#[test]
fn two_percent_signs_are_no_level() {
    assert_eq!(parse_percent("80%%"), None);
}

#[test]
fn addresses_at_the_ends_of_the_ranges_read_and_one_past_them_does_not() {
    assert_eq!(parse_address("32768/512"), Some((32_768, 512)));
    assert_eq!(parse_address("1/1"), Some((1, 1)));
    assert_eq!(parse_address("1/513"), None);
    assert_eq!(parse_address("32769/1"), None);
    assert_eq!(parse_address("/5"), None);
    assert_eq!(parse_address("1/"), None);
    assert_eq!(parse_address("1/2/3"), None);
    assert_eq!(parse_address("-1"), None);
    assert_eq!(parse_address("65536"), None);
}
