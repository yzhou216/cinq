// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sounds that runs wait for
//!
//! GO may find the sound of a cue not made ready on a device, as when its
//! file lies past the time that the configuration file sets, or when its
//! first making failed.  A run whose device comes back or whose sends change
//! starts on the device again.  Opening a file on the interface thread would
//! wait on the disk, and neither GO nor a sync may wait, so a thread of its
//! own opens each such sound at once, one for each device, since a thread
//! that waits on a drive that sleeps holds up only the sounds on that drive.
//!
//! The thread opens the file and no more, and the sync that finds it open
//! sets where in its clip the sound starts, and so places it.  A sound that
//! the thread had started would play from where the run was when its open
//! began, behind the other devices by what the open took.  Kira takes the
//! start position before it decodes anything, so the sound has no pre-roll
//! of an earlier position to play out, as it has where a playing sound
//! seeks.  The one cost is that placing the sound seeks in the open file,
//! which reads a few packets and waits on no open.
//!
//! The first sound of a run starts from the start of its clip, and the clock
//! follows it, so after a long hang the cue time jumps back to the clip
//! start.  A sound that joins a run that plays already starts where the run
//! has reached by the sync that places it.  A cue whose clip ends before the
//! file opens never starts.

mod slot;

use std::{
    collections::{HashMap, HashSet},
    mem,
    sync::{Arc, mpsc},
    thread,
};

use super::{Opened, Preloaded, Preloader, Wanted, serve::opened_by};
use crate::back::{CueId, audio::patch::Key};
use slot::Slot;

/// What a run finds of a sound that it waits for
pub(in crate::back::audio) enum Taken {
    /// Sound made ready, which plays from the start of its clip
    Ready(Preloaded),
    /// File that a thread has opened, whose sound starts where the run is
    Opened(Opened),
    /// Why the sound cannot be made
    Failed(String),
    /// Sound that a thread is still opening
    Waiting,
}

/// What the thread that opens a sound sends back
type Hurried = (Slot, Wanted, Result<Opened, String>);

/// Sound that a thread opens, with what it has made once it has
type Opening = (Wanted, Option<Result<Opened, String>>);

pub(super) struct Hurry {
    sounds: HashMap<Slot, Opening>,
    /// Sounds that runs have asked for since the last [`Preloader::dismiss`]
    asked: HashSet<Slot>,
    rush: mpsc::Sender<Hurried>,
    rushed: mpsc::Receiver<Hurried>,
}

impl Hurry {
    pub(super) fn new() -> Self {
        let (rush, rushed) = mpsc::channel();
        Self {
            sounds: HashMap::new(),
            asked: HashSet::new(),
            rush,
            rushed,
        }
    }

    /// Takes in the sounds that the threads have opened since the last call,
    /// apart from those that no run waits for
    pub(super) fn collect(&mut self) {
        let sounds = &mut self.sounds;
        self.rushed.try_iter().for_each(|(slot, wanted, sound)| {
            if let Some(opening) = sounds.get_mut(&slot).filter(|(held, _)| *held == wanted) {
                opening.1 = Some(sound);
            }
        });
    }
}

impl Preloader {
    /// Takes the sound for the run of `cue` that GO has fired, on `device`:
    /// the one made ready ahead, or else the one that a thread has opened
    /// for the run.  Where there is neither, a thread starts to open it, as
    /// it does where the sound made ready ahead failed, since its file may
    /// have come back since.  A sound that fails to open on that thread is a
    /// failure.  GO does not wait on the open that the preloader itself has
    /// under way for the same file, so the file may open twice.
    pub(in crate::back::audio) fn for_go(
        &mut self,
        (cue, run): (CueId, u32),
        device: &Key,
        wanted: &Wanted,
    ) -> Taken {
        let slot = Slot::new(cue, run, device);
        match self.take(cue, device, wanted) {
            Some(Ok(sound)) => {
                self.hurry.sounds.remove(&slot);
                Taken::Ready(sound)
            }
            _ => self.hurried(slot, wanted),
        }
    }

    /// Takes the sound for the run of `cue` to join on `device`, which a
    /// thread opens, and which the run places where it has reached by the
    /// time that it does
    pub(in crate::back::audio) fn for_join(
        &mut self,
        (cue, run): (CueId, u32),
        device: &Key,
        wanted: &Wanted,
    ) -> Taken {
        self.hurried(Slot::new(cue, run, device), wanted)
    }

    /// Returns what the thread of `slot` has made of `wanted`, once it has,
    /// and starts the thread where there is none
    fn hurried(&mut self, slot: Slot, wanted: &Wanted) -> Taken {
        self.hurry.asked.insert(slot.clone());
        let opened = self
            .hurry
            .sounds
            .get(&slot)
            .filter(|(held, _)| held == wanted)
            .map(|(_, made)| made.is_some());
        match opened {
            Some(true) => self
                .hurry
                .sounds
                .remove(&slot)
                .and_then(|(_, made)| made)
                .map_or(Taken::Waiting, |made| {
                    made.map_or_else(Taken::Failed, Taken::Opened)
                }),
            Some(false) => Taken::Waiting,
            None => {
                self.hurry(slot, wanted);
                Taken::Waiting
            }
        }
    }

    /// Starts a thread that opens the file of `wanted` for `slot`, which
    /// ends once it has opened it
    fn hurry(&mut self, slot: Slot, wanted: &Wanted) {
        let wanted = wanted.clone();
        let (opens, id) = (wanted.clone(), slot.clone());
        let (make, rush) = (Arc::clone(&self.make), self.hurry.rush.clone());
        let spawned = thread::Builder::new()
            .name("sound opener".to_owned())
            .spawn(move || {
                let sound = opened_by(&opens, |wanted| make(wanted));
                // Receiver has gone once the preloader has
                let _ = rush.send((id, opens, sound));
            });
        let failed = spawned
            .err()
            .map(|error| Err(format!("cannot start a thread to open the sound: {error}")));
        self.hurry.sounds.insert(slot, (wanted, failed));
    }

    /// Lets go of the sounds that no run has asked for since the last call,
    /// and of what the threads that open them make, as those of runs that
    /// have ended or of devices that the run has left
    pub(in crate::back::audio) fn dismiss(&mut self) {
        let asked = mem::take(&mut self.hurry.asked);
        self.hurry.sounds.retain(|slot, _| asked.contains(slot));
    }

    /// Returns whether a thread is opening a sound that a run waits for,
    /// which the interface looks at again soon, since a sync alone takes the
    /// sound in and starts the run
    pub(in crate::back::audio) fn hurrying(&self) -> bool {
        self.hurry.sounds.values().any(|(_, made)| made.is_none())
    }
}
