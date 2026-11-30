// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Why cues cannot play, and the files of cues that have yet to load or
//! that could not be played

use std::{cell::LazyCell, collections::HashMap};

use crate::back::{Cue, CueId, Destination, Groups, Kind, Media, Problem, Workspace, osc};

impl Workspace {
    pub fn problem<'a>(&self, cue: &'a Cue) -> Option<Problem<'a>> {
        Self::problem_with(
            cue,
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
        Self::problem_with(
            cue,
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
        Self::problem_with(cue, find, |target| groups.holds(target.id, cue.id))
    }

    /// Returns why `cue` cannot play, finding the cue that it targets with
    /// `find` and telling with `within` whether it lies in the group `target`,
    /// so that a pass over all cues can look both up once for all of them.  A
    /// start cue that lies in the group that it starts cannot play, since the
    /// group would fire it again.
    fn problem_with<'a, 't>(
        cue: &'a Cue,
        find: impl Fn(CueId) -> Option<&'t Cue>,
        within: impl Fn(&Cue) -> bool,
    ) -> Option<Problem<'a>> {
        match cue.kind {
            Kind::Audio | Kind::Video | Kind::Picture => cue.file_problem(),
            Kind::Fade | Kind::Start | Kind::Stop | Kind::Pause | Kind::Devamp | Kind::GoTo => {
                match cue.target.and_then(find) {
                    Some(target) if !cue.can_target(target) => {
                        Some(if cue.kind == Kind::Devamp && target.id != cue.id {
                            Problem::NotAudioOrVideo
                        } else {
                            Problem::WrongTarget
                        })
                    }
                    Some(target)
                        if cue.kind == Kind::Start
                            && target.kind == Kind::Group
                            && within(target) =>
                    {
                        Some(Problem::InTarget)
                    }
                    Some(target) if cue.kind == Kind::Devamp && !target.loops() => {
                        Some(Problem::NotLooping)
                    }
                    Some(_) => None,
                    None => Some(Problem::NoTarget),
                }
            }
            Kind::Network if Destination::parse(&cue.destination).is_none() => {
                Some(if Destination::port_is_bad(&cue.destination) {
                    Problem::BadPort
                } else {
                    Problem::NoDestination
                })
            }
            Kind::Network if osc::packet(&cue.message).is_none() => {
                Some(if osc::has_open_quote(&cue.message) {
                    Problem::OpenQuote
                } else {
                    Problem::NoMessage
                })
            }
            Kind::Light | Kind::Network | Kind::Group | Kind::Wait | Kind::Memo => None,
        }
    }

    /// Returns the cues that cannot play, each with why, as `problem` tells.
    /// The cues that cues target and the groups of each list are worked out
    /// once, and only when a cue needs them, rather than once for each cue.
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
                        Self::problem_with(
                            cue,
                            |id| by_id.get(&id).copied(),
                            |target| groups.holds(target.id, cue.id),
                        )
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
        self.files_where(|media| *media != Media::Unloaded)
            .filter(|cue| self.active_of(cue.id).is_none())
    }

    fn files_where(&self, test: fn(&Media) -> bool) -> impl Iterator<Item = &Cue> {
        self.cues()
            .filter(move |cue| cue.kind.has_file() && test(&cue.media) && cue.file_name().is_some())
    }
}
