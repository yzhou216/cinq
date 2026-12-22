// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows and devices that the tests of opening share: devices that fail to
//! open, and audio with mixers that need no sound card

use std::{
    sync::{
        Arc, Condvar, Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
    thread::{self, ThreadId},
    time::{Duration, Instant},
};

use itertools::Itertools;

use super::voice::opened;
use crate::{
    back::{
        Audio, Channels, Command, CueId, Device, Fault, OutputEdit, OutputId, Workspace,
        audio::{
            devices::fault::RETRY,
            patch::{Need, Patch},
            sound::{
                mixer::{Mix, Mixer},
                opener::{Make, Opener},
            },
        },
    },
    lock::lock,
    waiting,
};

pub(super) const MAIN: OutputId = OutputId(1);
pub(super) const SUB: OutputId = OutputId(2);

pub(super) fn named(id: &str) -> Device {
    Device::Named {
        id: id.to_owned(),
        name: id.to_owned(),
    }
}

/// Returns a show of Main on the device `a` and Sub on the device `b`, each
/// on the channels that `main` and `sub` give them
pub(super) fn show(main: Channels, sub: Channels) -> Workspace {
    Workspace::default()
        .apply(Command::EditOutput(MAIN, OutputEdit::Device(named("a"))))
        .apply(Command::EditOutput(MAIN, OutputEdit::Channels(main)))
        .apply(Command::add_output(1, 1))
        .apply(Command::EditOutput(SUB, OutputEdit::Device(named("b"))))
        .apply(Command::EditOutput(SUB, OutputEdit::Channels(sub)))
}

pub(super) fn patch(workspace: &Workspace) -> Patch {
    Patch::of(workspace.outputs(), &Device::Default)
}

/// Longest that a thread waits at a closed [`Gate`], which only bounds a test
/// that hangs
const HANG: Duration = Duration::from_secs(10);

/// Barrier that a fake device waits at while a test holds it closed, so that
/// the device is busy exactly as long as the scenario needs, however slow the
/// machine is.  A gate that is open lets every thread through.
#[derive(Clone)]
pub(super) struct Gate {
    open: Arc<(Mutex<bool>, Condvar)>,
    /// Threads that have found the gate closed, so that a test can tell that
    /// an open is under way
    held: Arc<Mutex<Vec<ThreadId>>>,
}

impl Default for Gate {
    fn default() -> Self {
        Self::new(true)
    }
}

impl Gate {
    fn new(open: bool) -> Self {
        Self {
            open: Arc::new((Mutex::new(open), Condvar::new())),
            held: Arc::default(),
        }
    }

    pub(super) fn closed() -> Self {
        Self::new(false)
    }

    /// Holds the threads that pass from now on, as a drive that goes to sleep
    pub(super) fn close(&self) {
        let (open, _) = &*self.open;
        *open.lock().unwrap_or_else(PoisonError::into_inner) = false;
    }

    pub(super) fn release(&self) {
        let (open, waiting) = &*self.open;
        *open.lock().unwrap_or_else(PoisonError::into_inner) = true;
        waiting.notify_all();
    }

    pub(super) fn pass(&self) {
        let (open, waiting) = &*self.open;
        let guard = open.lock().unwrap_or_else(PoisonError::into_inner);
        if !*guard {
            lock(&self.held).push(thread::current().id());
        }
        let _ = waiting.wait_timeout_while(guard, HANG, |open| !*open);
    }

    /// Returns whether the calling thread has been held at the gate, which a
    /// sync that waits on a file is
    pub(super) fn held_here(&self) -> bool {
        lock(&self.held).contains(&thread::current().id())
    }

    /// Waits until `threads` threads have been held at the gate, so that a
    /// test acts only once the opens it means to interrupt are under way
    pub(super) fn holds(&self, threads: usize) {
        waiting::until("the opens held at the gate", || {
            (lock(&self.held).len() >= threads).then_some(())
        });
    }
}

/// Devices that fail to open once `gate` lets them, and that offer `offers`
/// channels, and the counts of the opens and of the looks that they were
/// asked for.  The failures show where a device was opened again, and that a
/// sync never waits on one.
#[derive(Clone, Default)]
pub(super) struct Fake {
    pub(super) gate: Gate,
    pub(super) offers: Option<u16>,
    pub(super) opened: Arc<AtomicUsize>,
    pub(super) looked: Arc<AtomicUsize>,
}

impl Make for Fake {
    type Stream = ();

    fn open(&self, _: &Need) -> Result<(Mixer, ()), Fault> {
        self.opened.fetch_add(1, Ordering::SeqCst);
        self.gate.pass();
        Err(Fault::Missing("there is no audio device".to_owned()))
    }

    fn offers(&self, _: &Need) -> Option<u16> {
        self.looked.fetch_add(1, Ordering::SeqCst);
        self.offers
    }
}

/// Returns audio that has opened the devices `a` and `b` of two channels
/// as the show asks, each with its mix, and the sound of a cue on each
/// device and one on both, which opens its devices as `fake` does
pub(super) fn open_on_both(fake: Fake) -> (Audio, Mix, Mix) {
    let mut audio = Audio::open(&Device::Default);
    audio.opener = Opener::with(fake);
    audio.patch = patch(&show(Channels::MAIN, Channels::Stereo(0, 1)));
    let (mut a, mix_a) = Mixer::bench(2, 2, 8000, 16);
    let (mut b, mix_b) = Mixer::bench(2, 2, 8000, 16);
    let on_a = opened(vec![("a", &mut a)]).expect("the sound starts");
    let on_b = opened(vec![("b", &mut b)]).expect("the sound starts");
    let on_both = opened(vec![("a", &mut a), ("b", &mut b)]).expect("the sound starts");
    audio.voices.insert(CueId(1), on_a);
    audio.voices.insert(CueId(2), on_b);
    audio.voices.insert(CueId(3), on_both);
    audio.mixers.insert(Some("a".to_owned()), Ok(a));
    audio.mixers.insert(Some("b".to_owned()), Ok(b));
    (audio, mix_a, mix_b)
}

/// Renders a mix until its sounds that went have faded out, and returns
/// how many sounds it holds
pub(super) fn sounds(mix: &mut Mix) -> usize {
    mix.render(&mut [0.0_f32; 512]);
    mix.sounds()
}

pub(super) fn is_open(audio: &Audio, device: &str) -> bool {
    matches!(audio.mixers.get(&Some(device.to_owned())), Some(Ok(_)))
}

pub(super) fn cues(audio: &Audio) -> Vec<u32> {
    audio.voices.keys().map(|cue| cue.0).sorted().collect()
}

/// Makes the next retry of every device of `audio` due, as two [`RETRY`]
/// since its latest answer would
pub(super) fn overdue(audio: &mut Audio) {
    let late = Instant::now()
        .checked_sub(2 * RETRY)
        .expect("the clock is past two retries");
    audio.tried = audio.mixers.keys().map(|key| (key.clone(), late)).collect();
}
