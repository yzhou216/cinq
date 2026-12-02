// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Why cues cannot play, and the files of cues that have yet to load or
//! that could not be played

use std::{cell::LazyCell, collections::HashMap};

use crate::back::{Cue, CueId, Groups, IdMap, Media, Problem, Workspace};

impl Workspace {
    pub fn problem<'a>(&self, cue: &'a Cue) -> Option<Problem<'a>> {
        cue.problem_with(
            |id| self.cue(id),
            |target| {
                self.list_holding(cue.id)
                    .is_some_and(|list| list.groups().holds(target.id, cue.id))
            },
        )
    }

    /// Returns why `cue` cannot play, as `problem` tells, where `groups` are
    /// those of the list that holds `cue`.  They find a target of that list,
    /// and the group that holds `cue`, without a scan of every cue, which a
    /// view of a long list needs for each of its cues.
    pub fn problem_in<'a>(&self, groups: &Groups, cue: &'a Cue) -> Option<Problem<'a>> {
        cue.problem_with(
            |id| {
                groups
                    .position(id)
                    .and_then(|row| groups.list().cues.get(row))
                    .or_else(|| self.cue(id))
            },
            |target| groups.holds(target.id, cue.id),
        )
    }

    /// Returns why `cue` cannot play, as `problem` tells, where `groups` are
    /// those of the list that holds `cue` and `find` looks up the cue that
    /// an identity names, so that a search that asks for many cues pays for
    /// neither a scan of the cues nor a walk of the list for each
    pub(in crate::back::workspace) fn problem_among<'a, 't>(
        groups: &Groups,
        cue: &'a Cue,
        find: impl Fn(CueId) -> Option<&'t Cue>,
    ) -> Option<Problem<'a>> {
        cue.problem_with(find, |target| groups.holds(target.id, cue.id))
    }

    /// Returns the cues that cannot play, each with why, as `problem` tells,
    /// but not those whose file only waits to load, which is no fault.  The
    /// cues that cues target and the groups of each list are worked out once,
    /// and only when a cue needs them, rather than once for each cue.
    pub fn problems(&self) -> impl Iterator<Item = (&Cue, Problem<'_>)> {
        // Where several cues share an identity, the first is the one found
        let by_id = LazyCell::new(|| {
            self.lists
                .iter()
                .rev()
                .flat_map(|list| list.cues.iter().rev())
                .map(|cue| (cue.id, cue))
                .collect::<HashMap<CueId, &Cue>>()
        });
        self.lists
            .iter()
            .flat_map(|list| {
                let groups = LazyCell::new(|| list.groups());
                list.cues
                    .iter()
                    .filter_map(|cue| {
                        cue.problem_with(
                            |id| by_id.get(&id).copied(),
                            |target| groups.holds(target.id, cue.id),
                        )
                        .filter(|problem| *problem != Problem::NotLoaded)
                        .map(|problem| (cue, problem))
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
            .into_iter()
    }

    pub fn unloaded(&self) -> impl Iterator<Item = &Cue> {
        self.files_where(|media| *media == Media::Unloaded)
    }

    /// Returns the audio, video, and picture cues whose file has been read
    /// and whose cue is not running, to look at again, since the file may
    /// have changed, or gone, or come back.  A running cue keeps playing
    /// from the file that it opened, and the next look finds what became of
    /// it.
    pub fn to_recheck(&self) -> impl Iterator<Item = &Cue> {
        // Looked up in a set, as a scan of the runs for each cue would make a
        // show of thousands of cues take as many passes
        let running: IdMap<()> = self.active.iter().map(|active| (active.id, ())).collect();
        self.files_where(|media| *media != Media::Unloaded)
            .filter(move |cue| !running.contains_key(&cue.id))
    }

    fn files_where(&self, test: fn(&Media) -> bool) -> impl Iterator<Item = &Cue> {
        self.cues()
            .filter(move |cue| cue.kind.has_file() && test(&cue.media) && cue.file_name().is_some())
    }
}
