// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The calls that the interface makes on the sound output

use std::{collections::HashMap, time::Duration};

use super::{
    Audio, Device, Fault, Mixer, Opener, OutputId, Patch, Preloader, Probes, RETRY, TICK, Workspace,
};
use crate::back::{Command, Cue};

impl Audio {
    /// Plays the outputs on the default device on `default`, which is the
    /// default device of the system where it is the default too.  The
    /// devices open as the first sync learns the outputs.  Without a device
    /// to open, the workspace still runs and files still load, but nothing
    /// is heard.
    pub fn open(default: &Device) -> Self {
        Self {
            default: default.clone(),
            patch: Patch::default(),
            mixers: HashMap::new(),
            opener: Opener::new(),
            voices: HashMap::new(),
            begun: HashMap::new(),
            preloader: Preloader::new(),
            tried: HashMap::new(),
            probes: Probes::default(),
        }
    }

    /// Changes the device that outputs on the default device play on, as
    /// [`Audio::open`] takes it.  The next sync opens the new device and
    /// closes the old, which ends the sounds on the old one and starts them
    /// again on the new from where they are.  Outputs on named devices play
    /// on unbroken.
    pub fn route(&mut self, default: &Device) {
        self.default = default.clone();
    }

    /// Returns why each output that cannot play cannot: its device is not
    /// there, cannot be opened, does not answer, or has stopped, or its
    /// channels lie past those of the device.  An output whose device is
    /// being opened for the first time tells nothing until the device
    /// answers, or for five seconds.
    pub fn problems(&self) -> Vec<(OutputId, Fault)> {
        self.patch
            .outputs()
            .iter()
            .filter_map(|patched| {
                if self.opener.unanswered(&patched.key) {
                    return Some((patched.id, Fault::Unanswered));
                }
                let fault = match self.mixers.get(&patched.key)? {
                    Err(fault) => fault.clone(),
                    Ok(mixer) => mixer.failure().map(Fault::Stopped).or_else(|| {
                        let channels = mixer.channels();
                        (patched.channels.needs() > channels).then_some(Fault::Channels(channels))
                    })?,
                };
                Some((patched.id, fault))
            })
            .collect()
    }

    /// Returns how often the interface should look again while a device is
    /// being opened or asked about, has failed in a way that is tried again,
    /// or is open with fewer channels than its outputs need, since only a
    /// sync takes in what the threads of the devices answer, tries a device
    /// again, and looks for more channels, and an idle interface runs none.
    /// A device that is fine, or that cannot be tried again, asks for no
    /// look.  A sound that GO waits for to open asks for a look every tick,
    /// which the clock gives while a cue runs, but not while all are paused.
    pub fn checks(&self) -> Option<Duration> {
        let failing = self.mixers.values().any(|mixer| match mixer {
            Ok(mixer) => mixer.failure().is_some() || mixer.waiting(),
            Err(fault) => fault.retried(),
        });
        let short = self.patch.needs().iter().any(|need| self.short(need));
        let slow = (failing || short || self.opener.busy()).then_some(RETRY);
        self.preloader.hurrying().then_some(TICK).or(slow)
    }

    /// Makes the sound match `workspace`, and returns the commands that fail
    /// the files whose sound could not start.  The sounds that runs may start
    /// within `ahead` seconds, those of `next`, the cues that
    /// [`Workspace::ahead`] finds, among them, are made ready once those that
    /// start now have taken theirs, unless there is no audio device to hear
    /// them on.
    pub fn catch_up(
        &mut self,
        workspace: &Workspace,
        next: &[(&Cue, f64)],
        ahead: f64,
    ) -> Vec<Command> {
        self.patched(Patch::of(workspace.outputs(), &self.default));
        self.arrived();
        self.revived();
        self.preloader.collect();
        self.mixers
            .values_mut()
            .filter_map(|mixer| mixer.as_mut().ok())
            .for_each(Mixer::collect);
        let failures = self.play(workspace);
        if self.mixers.values().any(Result::is_ok) {
            let upcoming = self.upcoming_on(workspace, next, ahead);
            self.preloader.want(upcoming);
        }
        failures
    }
}
