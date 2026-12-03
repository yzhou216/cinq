// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Why a cue cannot play, whatever it targets

use super::{Cue, CueId, Kind, Problem};
use crate::back::{Destination, osc};

impl Cue {
    /// Returns why the cue cannot play, finding the cue that it targets
    /// with `find` and telling with `within` whether it lies in the group
    /// `target`, so that a pass over all cues can look both up once for all
    /// of them.  A start cue that lies in the group that it starts cannot
    /// play, since the group would fire it again.
    pub(in crate::back) fn problem_with<'a, 't>(
        &'a self,
        find: impl Fn(CueId) -> Option<&'t Cue>,
        within: impl Fn(&Cue) -> bool,
    ) -> Option<Problem<'a>> {
        match self.kind {
            Kind::Audio | Kind::Video | Kind::Picture => self.file_problem(),
            Kind::Fade | Kind::Start | Kind::Stop | Kind::Pause | Kind::Devamp | Kind::GoTo => {
                self.target_problem(self.target.and_then(find), within)
            }
            Kind::Network => self.network_problem(),
            Kind::Light | Kind::Group | Kind::Wait | Kind::Memo => None,
        }
    }

    /// Returns why the cue cannot act on `target`, the cue that it names, or
    /// none for a cue that names no cue or one that is gone
    fn target_problem(
        &self,
        target: Option<&Cue>,
        within: impl Fn(&Cue) -> bool,
    ) -> Option<Problem<'static>> {
        match target {
            None => Some(Problem::NoTarget),
            Some(target) if !self.can_target(target) => {
                Some(if self.kind == Kind::Devamp && target.id != self.id {
                    Problem::NotAudioOrVideo
                } else {
                    Problem::WrongTarget
                })
            }
            Some(target)
                if self.kind == Kind::Start && target.kind == Kind::Group && within(target) =>
            {
                Some(Problem::InTarget)
            }
            Some(target) if self.kind == Kind::Devamp && !target.loops() => {
                Some(Problem::NotLooping)
            }
            Some(_) => None,
        }
    }

    /// Returns why a network cue has nothing to send, or nowhere to send it
    fn network_problem(&self) -> Option<Problem<'static>> {
        if Destination::parse(&self.destination).is_none() {
            Some(if Destination::port_is_bad(&self.destination) {
                Problem::BadPort
            } else {
                Problem::NoDestination
            })
        } else if osc::packet(&self.message).is_none() {
            Some(if osc::has_open_quote(&self.message) {
                Problem::OpenQuote
            } else {
                Problem::NoMessage
            })
        } else {
            None
        }
    }
}
