// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::Kind;

struct Dice(u64);

impl Dice {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 40).unwrap() % bound
    }
}

const KEYS: [&str; 24] = [
    "j",
    "k",
    "G",
    "g g",
    "2 j",
    "z c",
    "z o",
    "z a",
    "z M",
    "z R",
    "d d",
    "u",
    "Control+r",
    "y y",
    "p",
    "P",
    "x",
    "> >",
    "< <",
    "o",
    "O",
    "Control+o",
    "Control+i",
    "d 2 j",
];

fn random_show(dice: &mut Dice) -> App {
    let count = u32::try_from(dice.below(8) + 3).unwrap();
    let cues = (1..=count)
        .scan(None::<(u8, bool)>, |above, id| {
            let allowed = above.map_or(0, |(depth, group)| depth + u8::from(group));
            let depth = u8::try_from(dice.below(usize::from(allowed) + 1)).unwrap();
            let is_group = dice.below(3) == 0;
            *above = Some((depth, is_group));
            let kind = if is_group { Kind::Group } else { Kind::Memo };
            Some(Cue {
                depth,
                collapsed: is_group && dice.below(2) == 0,
                ..Cue::new(CueId(id), id.to_string(), kind, "Cue").build()
            })
        })
        .collect();
    one_list(cues, Some(CueId(1)))
}

/// Returns what is wrong with the state of the cue list, if anything
fn flaw(app: &App) -> Option<String> {
    let list = app.current();
    let groups = list.groups();
    let depths = groups.depths();
    if let Some(row) = list
        .cues
        .iter()
        .zip(depths)
        .position(|(cue, &depth)| cue.depth != depth)
    {
        return Some(format!(
            "row {row} holds a depth that its rows above forbid"
        ));
    }
    if let Some(standby) = list.standby.filter(|&id| list.position(id).is_none()) {
        return Some(format!("standby on {standby:?}, which is gone"));
    }
    let id = app.navigation.selected()?;
    if list.position(id).is_none() {
        return Some(format!("selected {id:?}, which is gone"));
    }
    if !groups.hiding(id).is_empty() {
        return Some(format!(
            "selected {id:?}, which {:?} hide",
            groups.hiding(id)
        ));
    }
    match app.row() {
        Some(row) if row < groups.shown().len() => None,
        row => Some(format!("selected row {row:?} of {}", groups.shown().len())),
    }
}

#[test]
fn keys_over_collapsed_groups_never_hide_the_selection_or_break_the_list() {
    (0..500).for_each(|seed| {
        let mut dice = Dice(seed);
        let mut app = random_show(&mut dice);
        let mut keys = Vec::new();
        for _ in 0..14 {
            let key = KEYS[dice.below(KEYS.len())];
            keys.push(key);
            app = match dice.below(12) {
                0 => after(app, [Message::Go]),
                1 => {
                    let ids: Vec<_> = app.current().cues.iter().map(|cue| cue.id).collect();
                    let pick = dice.below(ids.len().max(1));
                    after(app, ids.get(pick).map(|&id| Message::Select(id)))
                }
                2 => after(
                    app,
                    [Message::Move(if dice.below(2) == 0 { 1 } else { -1 })],
                ),
                _ => typing(app, key),
            };
            if let Some(flaw) = flaw(&app) {
                panic!("seed {seed} after {keys:?} (last of them {key}): {flaw}");
            }
        }
    });
}
