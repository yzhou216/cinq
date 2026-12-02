// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text for levels, in dB and in percent

use crate::back::{SILENCE, dmx};

/// Formats a level in dB without the unit, as the level field holds it.
/// Silence reads `-inf`, which every level field also takes as typed.  A
/// level above silence never reads `-60.0`, which a field takes for silence,
/// nor `-0.0`, which zero spells `+0.0`.
pub(in crate::front) fn decibels(db: f32) -> String {
    if db <= SILENCE {
        "-inf".to_owned()
    } else {
        match format!("{:+.1}", db.max(SILENCE + 0.1)).as_str() {
            "-0.0" => "+0.0".to_owned(),
            shown => shown.to_owned(),
        }
    }
}

/// Formats the level of an instrument in percent, whole, apart from a level
/// that rounds to nothing and still sends a DMX value above 0, which reads as
/// tenths, so that a column of levels never says 0% of a channel that is lit
pub(in crate::front) fn light_now(percent: f32) -> String {
    let whole = format!("{percent:.0}%");
    if whole == "0%" && dmx(percent) > 0 {
        format!("{percent:.1}%")
    } else {
        whole
    }
}
