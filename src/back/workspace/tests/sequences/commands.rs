// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use strum::VariantArray;

use super::{super::*, dice::Dice};
use crate::back::{Advance, Edit, Identity, LOUDEST, SILENCE};

const WORDS: [&str; 5] = ["", "Storm", "Rain \"a\"", "x\ny", "  "];
const TIMES: [f32; 6] = [0.0, 0.025, 0.5, 1.0, 3.0, 12.0];
const TYPED: [&str; 7] = ["", "-1", "NaN", "inf", "1e40", "abc", "0,5"];

/// Returns text typed into a field of seconds, mostly a time that reads
fn typed(dice: &mut Dice) -> String {
    if dice.chance(25) {
        dice.pick(&TYPED).to_owned()
    } else {
        dice.pick(&TIMES).to_string()
    }
}

fn ids(workspace: &Workspace, dice: &mut Dice) -> Vec<CueId> {
    let all: Vec<CueId> = workspace.cues().map(|cue| cue.id).collect();
    (0..=dice.below(3))
        .map(|_| {
            if dice.chance(5) || all.is_empty() {
                CueId(999)
            } else {
                dice.pick(&all)
            }
        })
        .collect()
}

fn place(workspace: &Workspace, dice: &mut Dice, list: usize) -> Place {
    let ids: Vec<CueId> = workspace.lists()[list]
        .cues
        .iter()
        .map(|cue| cue.id)
        .collect();
    match dice.below(3) {
        0 if !ids.is_empty() => Place::After(dice.pick(&ids)),
        1 if !ids.is_empty() => Place::Before(dice.pick(&ids)),
        _ => Place::End,
    }
}

fn edit(workspace: &Workspace, dice: &mut Dice, id: CueId) -> Edit {
    match dice.below(12) {
        0 => Edit::Name(dice.pick(&WORDS).to_owned()),
        1 => Edit::Number(dice.pick(&WORDS).to_owned()),
        2 if dice.chance(10) => Edit::Level(dice.pick(&[SILENCE, LOUDEST])),
        2 => Edit::Level(-60.0 + dice.below(70) as f32),
        3 => Edit::Advance(dice.pick(Advance::VARIANTS)),
        4 => Edit::PreWait(typed(dice).into()),
        5 => Edit::PostWait(typed(dice).into()),
        6 => Edit::Duration(typed(dice).into()),
        7 => Edit::Loop(dice.chance(50)),
        8 => Edit::StopTarget(dice.chance(50)),
        9 => Edit::Notes(dice.pick(&WORDS).to_owned()),
        _ => Edit::Target(
            workspace
                .cue(id)
                .filter(|cue| cue.kind.has_target())
                .and(ids(workspace, dice).first().copied()),
        ),
    }
}

/// Returns the next random command, taking the cues of a copy or a cut for
/// the clipboard as the interface does
pub(super) fn command(workspace: &Workspace, dice: &mut Dice, clipboard: &mut Vec<Cue>) -> Command {
    let list = dice.below(workspace.lists().len());
    let id = ids(workspace, dice)[0];
    let chosen = ids(workspace, dice);
    let taken = |chosen: &[CueId], clipboard: &mut Vec<Cue>| {
        *clipboard = workspace
            .lists()
            .iter()
            .flat_map(|list| list.with_members(chosen))
            .filter_map(|id| workspace.cue(id).cloned())
            .collect();
    };
    match dice.below(100) {
        0..=7 => Command::Add {
            list,
            kind: dice.pick(Kind::VARIANTS),
            at: place(workspace, dice, list),
            count: if dice.chance(5) {
                dice.pick(&[0, 12])
            } else {
                1 + dice.below(3)
            },
        },
        8..=15 => Command::Delete(chosen),
        16..=19 => {
            taken(&chosen, clipboard);
            Command::Cut(chosen)
        }
        20..=21 => {
            taken(&chosen, clipboard);
            Command::Tick(0.0)
        }
        22..=26 => Command::Paste {
            list,
            cues: clipboard.clone(),
            at: place(workspace, dice, list),
            identity: if dice.chance(50) {
                Identity::Restored
            } else {
                Identity::Fresh
            },
        },
        27..=35 => Command::Move {
            cue: id,
            by: if dice.chance(5) {
                dice.pick(&[isize::MIN, isize::MAX])
            } else {
                dice.below(9) as isize - 4
            },
        },
        36..=42 => Command::Indent(chosen),
        43..=48 => Command::Outdent(chosen),
        49..=50 => Command::Collapse {
            cues: chosen,
            collapsed: dice.chance(50),
        },
        51..=63 => Command::Edit(id, edit(workspace, dice, id)),
        64 => Command::EndRun,
        65..=70 => Command::Go { list },
        71..=77 => Command::Tick(f64::from(dice.pick(&TIMES))),
        78..=79 => Command::Stop(id),
        80 => Command::Panic,
        81..=82 => Command::Pause(dice.chance(50)),
        83 => Command::Hold(id),
        84 => Command::Resume(id),
        85 => Command::GoTo(id),
        86..=87 => Command::Standby {
            list,
            cue: dice.chance(80).then_some(id),
        },
        88..=89 => Command::Start(id),
        90..=92 => Command::Undo,
        93..=94 => Command::Redo,
        95 => Command::ShowMode(dice.chance(40)),
        96 => workspace
            .active()
            .first()
            .map_or(Command::Tick(0.0), |run| Command::Heard {
                cue: run.id,
                run: run.run,
                played: f64::from(dice.pick(&TIMES)),
            }),
        _ => Command::Redo,
    }
}
