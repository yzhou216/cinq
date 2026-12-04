// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use itertools::Itertools;

use super::*;

type Fired<'a> = Vec<(&'a Cue, f64)>;

/// Source of the same pseudo-random numbers for the same seed
struct Dice(u64);

impl Dice {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u32::try_from(self.0 >> 40).unwrap() % bound
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(u32::try_from(from.len()).unwrap()) as usize]
    }
}

fn random_cue(dice: &mut Dice, id: u32, total: u32) -> Cue {
    let cue = match dice.below(10) {
        0..=2 => audio(id),
        3..=4 => continuing_after(id, dice.pick(&[0.0, 1.0, 2.0])),
        5..=7 => start_cue(id, 1 + dice.below(total + 1)),
        8 => group(id),
        _ => continued(start_cue(id, 1 + dice.below(total + 1))),
    };
    within(
        dice.pick(&[0, 0, 1, 2]),
        Cue {
            pre_wait: dice.pick(&[0.0_f32, 0.5, 1.0]).into(),
            ..cue
        },
    )
}

fn random_show(dice: &mut Dice) -> Workspace {
    let sizes: Vec<u32> = (0..=dice.below(3)).map(|_| 1 + dice.below(12)).collect();
    let total: u32 = sizes.iter().sum();
    let starts: Vec<u32> = sizes
        .iter()
        .scan(0, |before, size| {
            *before += size;
            Some(*before - size)
        })
        .collect();
    let lists: Vec<Vec<Cue>> = sizes
        .iter()
        .zip(starts)
        .map(|(&size, before)| {
            (1..=size)
                .map(|row| random_cue(dice, before + row, total))
                .collect()
        })
        .collect();
    let list_count = u32::try_from(sizes.len()).unwrap();
    let played = (0..dice.below(4)).fold(lists_of(lists), |workspace, _| {
        let list = dice.below(list_count) as usize;
        workspace
            .apply(Command::Go { list })
            .apply(Command::Tick(f64::from(dice.below(3)) * 0.4))
    });
    match dice.below(3) {
        0 => played.apply(Command::Pause(true)),
        _ => played,
    }
}

fn chain_of(workspace: &Workspace, target: CueId) -> Fired<'_> {
    workspace
        .list_holding(target)
        .into_iter()
        .flat_map(|list| list.chain(target, &|id| workspace.cue(id)))
        .filter(|(cue, _)| workspace.problem(cue).is_none())
        .collect()
}

/// Returns the cues that the search of earlier cinq reached, which scanned every
/// cue for each cue that it reached
fn reached<'a>(workspace: &'a Workspace, fired: Fired<'a>) -> Fired<'a> {
    std::iter::successors(Some((fired.clone(), fired)), |(fired, news)| {
        reached_once(workspace, fired, news)
    })
    .last()
    .map(|(fired, _)| fired)
    .unwrap_or_default()
}

fn reached_once<'a>(
    workspace: &'a Workspace,
    fired: &[(&'a Cue, f64)],
    news: &[(&'a Cue, f64)],
) -> Option<(Fired<'a>, Fired<'a>)> {
    let found: Vec<(&Cue, f64)> = news
        .iter()
        .filter(|(cue, _)| cue.kind == Kind::Start)
        .filter_map(|&(cue, delay)| {
            Some((
                workspace.target(cue)?,
                delay + f64::from(cue.pre_wait.value()),
            ))
        })
        .filter(|(target, _)| !workspace.active_of(target.id).is_some_and(|run| run.paused))
        .flat_map(|(target, acts)| {
            chain_of(workspace, target.id)
                .into_iter()
                .map(move |(cue, delay)| (cue, acts + delay))
        })
        .filter(|(cue, delay)| {
            fired
                .iter()
                .all(|(old, sooner)| old.id != cue.id || delay < sooner)
        })
        .collect();
    let started: Vec<(&Cue, f64)> = found
        .iter()
        .unique_by(|(cue, _)| cue.id)
        .map(|&(cue, _)| {
            let soonest = found
                .iter()
                .filter(|(other, _)| other.id == cue.id)
                .map(|&(_, delay)| delay)
                .fold(f64::INFINITY, f64::min);
            (cue, soonest)
        })
        .collect();
    if started.is_empty() {
        return None;
    }
    let sooner = |cue: &Cue| started.iter().find(|(other, _)| other.id == cue.id);
    let kept = fired
        .iter()
        .map(|&(cue, delay)| (cue, sooner(cue).map_or(delay, |&(_, soonest)| soonest)));
    let added = started
        .iter()
        .filter(|(cue, _)| fired.iter().all(|(old, _)| old.id != cue.id))
        .copied();
    let all = kept.chain(added).collect();
    Some((all, started))
}

fn ahead_before(workspace: &Workspace) -> Fired<'_> {
    let starting = workspace
        .active()
        .iter()
        .filter(|active| !active.started)
        .filter_map(|active| {
            let cue = workspace
                .cue(active.id)
                .filter(|cue| cue.kind == Kind::Start)?;
            Some((cue, -active.elapsed))
        })
        .collect();
    let next = workspace
        .lists()
        .iter()
        .flat_map(|list| reached(workspace, workspace.next_go(list).collect()));
    reached(workspace, starting)
        .into_iter()
        .chain(next)
        .collect()
}

fn readings(fired: Fired<'_>) -> Vec<(u32, f64)> {
    fired
        .into_iter()
        .map(|(cue, delay)| (cue.id.0, delay))
        .collect()
}

#[test]
fn cues_reached_and_ahead_are_those_that_the_scan_of_every_cue_finds() {
    let reaching: usize = (0..400)
        .map(|seed| {
            let workspace = random_show(&mut Dice(seed));
            let ids: Vec<CueId> = workspace.cues().map(|cue| cue.id).collect();
            ids.iter().for_each(|&id| {
                let fired = chain_of(&workspace, id);
                assert_eq!(
                    readings(workspace.reached(fired.clone())),
                    readings(reached(&workspace, fired)),
                    "seed {seed}, start on {id:?}"
                );
            });
            assert_eq!(
                readings(workspace.ahead()),
                readings(ahead_before(&workspace)),
                "seed {seed}, ahead"
            );
            workspace.ahead().len()
        })
        .sum();
    assert!(reaching > 400, "the random shows reach {reaching} cues");
}
