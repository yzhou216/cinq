// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Run of a group, whose span the cues that it holds set

use super::{Active, Effect};

impl Active {
    /// Returns the run of a group with its action lasting `length` seconds
    /// after its pre-wait, or without an end where `endless`, as the cues
    /// that the group holds have it.  Any other run stays as it is.
    pub(in crate::back::workspace::running) fn spanning(self, length: f64, endless: bool) -> Self {
        match self.effect {
            Effect::Group { .. } => Self {
                length,
                effect: Effect::Group { endless },
                ..self
            },
            _ => self,
        }
    }

    /// Returns the run of a group with its span set by the runs `members`
    /// of the cues that it holds as they are now, which lets it end in a
    /// time where a cue that never ended has been let go on
    pub(in crate::back::workspace::running) fn spanned_by<'a>(
        self,
        members: impl IntoIterator<Item = &'a Active>,
    ) -> Self {
        let (end, endless) = members
            .into_iter()
            .fold((0.0_f64, false), |(end, endless), run| {
                (end.max(run.left()), endless || run.endless())
            });
        let length = (end + self.elapsed - self.pre_wait).max(0.0);
        self.spanning(length, endless)
    }

    /// Returns whether the run is that of a group
    pub(in crate::back::workspace::running) fn holds(&self) -> bool {
        matches!(self.effect, Effect::Group { .. })
    }

    /// Returns the seconds until the action of the run ends
    pub(in crate::back::workspace::running) fn left(&self) -> f64 {
        self.pre_wait + self.length - self.elapsed
    }

    /// Returns the run set to wait for the end of the run `group` of a
    /// group, for as long after it as the run waits now
    pub(in crate::back::workspace::running) fn behind(self, group: &Active) -> Self {
        Self {
            behind: Some((group.run, -self.elapsed - group.left())),
            ..self
        }
    }

    /// Returns the run with its clock set from the seconds `left` of the
    /// group run `group`, if it waits for the end of that run, so that it
    /// begins once they are over, however they have moved.  A paused run
    /// and one that has begun keep their clocks.
    pub(in crate::back::workspace::running) fn waiting_out(self, group: u32, left: f64) -> Self {
        match self.behind {
            Some((run, beyond)) if run == group && !self.paused && !self.started => Self {
                elapsed: -(left + beyond),
                ..self
            },
            _ => self,
        }
    }
}
