// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cues that start cues reach, which the audio and video outputs make ready
//! ahead on every message of the interface, ticks included

use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use crate::back::{Cue, CueId, CueList, Groups, Kind, Workspace};

/// Cues, each with the seconds until it fires
type Fired<'a> = Vec<(&'a Cue, f32)>;

/// Soonest delay of each cue in `fired`
fn soonest(fired: &[(&Cue, f32)]) -> HashMap<CueId, f32> {
    fired
        .iter()
        .map(|&(cue, delay)| (cue.id, delay))
        .into_grouping_map()
        .fold(f32::INFINITY, |sooner, _, delay| sooner.min(delay))
}

/// Workspace with what a search of start cues looks up worked out once: the
/// groups of each list, the list and row of each cue, and the runs that are
/// paused, so that the search takes no scan of the cues for each cue that it
/// reaches
struct Reach<'a> {
    groups: Vec<Groups<'a>>,
    /// List of each cue, with the cue, where the first cue of an identity is
    /// the one found, as for [`Workspace::cue`]
    found: HashMap<CueId, (usize, &'a Cue)>,
    paused: HashSet<CueId>,
}

impl<'a> Reach<'a> {
    fn of(workspace: &'a Workspace) -> Self {
        Self {
            groups: workspace.lists.iter().map(CueList::groups).collect(),
            found: workspace
                .lists
                .iter()
                .enumerate()
                .rev()
                .flat_map(|(list, cues)| {
                    cues.cues.iter().rev().map(move |cue| (cue.id, (list, cue)))
                })
                .collect(),
            paused: workspace
                .active
                .iter()
                .unique_by(|run| run.id)
                .filter(|run| run.paused)
                .map(|run| run.id)
                .collect(),
        }
    }

    fn cue(&self, id: CueId) -> Option<&'a Cue> {
        self.found.get(&id).map(|&(_, cue)| cue)
    }

    /// Returns the chain that fires from `start` in list `list`, without the
    /// cues that cannot play
    fn chain(&self, list: usize, start: CueId) -> Fired<'a> {
        let groups = &self.groups[list];
        groups
            .chain(start, &|id| self.cue(id))
            .into_iter()
            .filter(|(cue, _)| Workspace::problem_among(groups, cue, |id| self.cue(id)).is_none())
            .collect()
    }

    /// Returns the chain that a start cue on `target` fires
    fn chain_of(&self, target: CueId) -> Fired<'a> {
        self.found
            .get(&target)
            .map(|&(list, _)| self.chain(list, target))
            .unwrap_or_default()
    }

    /// Returns the cues of `fired`, each with the seconds until it fires,
    /// together with those that the start cues among them fire, and those
    /// that the start cues among these fire in turn.  A cue that a round
    /// reaches sooner takes the delay in its place, so that a round costs
    /// only as much as the cues that it reaches.
    fn reached(&self, fired: Fired<'a>) -> Fired<'a> {
        let mut best = soonest(&fired);
        let mut places = HashMap::<CueId, Vec<usize>>::new();
        fired
            .iter()
            .enumerate()
            .for_each(|(row, (cue, _))| places.entry(cue.id).or_default().push(row));
        let mut all = fired.clone();
        let mut news = fired;
        while let Some(started) = self.round(&best, &news) {
            started.iter().for_each(|&(cue, delay)| {
                match places.get(&cue.id) {
                    Some(rows) => rows.iter().for_each(|&row| all[row].1 = delay),
                    None => {
                        places.insert(cue.id, vec![all.len()]);
                        all.push((cue, delay));
                    }
                }
                best.insert(cue.id, delay);
            });
            news = started;
        }
        all
    }

    /// Returns the cues that the start cues among `news` reach, each with
    /// its soonest delay, or none once they reach nothing new or sooner than
    /// the cues that `best` tells the delay of
    fn round(&self, best: &HashMap<CueId, f32>, news: &[(&'a Cue, f32)]) -> Option<Fired<'a>> {
        let targets: Vec<(&Cue, f32)> = news
            .iter()
            .filter(|(cue, _)| cue.kind == Kind::Start)
            .filter_map(|&(cue, delay)| {
                Some((self.cue(cue.target?)?, delay + cue.pre_wait.value()))
            })
            .filter(|(target, _)| !self.paused.contains(&target.id))
            .collect();
        // Start cues of one round often share a target, whose chain is the same
        let chains: HashMap<CueId, Fired<'a>> = targets
            .iter()
            .unique_by(|(target, _)| target.id)
            .map(|(target, _)| (target.id, self.chain_of(target.id)))
            .collect();
        let found: Fired<'a> = targets
            .iter()
            .flat_map(|&(target, acts)| {
                chains[&target.id]
                    .iter()
                    .map(move |&(cue, delay)| (cue, acts + delay))
            })
            .filter(|(cue, delay)| best.get(&cue.id).is_none_or(|sooner| delay < sooner))
            .collect();
        // A cue that several start cues reach fires at the soonest of them
        let sooner = soonest(&found);
        let started: Fired<'a> = found
            .iter()
            .unique_by(|(cue, _)| cue.id)
            .map(|&(cue, _)| (cue, sooner[&cue.id]))
            .collect();
        (!started.is_empty()).then_some(started)
    }
}

impl Workspace {
    /// Returns the cues of `fired`, each with the seconds until it fires,
    /// together with those that the start cues among them fire, and those
    /// that the start cues among these fire in turn.  A start cue whose
    /// target is paused fires nothing, since it resumes the target.  A cue
    /// that a later round reaches sooner than an earlier one did takes the
    /// sooner delay and keeps its place, so that start cues that start each
    /// other end the search, as delays only fall.  The rounds go in a loop
    /// and each expands only the cues that the round before added or sped
    /// up, so that a chain of any length takes no more stack and each start
    /// cue is expanded once for each delay that it has.  Each round takes
    /// time in proportion to the cues that it reaches.
    pub fn reached<'a>(&'a self, fired: Vec<(&'a Cue, f32)>) -> Vec<(&'a Cue, f32)> {
        Reach::of(self).reached(fired)
    }

    /// Returns the cues that may fire without the operator, through the
    /// start cues that have fired and have yet to act, or with the next GO
    /// of a list, through its start cues as well, each with the seconds
    /// until it fires, from now or from that GO, so that the audio and video
    /// outputs can make them ready ahead
    pub(in crate::back) fn ahead(&self) -> Vec<(&Cue, f32)> {
        let reach = Reach::of(self);
        let starting = self
            .active
            .iter()
            .filter(|active| !active.started)
            .filter_map(|active| {
                let cue = reach.cue(active.id).filter(|cue| cue.kind == Kind::Start)?;
                Some((cue, (-active.elapsed) as f32))
            })
            .collect();
        let next = self.lists.iter().enumerate().flat_map(|(index, list)| {
            let go = list
                .standby
                .into_iter()
                .flat_map(|standby| reach.chain(index, standby))
                .collect();
            reach.reached(go)
        });
        reach.reached(starting).into_iter().chain(next).collect()
    }
}
