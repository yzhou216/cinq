// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Part of a file that an audio or video cue plays, and what the stage
//! window shows of the file of a video or picture cue

mod passes;
mod position;
mod spans;

/// Part of its file that an audio or video cue plays, from `start` to `end`
/// in seconds into the file, where `start` comes before `end`.  A clip
/// that loops plays from its start to the end of its loop, then from the
/// start of its loop again each time it reaches that end, until something
/// stops its cue or a devamp cue lets it go on to its end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back) struct Clip {
    pub(in crate::back) start: f64,
    pub(in crate::back) end: f64,
    pub(in crate::back) looping: Option<Loop>,
}

/// Part of a clip that the clip plays again and again, from `start` to `end`
/// in seconds into the file, where `start` comes before `end` and both lie
/// within the clip
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back) struct Loop {
    pub(in crate::back) start: f64,
    pub(in crate::back) end: f64,
    /// Seconds of the clip that will have played as its sound leaves the
    /// loop for the last time, at the end of a pass, once a devamp cue has
    /// let it go on
    pub(in crate::back) released: Option<f64>,
    /// Seconds of the clip that the decoder of its sound will have read ahead
    /// of the sound by the time that it loses its loop, as a devamp cue lets
    /// the clip go on, which may be several passes of a short loop
    pub(in crate::back) ahead: f64,
}

/// Stretch of a file that one pass through a clip plays, from `from` to
/// `to` in seconds into the file, which starts once `at` seconds of the
/// clip have played
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back) struct Pass {
    pub(in crate::back) from: f64,
    pub(in crate::back) to: f64,
    pub(in crate::back) at: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back) enum Shown {
    Clip(Clip),
    Still,
}

/// Seconds of the shortest loop that a clip plays.  kira rounds the ends of
/// a loop to frames, and a loop whose ends round to one frame never brings
/// its sound back, so that the thread that decodes the sound spins without
/// end.  A millisecond holds several frames at any rate that a file has.
const SHORTEST_LOOP: f64 = 0.001;

impl Loop {
    fn length(&self) -> f64 {
        self.end - self.start
    }

    /// Returns whether the loop lasts a millisecond, as typed: times are
    /// single precision, so a loop of 2 to 2.001 lasts a hair less
    fn plays(&self) -> bool {
        self.length() >= SHORTEST_LOOP - self.end * f64::from(f32::EPSILON)
    }
}

impl Clip {
    /// Returns how long the clip plays from its start to its end, without
    /// going round its loop
    pub(in crate::back) fn length(&self) -> f64 {
        self.end - self.start
    }
}
