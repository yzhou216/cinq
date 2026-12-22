// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};

use super::{
    fakes::{Gate, overdue, patch, show},
    settle, until,
};
use crate::back::{
    Audio, Channels, Device, Fault,
    audio::{
        patch::Need,
        sound::{
            mixer::Mixer,
            opener::{Make, Opener},
        },
    },
};

/// Devices that are not there, of which the device `b` is slow to say so,
/// and the order of the opens that they were asked for
#[derive(Clone)]
struct Slow {
    gate: Gate,
    opens: Arc<Mutex<Vec<String>>>,
}

impl Make for Slow {
    type Stream = ();

    fn open(&self, need: &Need) -> Result<(Mixer, ()), Fault> {
        let key = need.key.clone().unwrap_or_default();
        self.opens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(key.clone());
        if key == "b" {
            self.gate.pass();
        }
        Err(Fault::Missing("there is no audio device".to_owned()))
    }

    fn offers(&self, _: &Need) -> Option<u16> {
        None
    }
}

fn opened(opens: &Mutex<Vec<String>>, key: &str) -> usize {
    let opens = opens.lock().unwrap_or_else(PoisonError::into_inner);
    opens.iter().filter(|opened| *opened == key).count()
}

#[test]
fn a_device_is_tried_again_two_seconds_after_its_own_answer_whatever_another_device_does() {
    let make = Slow {
        gate: Gate::closed(),
        opens: Arc::default(),
    };
    let opens = Arc::clone(&make.opens);
    let mut audio = Audio::open(&Device::Default);
    audio.opener = Opener::with(make.clone());
    audio.patch = patch(&show(Channels::MAIN, Channels::Stereo(0, 1)));
    let missing = || Err(Fault::Missing("there is no audio device".to_owned()));
    audio.mixers.insert(Some("a".to_owned()), missing());
    audio.mixers.insert(Some("b".to_owned()), missing());
    overdue(&mut audio);
    audio.revived();
    make.gate.holds(1);
    // Device a has answered, and b is still being tried
    until(&mut audio, |audio| {
        !audio.opener.opening(&Some("a".to_owned()))
    });
    assert_eq!(opened(&opens, "a"), 1);
    // Two seconds on, a is due, and b answers in the sync that tries it
    overdue(&mut audio);
    make.gate.release();
    until(&mut audio, |audio| {
        !audio.opener.opening(&Some("b".to_owned()))
    });
    audio.revived();
    settle(&mut audio);
    assert_eq!(opened(&opens, "a"), 2, "a was due, whatever b did");
}
