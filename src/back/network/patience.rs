// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long messages of network cues may wait

use std::{
    io::{self, ErrorKind},
    time::{Duration, Instant},
};

/// Limits of time on a message and on the link that it goes over, which
/// tests widen so that a loaded machine cannot make them race the clock
#[derive(Clone, Copy)]
pub(super) struct Patience {
    /// Longest that a message may wait to go out
    pub(super) late: Duration,
    /// Longest quiet that a TCP connection or the resolved address of a UDP
    /// host outlasts
    pub(super) quiet: Duration,
}

impl Patience {
    pub(super) const STANDARD: Self = Self {
        late: Duration::from_secs(1),
        quiet: Duration::from_secs(1),
    };

    /// Returns whether a link last used at `used` had lain quiet for longer
    /// than [`Self::quiet`] when a message was handed over at `handed`.  The
    /// time of the message decides, not that of the worker, which a busy
    /// machine may wake late.
    pub(super) fn outlasted(self, used: Instant, handed: Instant) -> bool {
        handed.saturating_duration_since(used) > self.quiet
    }

    /// Returns how much longer a message handed over at `handed` may wait,
    /// or a timeout where it has waited too long
    pub(super) fn left(self, handed: Instant) -> io::Result<Duration> {
        self.late
            .checked_sub(handed.elapsed())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| io::Error::new(ErrorKind::TimedOut, "more than a second late"))
    }
}
