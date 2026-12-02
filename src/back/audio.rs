// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sound output, where the back end has side effects
//!
//! [`Audio::sync`] runs after every change to the workspace.  The workspace
//! stays the only record of what should be heard, so a sound that cannot
//! start, or that stops before its file ends, goes back to it as a file that
//! cannot be played.  A thread of its own makes ready the sounds that runs
//! may start next, one for each device of a cue, so that GO waits on no file
//! and starts every device together, and each sound that GO or a
//! sync finds not ready, as the sound of a device that a run joins late,
//! opens on a thread of its own and starts once it has.  A thread for
//! each audio device opens it and tries again if it fails, so that a slow
//! device never stops the window.  The sound of a video file plays from the
//! file's sound track, cut as the edit list of the track says, which skips
//! the silence that AAC encoders put before the sound and the sound that a
//! trim cut, where [`edit`] reads the list.  Each cue plays on the outputs that it sends to, which
//! play on channels of audio devices, as [`patch`] tells, and a
//! [`mixer`](sound::mixer) of cinq's own plays each device, since kira mixes
//! in stereo alone.

mod channels;
mod control;
mod devices;
mod edit;
mod opening;
mod patch;
mod probing;
mod sound;
#[cfg(test)]
pub(super) mod tests;
mod upcoming;

use std::{collections::HashMap, time::Instant};

use super::{CueId, OutputId, TICK, Workspace};
pub use devices::{device::devices, fault::Fault};
use devices::{fault::RETRY, probes::Probes};
use patch::Patch;
use probing::reason;
pub(super) use probing::{NOT_SOUND, probe};
use sound::{
    mixer::{Mixer, Mixers},
    opener::Opener,
    preload::Preloader,
    voice::Voice,
};
#[cfg(test)]
use upcoming::upcoming;

/// Endings of the names of the sound files that the sound output plays,
/// which the features of kira in `Cargo.toml` decide
pub const SOUND_FILES: [&str; 5] = ["flac", "m4a", "mp3", "ogg", "wav"];

/// Seconds before a sound starts that it is made ready, unless the
/// configuration file sets another number
pub const READY_AHEAD: f64 = 10.0;

pub struct Audio {
    /// ID of the device that outputs on the default device play on, or none
    /// for the default device of the system
    default: Option<String>,
    patch: Patch,
    mixers: Mixers,
    /// Thread that opens the devices, which answers once each is open
    opener: Opener,
    voices: HashMap<CueId, Voice>,
    /// Latest run of each cue whose sound has started, which a sound that
    /// starts again for the same run is told from the first start by
    begun: HashMap<CueId, u32>,
    preloader: Preloader,
    /// When a device last answered an open, from which the devices that
    /// failed are tried again
    tried: Instant,
    /// When to look at the devices that have fewer channels than needed
    probes: Probes,
}
