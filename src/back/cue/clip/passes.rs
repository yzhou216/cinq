// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Passes of a clip through its loop, and its release by a devamp cue

use super::{Clip, Loop, Pass};

impl Clip {
    /// Returns the clip let go on from its loop at the first end of a pass
    /// that lies more than `notice` seconds after `played` seconds of it,
    /// so that its sound leaves the loop there and plays on to the end of
    /// the clip.  The sound reads `ahead` seconds past where it plays, which
    /// [`Clip::unlooped_from`] tells.  A clip that does not loop, or that has
    /// been let go on already, stays as it is.
    pub(in crate::back) fn released(self, played: f64, notice: f64, ahead: f64) -> Self {
        let Some(section) = self.looping.filter(|section| section.released.is_none()) else {
            return self;
        };
        let lead = self.lead(&section);
        let length = section.length();
        let passes = ((played + notice - lead) / length).floor().max(0.0) + 1.0;
        Self {
            looping: Some(Loop {
                released: Some(lead + passes * length),
                ahead,
                ..section
            }),
            ..self
        }
    }

    /// Returns the clip as it was before a devamp cue let it go on, which
    /// plays the same up to its last pass, so that a sound or a picture made
    /// ready ahead for a run serves it once a devamp cue has let it go on
    pub(in crate::back) fn unreleased(self) -> Self {
        Self {
            looping: self.looping.map(|section| Loop {
                released: None,
                ahead: 0.0,
                ..section
            }),
            ..self
        }
    }

    /// Returns how many seconds of the clip will have played as its last
    /// pass through its loop begins, once a devamp cue has let it go on
    pub(in crate::back) fn last_pass(&self) -> Option<f64> {
        let section = self.looping?;
        Some(section.released? - section.length())
    }

    /// Returns how many seconds of the clip will have played when its sound
    /// is to lose its loop, once a devamp cue has let it go on.  The decoder
    /// of the sound is `ahead` seconds into the clip by then, so that a loop
    /// shorter than that goes as the decoder is half way through the last
    /// pass, a pass early or late at worst.  A pass of twice that or more has
    /// its loop go as it begins, since a decoder less far ahead than
    /// expected would still be in the pass before.
    pub(in crate::back) fn unlooped_from(&self) -> Option<f64> {
        let section = self.looping?;
        let reach = (section.ahead - section.length() / 2.0).max(0.0);
        Some(self.last_pass()? - reach)
    }

    /// Returns pass `index` through the clip, counted from zero, or none
    /// once the clip has no more to play.  A clip that does not loop makes
    /// one pass from its start to its end.  One that loops makes its first
    /// pass from its start to the end of its loop, and each pass after that
    /// through its loop, until the last pass that a devamp cue lets it go
    /// on from, which is followed by a pass from the end of its loop to the
    /// end of the clip, where the loop ends before the clip does.
    pub(in crate::back) fn pass(&self, index: u32) -> Option<Pass> {
        let Some(section) = self.looping else {
            return (index == 0).then_some(Pass {
                from: self.start,
                to: self.end,
                at: 0.0,
            });
        };
        let lead = self.lead(&section);
        let length = section.length();
        let start = lead + f64::from(index) * length;
        match section.released {
            Some(released) if start >= released - length / 2.0 => {
                let ending = ((released - lead) / length).round() as u32;
                (index == ending && section.end < self.end).then_some(Pass {
                    from: section.end,
                    to: self.end,
                    at: released,
                })
            }
            _ if index == 0 => Some(Pass {
                from: self.start,
                to: section.end,
                at: 0.0,
            }),
            _ => Some(Pass {
                from: section.start,
                to: section.end,
                at: start,
            }),
        }
    }
}
