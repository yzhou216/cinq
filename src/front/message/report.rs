// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reports that nobody types: the clock, the windows, the threads of work,
//! and the watch on the configuration file telling what they found

use std::time::Instant;

use iced::{Size, window};

use super::{Site, Spot};
use crate::{
    back::{Found, ListedDevice},
    front::{
        app::Held,
        config::Config,
        update::{Measured, Saved, ShowId},
    },
};

/// Report of something that happened without the operator, which the update
/// applies as a message
#[derive(Debug, Clone)]
pub enum Report {
    /// Time of a tick of the playback clock, or of the moment that the
    /// next picture of a video cue comes due
    Tick(Instant),
    /// Selects the row, counted from zero, where a page scrolled the list
    /// to, unless the place that the key found has changed since, as a key
    /// pressed in between would have changed it
    Landed { from: Spot, row: usize },
    /// What a measure of the rows of the cue list or of the help page found
    Measured(Measured),
    /// A window has drawn, which measures the rows when no measure of them
    /// is kept, since the list is laid out only once the window has drawn
    Drawn(window::Id),
    /// Selects the row, counted from zero, that a measure of the list
    /// found, as a jump, unless the place that the key found has changed
    /// since
    Reached { from: Spot, row: usize },
    /// Time that the search line has told that no row matches has passed
    SearchSettled,
    /// Places that a click acts on and the operator can see, in the order
    /// that they lie in the window, which the labels of hint mode go to
    Hinted(Vec<Site>),
    /// What loading the files of cues found, for the show of an identity,
    /// for the files read since the report before, and none once every file
    /// is done
    Loaded(ShowId, Option<Vec<Found>>),
    /// Time to read again the files that have changed, gone, or come back
    Recheck,
    /// Time to look for news of the network output
    NetworkChecked,
    /// Change in whether light gets out, which the light thread told: why
    /// none does, or none for light that gets out
    LightTold(Option<String>),
    /// Packet or message that arrived over OSC and is no command
    OscIgnored(String),
    /// Why the address of `osc_listen` could not be listened on
    OscFailed(String),
    /// The address of `osc_listen` that could not be listened on is now
    OscListening,
    /// What loading again the files that could not be played found, for
    /// the show of an identity, for the files read since the report before,
    /// and none once every file is done
    Rechecked(ShowId, Option<Vec<Found>>),
    /// Configuration as its file holds it, read once the watch on the file
    /// is in place and again after each change to it
    Reconfigured(Box<Config>),
    /// Whether the desktop opened a web page or a file, or why it could not
    LinkOpened(Result<(), String>),
    /// Each audio device that sound can play on, or why they could not be
    /// listed, for the asking of that number
    AudioDevicesListed(u64, Result<Vec<ListedDevice>, String>),
    /// Whether the configuration file kept the audio device chosen last
    AudioDeviceKept(Result<(), String>),
    /// What saving the show found, once the file is written or the save has
    /// failed
    Saved(Saved),
    /// Window changed size, to no size at all while it is minimized
    Resized(window::Id, Size),
    /// Window that the desktop gave the keyboard to
    WindowFocused(window::Id),
    /// Which widgets have the keyboard, as they told after the latest thing
    /// that the operator did
    Held(Held),
}
