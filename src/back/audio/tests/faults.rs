// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use super::{
    fakes::{MAIN, SUB, overdue, patch, show},
    settle,
};
use crate::back::{
    Audio, Channels, Device, Fault, OutputId,
    audio::{
        patch::Need,
        sound::{
            mixer::Mixer,
            opener::{Make, Opener},
        },
    },
};

/// Devices that refuse to open until `back` is set, and open as devices of
/// two channels after
#[derive(Clone, Default)]
struct Returns {
    back: Arc<AtomicBool>,
}

impl Make for Returns {
    type Stream = ();

    fn open(&self, _: &Need) -> Result<(Mixer, ()), Fault> {
        if self.back.load(Ordering::SeqCst) {
            Ok((Mixer::bench(2, 2, 8000, 16).0, ()))
        } else {
            Err(refused())
        }
    }

    fn offers(&self, _: &Need) -> Option<u16> {
        None
    }
}

fn refused() -> Fault {
    Fault::Refused("the device is busy".to_owned())
}

/// Returns audio on the show of Main on the device `a` and Sub on the device
/// `b`, opened as `returns` lets
fn on(returns: &Returns) -> Audio {
    let mut audio = Audio::open(&Device::Default);
    audio.opener = Opener::with(returns.clone());
    audio.patched(patch(&show(Channels::MAIN, Channels::Stereo(0, 1))));
    audio
}

fn faulty(fault: Fault) -> Vec<(OutputId, Fault)> {
    vec![(MAIN, fault.clone()), (SUB, fault)]
}

#[test]
fn devices_that_fail_to_open_tell_why_and_clear_once_a_retry_opens_them() {
    let returns = Returns::default();
    let mut audio = on(&returns);
    settle(&mut audio);
    assert_eq!(audio.problems(), faulty(refused()));
    returns.back.store(true, Ordering::SeqCst);
    // The retry waits for its time, so that a device that fails is not
    // asked again and again
    audio.revived();
    settle(&mut audio);
    assert_eq!(audio.problems(), faulty(refused()), "too soon to retry");
    overdue(&mut audio);
    audio.revived();
    settle(&mut audio);
    assert_eq!(audio.problems(), []);
}

#[test]
fn device_that_goes_away_while_it_plays_tells_so_and_clears_when_it_comes_back() {
    let returns = Returns::default();
    returns.back.store(true, Ordering::SeqCst);
    let mut audio = on(&returns);
    settle(&mut audio);
    assert_eq!(audio.problems(), []);
    audio
        .mixers
        .get(&Some("a".to_owned()))
        .and_then(|mixer| mixer.as_ref().ok())
        .expect("the device a is open")
        .lose("the device went away");
    let stopped = Fault::Stopped("the device went away".to_owned());
    assert_eq!(audio.problems(), [(MAIN, stopped.clone())]);
    // The device that stayed keeps playing, and the one that went keeps its
    // fault while it opens again, so that the sidebar does not flicker
    returns.back.store(false, Ordering::SeqCst);
    overdue(&mut audio);
    audio.revived();
    assert_eq!(audio.problems(), [(MAIN, stopped)]);
    settle(&mut audio);
    assert_eq!(audio.problems(), [(MAIN, refused())]);
    returns.back.store(true, Ordering::SeqCst);
    overdue(&mut audio);
    audio.revived();
    settle(&mut audio);
    assert_eq!(audio.problems(), []);
}
