// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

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

/// Returns a random list of two to nine cues in valid depths, with about
/// half of its groups collapsed
fn random_list(dice: &mut Dice) -> Workspace {
    let count = u32::try_from(dice.below(8) + 2).unwrap();
    let cues = (1..=count)
        .scan(None::<(u8, bool)>, |above, id| {
            let allowed = above.map_or(0, |(depth, group)| depth + u8::from(group));
            let depth = u8::try_from(dice.below(usize::from(allowed) + 1)).unwrap();
            let is_group = dice.below(3) == 0;
            *above = Some((depth, is_group));
            Some(Cue {
                depth,
                collapsed: is_group && dice.below(2) == 0,
                ..if is_group { group(id) } else { audio(id) }
            })
        })
        .collect();
    workspace(cues)
}

fn shown_ids(workspace: &Workspace) -> Vec<u32> {
    let list = &workspace.lists()[0];
    list.groups()
        .shown()
        .into_iter()
        .map(|row| list.cues[row].id.0)
        .collect()
}

fn state(workspace: &Workspace) -> Vec<(u32, u8, bool)> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| (cue.id.0, cue.depth, cue.collapsed))
        .collect()
}

fn parents(workspace: &Workspace) -> Vec<(u32, Option<u32>)> {
    let list = &workspace.lists()[0];
    list.cues
        .iter()
        .map(|cue| (cue.id.0, list.group_of(cue.id).map(|group| group.id.0)))
        .collect()
}

fn block(workspace: &Workspace, id: u32) -> Vec<u32> {
    workspace.lists()[0]
        .with_members(&[CueId(id)])
        .iter()
        .map(|id| id.0)
        .collect()
}

fn hidden(workspace: &Workspace, id: u32) -> bool {
    !shown_ids(workspace).contains(&id)
}

fn pick(dice: &mut Dice, workspace: &Workspace) -> u32 {
    let shown = shown_ids(workspace);
    shown[dice.below(shown.len())]
}

#[test]
fn moving_a_row_moves_it_by_shown_rows_and_never_into_a_collapsed_group() {
    (0..600).for_each(|seed| {
        let mut dice = Dice(seed);
        let before = random_list(&mut dice);
        let (id, by) = (pick(&mut dice, &before), dice.below(7) as isize - 3);
        let after = before.clone().apply(moving(id, by));
        let rows = shown_ids(&before);
        let from = rows.iter().position(|&row| row == id).unwrap();
        let moving_block = block(&before, id);
        let mut rest: Vec<u32> = rows
            .iter()
            .copied()
            .filter(|row| !moving_block.contains(row))
            .collect();
        let to = from.saturating_add_signed(by).min(rest.len());
        let carried: Vec<u32> = rows
            .iter()
            .copied()
            .filter(|row| moving_block.contains(row))
            .collect();
        rest.splice(to..to, carried);
        let expected = rest;
        let what = format!("seed {seed}: {:?} move {id} by {by}", state(&before));
        assert_eq!(shown_ids(&after), expected, "{what}");
        assert!(!hidden(&after, id), "{what}");
        assert_eq!(block(&before, id), block(&after, id), "{what}");
        let kept = |parents: Vec<(u32, Option<u32>)>| {
            let moving = block(&before, id);
            parents
                .into_iter()
                .filter(|(cue, _)| !moving.contains(cue))
                .collect::<Vec<_>>()
        };
        assert_eq!(kept(parents(&before)), kept(parents(&after)), "{what}");
        let undone = after.clone().apply(Command::Undo);
        assert_eq!(state(&undone), state(&before), "undo, {what}");
        let redone = undone.apply(Command::Redo);
        assert_eq!(state(&redone), state(&after), "redo, {what}");
    });
}

#[test]
fn adding_and_pasting_land_beside_the_row_and_outside_a_collapsed_group() {
    (0..600).for_each(|seed| {
        let mut dice = Dice(seed);
        let before = random_list(&mut dice);
        let id = pick(&mut dice, &before);
        let rows = shown_ids(&before);
        let from = rows.iter().position(|&row| row == id).unwrap();
        let below = dice.below(2) == 0;
        let at = if below {
            Place::After(CueId(id))
        } else {
            Place::Before(CueId(id))
        };
        let command = match dice.below(2) {
            0 => add(0, Kind::Memo, at),
            _ => paste(vec![group(100), within(1, audio(101))], at),
        };
        let after = before.clone().apply(command);
        let new: Vec<u32> = ids(&after)
            .into_iter()
            .filter(|row| !ids(&before).contains(row))
            .collect();
        let mut expected = rows.clone();
        let spot = if below { from + 1 } else { from };
        expected.splice(spot..spot, new.clone());
        let what = format!("seed {seed}: {:?} at {at:?}", state(&before));
        assert!(!new.is_empty(), "{what}");
        assert_eq!(shown_ids(&after), expected, "{what}");
        let undone = after.clone().apply(Command::Undo);
        assert_eq!(state(&undone), state(&before), "undo, {what}");
        assert_eq!(
            state(&undone.apply(Command::Redo)),
            state(&after),
            "redo, {what}"
        );
    });
}

#[test]
fn deleting_indenting_and_outdenting_a_row_undo_and_redo_exactly() {
    (0..600).for_each(|seed| {
        let mut dice = Dice(seed);
        let before = random_list(&mut dice);
        let id = pick(&mut dice, &before);
        let command = match dice.below(3) {
            0 => delete(&[id]),
            1 => Command::Indent(vec![CueId(id)]),
            _ => Command::Outdent(vec![CueId(id)]),
        };
        let after = before.clone().apply(command.clone());
        let what = format!("seed {seed}: {:?} {command:?}", state(&before));
        let undone = after.clone().apply(Command::Undo);
        assert_eq!(state(&undone), state(&before), "undo, {what}");
        if let Command::Delete(_) = command {
            let gone = block(&before, id);
            assert!(ids(&after).iter().all(|row| !gone.contains(row)), "{what}");
            assert_eq!(ids(&after).len() + gone.len(), ids(&before).len(), "{what}");
        }
        assert_eq!(
            state(&undone.apply(Command::Redo)),
            state(&after),
            "redo, {what}"
        );
    });
}
