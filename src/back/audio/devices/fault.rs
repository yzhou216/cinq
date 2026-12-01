// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Why an output cannot play, which tells whether cinq mends it itself, as
//! it opens a device again every two seconds, or the show must change, as
//! for channels past those of the device

use std::{fmt, time::Duration};

/// Time between tries to open a device that is not there, or that has
/// stopped
pub(in crate::back::audio) const RETRY: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq)]
pub enum Fault {
    /// Device is not there, as one unplugged or not started, and why
    Missing(String),
    /// Device is there but cannot open now, and why
    Refused(String),
    /// Device is there but plays nothing that cinq can make, as it takes
    /// no samples that cinq can play, and why
    Unplayable(String),
    /// Device has stopped while it played, and why
    Stopped(String),
    /// Device has not answered an open for some seconds, as an ASIO
    /// driver that waits for a dialog does not
    Unanswered,
    /// Channels of the output lie past the count that the device has
    Channels(u16),
}

impl Fault {
    /// Returns whether cinq tries the device again by itself
    pub fn retried(&self) -> bool {
        !matches!(self, Fault::Channels(_) | Fault::Unplayable(_))
    }

    /// Returns what the fault does to the output, in a few words
    pub fn state(&self) -> String {
        match self {
            Fault::Missing(_) => "Not found, retrying".to_owned(),
            Fault::Refused(_) => "Cannot open, retrying".to_owned(),
            Fault::Unplayable(_) => "Cannot open".to_owned(),
            Fault::Stopped(_) => "Stopped, retrying".to_owned(),
            Fault::Unanswered => "Not answering, retrying".to_owned(),
            Fault::Channels(1) => "Past its 1 channel".to_owned(),
            Fault::Channels(count) => format!("Past its {count} channels"),
        }
    }

    /// Returns what the fault does to the output in as few words as follow
    /// its name, such as `not found`
    pub fn brief(&self) -> &'static str {
        match self {
            Fault::Missing(_) => "not found",
            Fault::Refused(_) | Fault::Unplayable(_) => "cannot open",
            Fault::Stopped(_) => "stopped",
            Fault::Unanswered => "not answering",
            Fault::Channels(_) => "past its channels",
        }
    }

    /// Returns why the device fails, where it fails for a reason beyond
    /// its absence or its channels
    pub fn reason(&self) -> Option<&str> {
        match self {
            Fault::Refused(reason) | Fault::Unplayable(reason) | Fault::Stopped(reason) => {
                Some(reason)
            }
            Fault::Missing(_) | Fault::Unanswered | Fault::Channels(_) => None,
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Missing(reason) => formatter.write_str(reason),
            Fault::Refused(reason) | Fault::Unplayable(reason) => {
                write!(formatter, "cannot open: {reason}")
            }
            Fault::Stopped(reason) => write!(formatter, "stopped: {reason}"),
            Fault::Unanswered => formatter.write_str("the device does not answer"),
            Fault::Channels(count) => write!(
                formatter,
                "its channels lie past the {count} that the device has"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faults() -> [Fault; 6] {
        [
            Fault::Missing("gone".to_owned()),
            Fault::Refused("busy".to_owned()),
            Fault::Unplayable("odd".to_owned()),
            Fault::Stopped("pulled".to_owned()),
            Fault::Unanswered,
            Fault::Channels(2),
        ]
    }

    #[test]
    fn only_a_fault_that_the_show_must_mend_is_not_retried() {
        let retried: Vec<_> = faults().iter().map(Fault::retried).collect();
        assert_eq!(retried, [true, true, false, true, true, false]);
    }

    #[test]
    fn state_and_brief_tell_what_became_of_the_output() {
        let states: Vec<_> = faults().iter().map(Fault::state).collect();
        assert_eq!(
            states,
            [
                "Not found, retrying",
                "Cannot open, retrying",
                "Cannot open",
                "Stopped, retrying",
                "Not answering, retrying",
                "Past its 2 channels",
            ]
        );
        assert_eq!(Fault::Channels(1).state(), "Past its 1 channel");
        let briefs: Vec<_> = faults().iter().map(Fault::brief).collect();
        assert_eq!(
            briefs,
            [
                "not found",
                "cannot open",
                "cannot open",
                "stopped",
                "not answering",
                "past its channels"
            ]
        );
    }

    #[test]
    fn reason_is_given_only_for_a_failure_beyond_absence_and_channels() {
        let all = faults();
        let reasons: Vec<_> = all.iter().map(Fault::reason).collect();
        assert_eq!(
            reasons,
            [None, Some("busy"), Some("odd"), Some("pulled"), None, None]
        );
    }

    #[test]
    fn display_words_the_fault_for_the_operator() {
        let words: Vec<_> = faults().iter().map(ToString::to_string).collect();
        assert_eq!(
            words,
            [
                "gone",
                "cannot open: busy",
                "cannot open: odd",
                "stopped: pulled",
                "the device does not answer",
                "its channels lie past the 2 that the device has",
            ]
        );
    }
}
