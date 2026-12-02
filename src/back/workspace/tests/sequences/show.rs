// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::*;

fn wait(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Wait, "Wait")
        .duration(2.0)
        .build()
}

/// Returns the show that every sequence starts from: two lists with groups,
/// chains, and a cue of each acting kind
pub(super) fn start() -> Workspace {
    let scene = Cue {
        advance: Advance::Continue,
        post_wait: 0.5.into(),
        ..group(3)
    };
    lists_of(vec![
        vec![
            continuing_after(1, 1.0),
            following(audio(2)),
            scene,
            within(1, vamp(4)),
            within(1, pre_waiting(1.0, audio(5))),
            within(1, group(6)),
            within(2, audio(7)),
            fade_out(8),
            pause_cue(9, 3),
            start_cue(10, 2),
            devamp_cue(11, 4),
            stop_cue(12, 7),
            goto_cue(13, 1),
            wait(14),
            memo(15),
        ],
        vec![audio(20), start_cue(21, 2), pause_cue(22, 4)],
    ])
}
