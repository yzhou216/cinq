// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Chain that one GO fires through groups, and how long a group's
//! action takes

use super::Groups;
use crate::back::{Advance, Cue, CueId, Kind, Problem, cue::widen};

impl<'a> Groups<'a> {
    /// Returns the cues one GO on `start` fires, each paired with its delay
    /// after the GO.  The chain follows auto-continue and auto-follow until
    /// it reaches a cue that waits for GO.  A group fires the cues that it
    /// holds along with itself, each once the pre-waits of the groups that
    /// hold it are over, and the chain goes on from the row below the group,
    /// as its own setting says.  A cue in a group goes on to no cue, since
    /// its group fires the cues beside it.  `find` looks up the cue that an
    /// identity names in any list, which tells a target in another list from
    /// one that is gone, as GO does.
    pub fn chain<'t>(
        &self,
        start: CueId,
        find: &dyn Fn(CueId) -> Option<&'t Cue>,
    ) -> Vec<(&'a Cue, f64)> {
        let from = self.position(start).unwrap_or(self.list.cues.len());
        let inside = self.depths.get(from).is_some_and(|&depth| depth > 0);
        std::iter::successors(Some((from, 0.0_f64)), |&(index, delay)| {
            let cue = self.list.cues.get(index)?;
            self.delay_after(cue, find)
                .filter(|_| !inside)
                .map(|gap| (self.extent(index).end, delay + gap))
        })
        .take_while(|&(index, _)| index < self.list.cues.len())
        .flat_map(|(index, delay)| self.fired_with(index, delay))
        .collect()
    }

    /// Returns the delay between a cue firing and it firing the next cue of
    /// the list, or `None` when the next cue waits for GO
    pub(in crate::back::cue) fn delay_after<'t>(
        &self,
        cue: &Cue,
        find: &dyn Fn(CueId) -> Option<&'t Cue>,
    ) -> Option<f64> {
        match cue.advance {
            Advance::Manual => None,
            Advance::Continue => Some(widen(cue.pre_wait.value()) + widen(cue.post_wait.value())),
            Advance::Follow if self.endless(cue) => None,
            Advance::Follow => Some(widen(cue.pre_wait.value()) + self.action_of(cue, find)),
        }
    }

    /// Returns the cue at `index` with the cues that it holds, each with its
    /// delay after a GO that fires the cue `delay` seconds after it
    fn fired_with(&self, index: usize, delay: f64) -> Vec<(&'a Cue, f64)> {
        // Groups that hold the row, each with its depth and its pre-wait,
        // which holds the row back as long as it lasts
        self.extent(index)
            .scan(Vec::<(u8, f64)>::new(), |groups, row| {
                let depth = self.depths[row];
                groups.retain(|&(above, _)| above < depth);
                let held = groups.iter().map(|&(_, wait)| wait).sum::<f64>();
                let cue = &self.list.cues[row];
                if cue.kind == Kind::Group {
                    groups.push((depth, widen(cue.pre_wait.value())));
                }
                Some((cue, delay + held))
            })
            .collect()
    }

    /// Returns how long the action of a cue takes, which for a group is
    /// until the last of the actions of the cues that it holds directly
    /// ends, each counted from the end of the pre-wait of the group, and
    /// none for a group that holds no cue
    pub fn action_of<'t>(&self, cue: &Cue, find: &dyn Fn(CueId) -> Option<&'t Cue>) -> f64 {
        if cue.kind != Kind::Group {
            return widen(cue.action());
        }
        self.held(cue)
            .filter(|held| self.plays(held, find))
            .map(|held| widen(held.pre_wait.value()) + self.action_of(held, find))
            .fold(0.0, f64::max)
    }

    /// Returns why a cue of the list cannot play, as [`Cue::problem_with`]
    /// tells, with the group that holds a start cue's target told by the
    /// list.  GO fires no cue that has a problem, such as a missing file or
    /// a target that the cue cannot take or that is gone.
    pub fn problem<'c, 't>(
        &self,
        cue: &'c Cue,
        find: impl Fn(CueId) -> Option<&'t Cue>,
    ) -> Option<Problem<'c>> {
        cue.problem_with(find, |target| self.holds(target.id, cue.id))
    }

    /// Returns whether GO fires a cue to play, which it does not for a cue
    /// with a problem.  A target of the list is found by its row, and only
    /// one that the list lacks goes to `find`, since a search of every list
    /// for each cue that a group holds would cost a view of a large show a
    /// pass over it for each of them.
    fn plays<'t>(&self, cue: &Cue, find: &dyn Fn(CueId) -> Option<&'t Cue>) -> bool {
        self.problem(cue, |id| self.cue(id).or_else(|| find(id)))
            .is_none()
    }

    /// Returns whether the action of a cue has no end, as that of a group
    /// has once a cue in it has none
    pub fn endless(&self, cue: &Cue) -> bool {
        if cue.kind == Kind::Group {
            self.held(cue).any(|held| self.endless(held))
        } else {
            cue.endless()
        }
    }

    /// Returns the cues that a group holds directly
    fn held(&self, group: &Cue) -> impl Iterator<Item = &'a Cue> {
        let (rows, depth) = self.position(group.id).map_or((0..0, 0), |index| {
            (self.extent(index), self.depths[index].saturating_add(1))
        });
        rows.skip(1)
            .filter(move |&row| self.depths[row] == depth)
            .map(|row| &self.list.cues[row])
    }
}
