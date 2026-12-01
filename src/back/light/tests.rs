// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod leaving;
mod packets;
mod problem;
mod sending;

use std::collections::BTreeMap;

fn universes(numbers: &[u16]) -> BTreeMap<u16, [u8; 512]> {
    numbers.iter().map(|&number| (number, [255; 512])).collect()
}
