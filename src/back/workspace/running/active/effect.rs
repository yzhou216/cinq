// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a fired cue does once its pre-wait is over, and the fades that fade
//! cues and panics make on the level of another cue

use crate::back::{Clip, CueId, SILENCE, Shown};

/// Length in seconds of the fade-out that a panic starts
pub(in crate::back::workspace) const PANIC_FADE: f64 = 1.0;

/// Change to the level of an audio or video cue that a fade cue or a panic
/// makes, which also fades out the picture of a video or picture cue that
/// it stops
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// Fade cue making the change, or `None` for a panic
    pub(in crate::back::workspace::running) by: Option<CueId>,
    /// Level in dB the fade ends at
    pub(in crate::back::workspace) to: f32,
    /// Seconds until the fade ends
    pub(in crate::back::workspace) remaining: f64,
    /// Seconds that the whole fade takes
    pub(in crate::back::workspace::running) length: f64,
    /// Whether the faded cue stops once the fade ends, as it does for a panic
    /// and for a fade cue set to stop its target
    pub(in crate::back::workspace) then_stop: bool,
    /// Opacity of the picture of the faded cue as the fade starts, which is
    /// less than whole where the fade takes over from one that stops the
    /// cue, so that the picture fades on from where it was
    pub(in crate::back::workspace::running) opacity: f32,
}

impl Fade {
    /// Returns the fade that a panic makes on every cue it hits, which no
    /// fade cue makes, and which stops the cue once it ends
    pub(in crate::back::workspace::running) fn panic() -> Self {
        Self {
            by: None,
            to: SILENCE,
            remaining: PANIC_FADE,
            length: PANIC_FADE,
            then_stop: true,
            opacity: 1.0,
        }
    }

    /// Returns whether a panic makes the fade, and not a fade cue
    pub(in crate::back::workspace::running) fn panics(&self) -> bool {
        self.by.is_none()
    }

    /// Returns whether a newer fade may take over from this one.  Nothing
    /// takes over from a panic, and only a fade that stops the cue takes
    /// over from another that stops it, so that no fade brings back a cue
    /// on its way out.
    pub(in crate::back::workspace::running) fn yields_to(&self, newer: &Fade) -> bool {
        !self.panics() && (newer.then_stop || !self.then_stop)
    }

    /// Returns the share of the fade that has yet to run, from one as it
    /// starts to none once it ends.  A fade that takes no time ends as it
    /// starts.
    pub(super) fn left(&self) -> f64 {
        if self.length > 0.0 {
            (self.remaining / self.length).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back::workspace::running) enum Effect {
    /// Plays a clip of the sound file of an audio cue
    Sound(Clip),
    /// Plays a clip of the file of a video cue: its picture, along with its
    /// sound when the file holds any
    Video { clip: Clip, sound: bool },
    /// Shows the picture file of a picture cue, until something stops it
    Picture,
    /// Makes a fade on the level of a cue
    Fade { target: CueId, fade: Fade },
    /// Fades instruments to the levels of a light cue
    Light,
    /// Stops a cue
    Stop(CueId),
    /// Fires a cue with its chain, or resumes it where it is paused
    Start(CueId),
    /// Pauses a cue with the cues that it would start
    Pause(CueId),
    /// Lets a cue that loops leave its loop at the end of a pass
    Devamp(CueId),
    /// Moves the standby of the list that holds a cue to that cue
    GoTo(CueId),
    /// Takes as long as the cues that a group holds last, which
    /// [`Active::spanning`](super::Active::spanning) sets, and ends with them
    Group { endless: bool },
    /// Sends the message of a network cue
    Send,
    /// Takes time and does nothing else, as wait and memo cues do
    Nothing,
}

impl Effect {
    pub(super) fn clip(self) -> Option<Clip> {
        match self {
            Effect::Sound(clip) | Effect::Video { clip, .. } => Some(clip),
            _ => None,
        }
    }

    /// Returns the clip whose sound an audio or video cue plays, which a
    /// video file with a picture alone has none of
    pub(super) fn sound(self) -> Option<Clip> {
        match self {
            Effect::Sound(clip) | Effect::Video { clip, sound: true } => Some(clip),
            _ => None,
        }
    }

    pub(super) fn shown(self) -> Option<Shown> {
        match self {
            Effect::Video { clip, .. } => Some(Shown::Clip(clip)),
            Effect::Picture => Some(Shown::Still),
            _ => None,
        }
    }

    pub(super) fn plays(self) -> bool {
        self.clip().is_some() || self == Effect::Picture
    }
}
