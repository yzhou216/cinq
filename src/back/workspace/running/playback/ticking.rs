// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Clock of playback: ticks, the drift of a sound, and the effects of cues
//! that begin

use super::super::active::Effect;
use crate::back::{Active, CueId, Workspace};

impl Workspace {
    pub(in crate::back::workspace) fn tick(self, seconds: f64) -> Self {
        let held = self.active_where(|active| active.paused);
        self.with_each_active(|active| active.advanced_unless_held(seconds, &held))
            .respanned()
            .started()
            .respanned()
            .dimmed()
            .without_finished()
    }

    /// Moves the clock of the run `run` of a cue toward the time its sound
    /// has reached, and those of the runs that it would start by as much,
    /// so that its chain stays with what is heard
    pub(in crate::back::workspace) fn heard(self, cue: CueId, run: u32, played: f64) -> Self {
        let Some(by) = self
            .active_of(cue)
            .filter(|active| active.run == run)
            .map(|active| active.drift(played))
        else {
            return self;
        };
        let following = self.followers(run);
        self.with_active_where(
            |active| active.run == run || following.contains(&active.run),
            |active| active.shifted(by),
        )
    }

    /// Begins the action of every cue whose pre-wait is over.  Audio, video,
    /// and picture cues need nothing here, since making sound and pictures
    /// is the job of the audio and video output.
    fn started(self) -> Self {
        let due = self.active_where(Active::due);
        due.into_iter()
            .fold(self.with_each_active(Active::begun), Self::with_effect_of)
    }

    /// Carries out the effect of cue `id`, unless an effect earlier in the
    /// same tick has stopped the cue or a start cue has fired it again,
    /// which leaves its action to the next tick.  A fade acts only on a
    /// target that is playing, takes over from a fade already on it only
    /// where [`Fade::yields_to`](super::super::active::Fade::yields_to)
    /// allows, and starts as far along as the tick has passed the end of the
    /// pre-wait.
    fn with_effect_of(self, id: CueId) -> Self {
        let Some(fired) = self.active_of(id).filter(|active| active.started).copied() else {
            return self;
        };
        match fired.effect {
            Effect::Fade { target, fade } => self.with_active(target, |active| {
                if active.fadable_by(&fade) {
                    active.under(fade).faded(fired.played())
                } else {
                    active
                }
            }),
            Effect::Stop(target) => self.stopped(target),
            Effect::Start(target) => self.started_cue(target, fired.played()),
            Effect::Pause(target) => self.held(target),
            Effect::Devamp(target) => self.devamped(target),
            Effect::GoTo(target) => self.moved_to(target),
            Effect::Light => self.lit(fired.id, fired.run),
            Effect::Send => self.sent_by(fired.id),
            Effect::Sound(_)
            | Effect::Video { .. }
            | Effect::Picture
            | Effect::Group { .. }
            | Effect::Nothing => self,
        }
    }

    /// Drops the cues that have finished, and the groups that hold no cue
    /// with a run.  A cue that a fade has faded out stops as a stopped cue
    /// does, which also cancels the rest of its chain that it has yet to
    /// start.
    fn without_finished(self) -> Self {
        let faded_out = self.active_where(Active::faded_out);
        faded_out
            .into_iter()
            .fold(self, Self::stopped)
            .without_active_where(Active::finished)
            .without_ended_groups()
    }
}
