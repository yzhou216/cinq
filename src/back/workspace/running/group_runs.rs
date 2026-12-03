// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules of the run of a group: which cues it holds, which runs start
//! which, and when it ends

use crate::back::{Active, Advance, Cue, CueId, Groups, Kind, Workspace};

impl Workspace {
    /// Returns a cue together with the cues that it holds, at any depth,
    /// which are none for a cue that is no group
    pub(super) fn with_members(&self, id: CueId) -> Vec<CueId> {
        self.list_holding(id)
            .map_or_else(|| vec![id], |list| list.with_members(&[id]))
    }

    /// Sets the span of each run of a group by the runs of the cues that
    /// the group holds, at any depth, as they are now, so that a group
    /// reads the time left of a cue in it that GO fired again, that a pause
    /// holds, or that a devamp cue let go on.  The runs that wait for the
    /// end of a group take their clocks from the time that it has left, in
    /// the order that GO fired the groups, since the end of one may set
    /// when another begins.
    pub(in crate::back::workspace) fn respanned(self) -> Self {
        let groups: Vec<u32> = self
            .active
            .iter()
            .filter(|group| group.holds())
            .map(|group| group.run)
            .collect();
        groups.into_iter().fold(self, Self::respanned_run)
    }

    fn respanned_run(self, run: u32) -> Self {
        let Some(group) = self.active.iter().find(|group| group.run == run) else {
            return self;
        };
        let spanned = group.spanned_by(self.runs_held_by(group.id));
        let left = spanned.left();
        self.with_each_active(|active| {
            if active.run == run {
                spanned
            } else {
                active.waiting_out(run, left)
            }
        })
    }

    /// Returns the runs of the cues that a group holds, at any depth, apart
    /// from those of groups, which have the span of their own
    fn runs_held_by(&self, group: CueId) -> Vec<&Active> {
        self.with_members(group)
            .into_iter()
            .skip(1)
            .filter_map(|member| self.active_of(member))
            .filter(|member| !member.holds())
            .collect()
    }

    /// Drops the runs of groups whose actions have begun and whose cues
    /// have no run left.  Ending a group stops nothing.  A group that holds
    /// groups ends once theirs have, so the search goes on until it finds no
    /// more.
    pub(super) fn without_ended_groups(self) -> Self {
        let ended = self.ended_groups();
        if ended.is_empty() {
            self
        } else {
            self.without_active_where(|active| ended.contains(&active.id))
                .without_ended_groups()
        }
    }

    /// Drops the runs of groups as [`Workspace::without_ended_groups`] does
    /// after a stop.  As the stop of any cue does, it also cancels the cues
    /// that the run of each group would start.
    pub(super) fn without_stopped_groups(self) -> Self {
        let ended = self.ended_groups();
        if ended.is_empty() {
            self
        } else {
            ended
                .iter()
                .fold(self, |workspace, &id| workspace.without_followers_of(id))
                .without_active_where(|active| ended.contains(&active.id))
                .without_stopped_groups()
        }
    }

    /// Returns the groups whose actions have begun and whose cues have no
    /// run left
    fn ended_groups(&self) -> Vec<CueId> {
        self.active_where(|active| {
            active.holds()
                && active.started
                && self
                    .with_members(active.id)
                    .iter()
                    .skip(1)
                    .all(|&member| self.active_of(member).is_none())
        })
    }
}

/// Returns the run that starts each run of a chain, given in the order of
/// the chain.  A cue that a group holds directly is started by the run of
/// that group, and any other cue by the run of the cue before it that no
/// group holds, which for the cue after a group is the group.
pub(super) fn started_by(groups: &Groups, chain: &[(CueId, u32)]) -> Vec<Option<u32>> {
    chain
        .iter()
        .scan(None, |before: &mut Option<u32>, &(id, run)| {
            let group = groups.group_of(id).and_then(|group| {
                chain
                    .iter()
                    .find(|&&(held, _)| held == group.id)
                    .map(|&(_, run)| run)
            });
            let after = group.or(*before);
            *before = group.is_none().then_some(run).or(*before);
            Some(after)
        })
        .collect()
}

/// Returns the runs of a chain, each set to wait for the end of the nearest
/// group before it that follows, no group holds, and does not hold it, since
/// the cue after such a group fires once the group ends.  The cues that a
/// group holds wait for the group before it in turn, as they begin along
/// with the group.
pub(super) fn waiting_for_ends(groups: &Groups, chain: &[(&Cue, Active)]) -> Vec<Active> {
    chain
        .iter()
        .enumerate()
        .map(|(at, &(cue, run))| {
            chain[..at]
                .iter()
                .rev()
                .find(|(before, _)| {
                    before.kind == Kind::Group
                        && before.advance == Advance::Follow
                        && groups.group_of(before.id).is_none()
                        && !groups.holds(before.id, cue.id)
                })
                .map_or(run, |(_, group)| run.behind(group))
        })
        .collect()
}
