// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sounds of the runs that the workspace has, each on the devices of the
//! outputs that its cue sends to
//!
//! A run whose sends change while it plays ramps to its new gains.  One
//! that comes to play on other devices starts again on them only, from
//! where it is, as a sound cannot move from one device to another, while
//! its sounds on the devices it keeps play on unbroken.

mod begin;

use std::collections::HashMap;

use begin::{started, targets};
use itertools::Itertools;

use crate::{
    back::{
        Active, Clip, Command, Cue, CueId, Problem, Workspace,
        audio::{
            Audio,
            patch::{Gains, Key},
            sound::{
                mixer::{Mixers, channels_of},
                preload::{Preloader, Wanted},
                voice::Voice,
            },
        },
        failure::unplayable,
    },
    warn,
};

/// Cues whose sound plays, each with its active run and its clip
type Sounding<'a> = HashMap<CueId, (&'a Cue, &'a Active, Clip)>;

impl Audio {
    pub(in crate::back::audio) fn play(&mut self, workspace: &Workspace) -> Vec<Command> {
        let Self {
            patch,
            mixers,
            voices,
            begun,
            preloader,
            ..
        } = self;
        let sounding = sounding(workspace);
        let (mut kept, ended) = settled(std::mem::take(voices), &sounding);
        ended.into_values().for_each(|voice| voice.stop(mixers));
        let (playing, failures): (Vec<_>, Vec<Command>) = sounding
            .into_iter()
            .map(|(id, (cue, active, clip))| {
                let gains = patch.gains(&workspace.sends(cue), |key| channels_of(mixers, key));
                let wanted = workspace.path(cue).map(|path| Wanted::new(path, clip));
                // A voice that starts now has the clock of its run ahead of
                // its sound, which the sync puts right only once it ends, so
                // that its other devices join from the next sync on
                let voice = if let Some(voice) = kept.remove(&id) {
                    reconciled(mixers, preloader, voice, gains, wanted, active).map(Some)
                } else if active.panicked() {
                    // Its file may open within the fade, and no sound starts
                    Ok(None)
                } else {
                    let again = begun.get(&id) == Some(&active.run);
                    let preloader = (!again).then_some(&mut *preloader);
                    started(mixers, &gains, preloader, wanted.as_ref(), active, clip)
                };
                voice
                    .map(|voice| voice.map(|voice| (id, voice.followed(active))))
                    .map_err(|reason| unplayable(workspace, cue, reason))
            })
            .partition_result();
        preloader.dismiss();
        let playing: HashMap<_, _> = playing.into_iter().flatten().collect();
        *begun = playing.iter().map(|(&id, voice)| (id, voice.run)).collect();
        *voices = playing;
        let reports = reports(workspace, voices, mixers);
        failures.into_iter().chain(reports).collect()
    }
}

fn sounding(workspace: &Workspace) -> Sounding<'_> {
    workspace
        .active()
        .iter()
        .filter_map(|active| {
            let sound = active.sound()?;
            let cue = workspace.cue(active.id)?;
            Some((cue.id, (cue, active, sound)))
        })
        .collect()
}

/// Returns the voices whose run goes on, and those whose cue has stopped or
/// which GO has fired again
fn settled(
    voices: HashMap<CueId, Voice>,
    sounding: &Sounding,
) -> (HashMap<CueId, Voice>, HashMap<CueId, Voice>) {
    voices.into_iter().partition(|(id, voice)| {
        sounding
            .get(id)
            .is_some_and(|(_, active, _)| active.run == voice.run)
    })
}

/// Returns the voice of a run that goes on, as it plays on the devices that
/// `gains` name now.  Moving an output among the devices that it plays on
/// leaves the sound where it is.  A device that the run comes to play on
/// joins once a thread has opened the file for it, so that no sync waits on
/// a disk.
fn reconciled(
    mixers: &mut Mixers,
    preloader: &mut Preloader,
    voice: Voice,
    gains: Vec<(Key, Gains)>,
    wanted: Option<Wanted>,
    active: &Active,
) -> Result<Voice, String> {
    let voice = voice
        .retained(|key| gains.iter().any(|(wanted, _)| wanted == key), mixers)
        .routed(&gains, mixers);
    let missing: Vec<_> = gains
        .into_iter()
        .filter(|(key, _)| !voice.keys().contains(&key))
        .collect();
    // A run that a panic has hit takes no device, as no sound starts after it
    if missing.is_empty() || active.panicked() {
        return Ok(voice);
    }
    let Some(wanted) = wanted else {
        voice.stop(mixers);
        return Err(Problem::NoFile.to_string());
    };
    voice
        .joined(targets(mixers, &missing), preloader, &wanted, active)
        .map_err(|(reason, voice)| {
            voice.stop(mixers);
            reason
        })
}

/// Returns the commands that tell of the voices that were heard, and of those
/// whose sound stopped before its end
fn reports(workspace: &Workspace, voices: &HashMap<CueId, Voice>, mixers: &Mixers) -> Vec<Command> {
    let plays = |key: &Key| matches!(mixers.get(key), Some(Ok(mixer)) if mixer.failure().is_none());
    let heard = voices
        .iter()
        .filter_map(|(&id, voice)| voice.heard(workspace.active_of(id)?, plays));
    let cut = voices.iter().filter_map(|(&id, voice)| {
        let cue = workspace.cue(id)?;
        let clip = workspace.active_of(id)?.sound()?;
        voice
            .cut_short(clip, cue.sound_ends(clip)?, plays)
            .then(|| ended_early(workspace, cue))
    });
    heard.chain(cut).collect()
}

/// Returns the command that records that the sound of `cue` stopped before
/// its end, as it does where its file is cut short or holds more than two
/// channels, which the decoder refuses, and tells so on standard error, once
/// for the file.  Playing on by the clock of the show, the cue would stay
/// green and silent.
fn ended_early(workspace: &Workspace, cue: &Cue) -> Command {
    let reason = "its sound stopped early".to_owned();
    workspace
        .path(cue)
        .iter()
        .for_each(|path| warn::once(&format!("{}: {reason}", path.display())));
    unplayable(workspace, cue, reason)
}
