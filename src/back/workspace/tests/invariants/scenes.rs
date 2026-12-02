// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::*;

/// Source of the same pseudo-random numbers for the same seed
pub(super) struct Dice(pub(super) u64);

impl Dice {
    pub(super) fn below(&mut self, bound: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u32::try_from(self.0 >> 40).unwrap() % bound
    }
}

fn wait(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Wait, "Wait")
        .duration(2.0)
        .build()
}

pub(super) fn show() -> Workspace {
    let short = Cue {
        end: 3.0.into(),
        ..audio(2)
    };
    let scene = Cue {
        advance: Advance::Continue,
        post_wait: 0.5.into(),
        ..group(3)
    };
    lists_of(vec![
        vec![
            continuing_after(1, 1.0),
            following(short),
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
            fade_under(15),
            audio(16),
        ],
        vec![audio(20), start_cue(21, 2), pause_cue(22, 4)],
    ])
}

pub(super) fn command(dice: &mut Dice, workspace: &Workspace) -> Command {
    let id = CueId(dice.below(22) + 1);
    let list = dice.below(3) as usize;
    match dice.below(24) {
        0..=3 => Command::Go { list },
        4..=9 => Command::Tick([0.0, 0.025, 0.1, 0.5, 1.0, 3.0, 12.0][dice.below(7) as usize]),
        10 => Command::Panic,
        11 => Command::Pause(true),
        12 => Command::Pause(false),
        13 => Command::Stop(id),
        14 => Command::Hold(id),
        15 => Command::Resume(id),
        16 => Command::Start(id),
        17 => Command::GoTo(id),
        18 => Command::Standby {
            list,
            cue: Some(id),
        },
        19 => workspace
            .active_of(id)
            .map_or(Command::Tick(0.0), |run| Command::Heard {
                cue: id,
                run: run.run,
                played: f64::from(dice.below(200)) / 10.0,
            }),
        20 => Command::Delete(vec![id]),
        21 => Command::Undo,
        _ => Command::Tick(0.025),
    }
}
