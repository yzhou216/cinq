// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules of playback: GO, the clock, fades, pauses, and panics

mod ticking;

use std::path::PathBuf;

use super::{
    active::Fade,
    group_runs::{started_by, waiting_for_ends},
};
use crate::back::{Active, Cue, CueId, CueList, SILENCE, Workspace};

/// Length in seconds of the fade-out that a panic starts
pub(in crate::back::workspace) const PANIC_FADE: f64 = 1.0;

impl Workspace {
    /// Returns the cues that the next GO of `list` fires, each with its
    /// delay after the GO: the chain from standby, without the cues that
    /// cannot play
    pub fn next_go<'a>(&'a self, list: &'a CueList) -> impl Iterator<Item = (&'a Cue, f32)> {
        list.standby
            .into_iter()
            .flat_map(move |standby| self.chain_from(list, standby))
    }

    /// Returns the chain that fires from `start`, without the cues that
    /// cannot play
    pub(super) fn chain_from<'a>(
        &'a self,
        list: &'a CueList,
        start: CueId,
    ) -> impl Iterator<Item = (&'a Cue, f32)> {
        list.chain(start, &|id| self.cue(id))
            .filter(move |(cue, _)| self.problem(cue).is_none())
    }

    /// Returns the cues of [`Workspace::ahead`] that name a file, each with
    /// its file, which the video output makes ready ahead
    pub(in crate::back) fn upcoming(&self) -> impl Iterator<Item = (&Cue, PathBuf)> {
        self.ahead()
            .into_iter()
            .filter_map(|(cue, _)| Some((cue, self.path(cue)?)))
    }

    /// Fires the standby cue of `list` together with its chain, then moves
    /// standby to the first cue after the chain.  Cues in the chain that
    /// cannot play are skipped, and cues that are already running restart,
    /// which cancels the cues that their old runs had yet to start.
    pub(in crate::back::workspace) fn go(self, list: usize) -> Self {
        let Some((start, standby)) = self.lists.get(list).and_then(|cues| {
            let start = cues.standby?;
            let end = cues.chain(start, &|id| self.cue(id)).last()?.0.id;
            Some((start, cues.after(end)))
        }) else {
            return self;
        };
        self.with_standby(list, standby)
            .played_from(list)
            .fired(list, start, 0.0)
            .tick(0.0)
    }

    /// Fires the chain that starts at `start` in `list`, each cue started
    /// by the run that [`started_by`] tells, as runs `offset` seconds along.
    /// Cues that are already running restart.
    pub(super) fn fired(self, list: usize, start: CueId, offset: f64) -> Self {
        let fired: Vec<Active> = self
            .lists
            .get(list)
            .into_iter()
            .flat_map(|cues| {
                let groups = cues.groups();
                let chain: Vec<(&Cue, f32, u32)> = self
                    .chain_from(cues, start)
                    .zip(self.next_run..)
                    .map(|((cue, delay), run)| (cue, delay, run))
                    .collect();
                let runs: Vec<(CueId, u32)> =
                    chain.iter().map(|&(cue, _, run)| (cue.id, run)).collect();
                let spanned: Vec<(&Cue, Active)> = chain
                    .into_iter()
                    .zip(started_by(&groups, &runs))
                    .map(|((cue, delay, run), after)| {
                        let span = Active::new(cue, run, after, delay.into()).spanning(
                            groups.action_of(cue, &|id| self.cue(id)).into(),
                            groups.endless(cue),
                        );
                        (cue, span)
                    })
                    .collect();
                waiting_for_ends(&groups, &spanned)
                    .into_iter()
                    .map(|run| run.advanced(offset))
                    .collect::<Vec<_>>()
            })
            .collect();
        let next_run = fired.last().map_or(self.next_run, |active| active.run + 1);
        let workspace = fired
            .iter()
            .fold(self, |workspace, cue| workspace.restarted(cue.id));
        Self {
            active: workspace.active.into_iter().chain(fired).collect(),
            next_run,
            ..workspace
        }
    }

    pub(in crate::back::workspace) fn panic(self) -> Self {
        let fading = self
            .active
            .iter()
            .any(|active| active.fade.is_some_and(|fade| fade.by.is_none()));
        let fade = Fade {
            by: None,
            to: SILENCE,
            remaining: PANIC_FADE,
            length: PANIC_FADE,
            then_stop: true,
            opacity: 1.0,
        };
        // A group that has begun lasts while the cues it holds fade out, and
        // one that waits out its pre-wait goes as any waiting cue does
        self.without_active_where(|active| {
            fading || active.paused || !(active.playing() || (active.holds() && active.started))
        })
        .with_active_where(|active| !active.holds(), |active| active.under(fade))
        .without_ended_groups()
    }

    pub(in crate::back::workspace) fn paused(self, paused: bool) -> Self {
        self.with_each_active(|active| Active { paused, ..active })
    }
}
