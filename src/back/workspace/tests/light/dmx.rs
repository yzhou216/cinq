// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn whole_percents_reach_the_nearest_dmx_value_and_halves_round_up() {
    let wrong: Vec<(u32, u8)> = (0..=100)
        .filter_map(|percent| {
            let done = lit(vec![light(1, &[(1, percent as f32)])])
                .apply(GO)
                .apply(tick(4.0));
            let value = done.universes()[&1][0];
            let nearest = ((percent * 255 + 50) / 100) as u8;
            (value != nearest).then_some((percent, value))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}
