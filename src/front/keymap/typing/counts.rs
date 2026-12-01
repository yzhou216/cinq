// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Counts typed before the keys of a command

use super::Press;

pub(super) fn split_count(keys: &[Press]) -> (&[Press], &[Press]) {
    keys.split_at(keys.iter().take_while(|key| key.digit().is_some()).count())
}

/// Returns the count that digit keys type, or none for no digit or only zeros
pub(super) fn counted(digits: &[Press]) -> Option<usize> {
    let count = digits
        .iter()
        .filter_map(|key| key.digit())
        .fold(0, |count: usize, digit| {
            count.saturating_mul(10).saturating_add(digit)
        });
    Some(count).filter(|&count| count > 0)
}

/// Tells whether the digits that end `keys` already make the largest count,
/// so that one more changes nothing and a held digit key costs nothing
pub(super) fn saturated(keys: &[Press]) -> bool {
    let start = keys
        .iter()
        .rposition(|key| key.digit().is_none())
        .map_or(0, |last| last + 1);
    counted(&keys[start..]) == Some(usize::MAX)
}

/// Multiplies the counts typed before an operator and before its motion,
/// where a missing count stands for one, or gives no count when both are
/// missing
pub(super) fn product(first: Option<usize>, second: Option<usize>) -> Option<usize> {
    first
        .zip(second)
        .map(|(first, second)| first.saturating_mul(second))
        .or(first)
        .or(second)
}
