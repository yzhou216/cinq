// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Show model, with audio, video, light, and network playback, with no
//! knowledge of any interface
//!
//! A front end reads a [`Workspace`] and changes it only by applying a
//! [`Command`], so every rule about what may change lives here.  Every
//! change consumes the workspace and returns a new one.  [`Audio`],
//! [`Video`], [`Lights`], [`Network`], [`osc_listen`], and [`load_each`]
//! are the parts with side effects: they make the sound and pictures,
//! send the light levels and the messages of network cues, receive OSC
//! commands, and read the files that cues name.

mod audio;
mod bounded;
mod cue;
mod edit;
mod failure;
mod items;
mod light;
mod load;
mod network;
mod osc;
mod output;
mod patch;
mod video;
mod workspace;

use std::time::Duration;

use cue::{Clip, PERCENT, Pass, Shown, Stamp};
use osc::Outgoing;

pub use audio::{Audio, Fault, ListedDevice, READY_AHEAD, devices as audio_devices};
pub use cue::{
    Advance, Cue, CueId, CueList, Edit, Groups, IdMap, Kind, LEVELS, LOUDEST, Media, Medium,
    Problem, SILENCE, one_line, parse_level, parse_percent, parse_send,
};
pub use light::{Lights, Reports as LightReports};
pub use load::{Load, Watched, load_each, watch};
pub use network::Network;
pub use osc::{Destination, Heard, Remote, listen as osc_listen, packet as osc_packet};
pub use output::{
    Channels, DEVICE_CHANNELS, Device, Output, OutputEdit, OutputId, Sends, output_moved_between,
};
pub use patch::{Full, Instrument, InstrumentId, PatchEdit, parse_address};
pub use video::{Picture, Video};
pub use workspace::{
    Active, Change, Command, Draft, Found, Identity, Losses, Names, Phase, Place, Revision, Turn,
    Unlit, Workspace, dmx,
};

/// Interval of the playback clock while any cue is running, which the front
/// end keeps and the sound output glides by
pub const TICK: Duration = Duration::from_millis(25);
