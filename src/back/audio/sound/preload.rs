// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sounds made ready ahead of the runs that start them
//!
//! Opening a sound file and decoding its first moments can wait on the
//! disk, as a drive that has gone to sleep makes it wait.  So a thread of
//! its own opens, ahead of time, the sounds that runs may start next, one
//! for each device that a cue sends to, and begins decoding each from the
//! start of its clip.  Starting them then waits on nothing, and GO places
//! the sound of every device in the same sync.  A sound made ready that no
//! run wants any more is let go, which ends its decoding.  Edits to a clip
//! replace its ask faster than files open, so the thread opens only the
//! newest ask of each cue and device.  A sound that GO finds not ready, as
//! one past the time that the configuration file gives, and a sound that a
//! run starts on a device later, are opened on threads of their own at
//! once, as the `hurry` module tells, so that no run waits on a file.

mod ahead;
mod hurry;
mod serve;
#[cfg(test)]
mod testing;
mod wanted;

use std::{
    collections::HashMap,
    convert::Infallible,
    sync::{Arc, mpsc},
    thread,
};

use kira::sound::{FromFileError, Sound, SoundData, streaming::StreamingSoundHandle};

use crate::back::{CueId, audio::patch::Key, items::taken};
use hurry::Hurry;
pub(in crate::back::audio) use hurry::Taken;
pub(in crate::back::audio) use serve::{Opened, opened, served};
pub(in crate::back::audio) use wanted::Wanted;

pub(in crate::back::audio) struct Preloaded {
    sound: Box<dyn Sound>,
    handle: StreamingSoundHandle<FromFileError>,
}

impl SoundData for Preloaded {
    type Error = Infallible;
    type Handle = StreamingSoundHandle<FromFileError>;

    fn into_sound(self) -> Result<(Box<dyn Sound>, Self::Handle), Self::Error> {
        Ok((self.sound, self.handle))
    }
}

impl Preloaded {
    /// Returns the sound, or why it failed to decode, which drops it and so
    /// ends its decoding
    fn unfailed(mut self) -> Result<Self, String> {
        self.handle
            .pop_error()
            .map_or(Ok(self), |error| Err(crate::back::audio::reason(error)))
    }
}

/// Cue and device that a sound is made ready for
type Spot = (CueId, Key);

/// Sound for the thread to make ready
pub(in crate::back::audio) struct Ask {
    pub(in crate::back::audio) cue: CueId,
    /// Device that the sound plays on
    pub(in crate::back::audio) device: Key,
    pub(in crate::back::audio) wanted: Wanted,
    pub(in crate::back::audio) level: f32,
}

type Made = (Spot, Wanted, Result<Preloaded, String>);

/// Opens the file of a [`Wanted`], which a test replaces with one that waits
/// as a slow drive does
type Make = dyn Fn(&Wanted) -> Result<Opened, String> + Send + Sync;

pub(in crate::back::audio) struct Preloader {
    asks: mpsc::Sender<Ask>,
    made: mpsc::Receiver<Made>,
    ready: HashMap<Spot, (Wanted, Result<Preloaded, String>)>,
    /// Sounds asked for and not made yet
    asked: HashMap<Spot, Wanted>,
    make: Arc<Make>,
    /// Sounds that runs wait for, which threads of their own open
    hurry: Hurry,
}

impl Preloader {
    /// Starts the thread, which runs until the preloader goes
    pub(in crate::back::audio) fn new() -> Self {
        Self::with(opened)
    }

    /// Starts the thread as [`Preloader::new`] does, opening each file with
    /// `make`
    pub(in crate::back::audio) fn with(
        make: impl Fn(&Wanted) -> Result<Opened, String> + Send + Sync + 'static,
    ) -> Self {
        let make: Arc<Make> = Arc::new(make);
        let (asks, waiting) = mpsc::channel::<Ask>();
        let (done, made) = mpsc::channel();
        let opens = Arc::clone(&make);
        thread::spawn(move || served(&waiting, &done, |wanted| opens(wanted)));
        Self {
            asks,
            made,
            ready: HashMap::new(),
            asked: HashMap::new(),
            make,
            hurry: Hurry::new(),
        }
    }

    /// Takes the sound made ready for `cue` on `device`, or why it could not
    /// be made, if it is the one that the cue wants now.  A sound made for
    /// another file or clip is let go.
    pub(in crate::back::audio) fn take(
        &mut self,
        cue: CueId,
        device: &Key,
        wanted: &Wanted,
    ) -> Option<Result<Preloaded, String>> {
        taken(&mut self.ready, &(cue, device.clone()), |made| {
            made == wanted
        })
    }
}
