// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a clip is in its file once so many seconds of it have played, and
//! the other way round

use super::{Clip, Loop};

impl Clip {
    /// Returns how many seconds of the clip play before it reaches the start
    /// of `section` for the first time
    pub(super) fn lead(&self, section: &Loop) -> f64 {
        section.start - self.start
    }

    /// Returns where in the file the clip is once `played` seconds of it
    /// have played, counting every pass of a clip that loops
    pub(in crate::back) fn position(&self, played: f64) -> f64 {
        match self.looping {
            Some(section) => match section.released {
                Some(released) if played >= released => section.end + (played - released),
                _ if played < self.lead(&section) => self.start + played,
                _ => section.start + (played - self.lead(&section)) % section.length(),
            },
            None => self.start + played,
        }
    }

    /// Returns how many seconds of the clip have played once its sound
    /// reaches `position` in the file, which is [`Clip::position`] the other
    /// way round.  A position within the loop of a clip says nothing about
    /// which pass it is on, so the result takes the pass that lies nearest
    /// `near`, the seconds that the clock says have played, and no pass
    /// after the one that a devamp cue has made the last.
    pub(in crate::back) fn played_at(&self, position: f64, near: f64) -> f64 {
        let into = position - self.start;
        match self.looping {
            Some(section) => match section.released {
                Some(released) if position >= section.end => released + (position - section.end),
                _ if position < section.start => into,
                released => {
                    let length = section.length();
                    let last = released.map_or(f64::INFINITY, |released| {
                        ((released - self.lead(&section)) / length).round() - 1.0
                    });
                    ((near - into) / length).round().max(0.0).min(last) * length + into
                }
            },
            None => into,
        }
    }

    /// Returns how many seconds the clip plays in all, which a clip that
    /// loops has no end to until a devamp cue lets it go on
    pub(in crate::back) fn lasts(&self) -> Option<f64> {
        match self.looping {
            Some(section) => section
                .released
                .map(|released| released + (self.end - section.end)),
            None => Some(self.length()),
        }
    }
}
