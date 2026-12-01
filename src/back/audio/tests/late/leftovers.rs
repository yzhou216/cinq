// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{fs, path::Path};

use super::{
    super::{
        fakes::Gate,
        routing::{on_both, readied, started},
    },
    render, synced,
};
use crate::{
    back::{
        Audio, Command, CueId, READY_AHEAD, Workspace,
        audio::sound::{
            mixer::Mix,
            preload::{Preloader, opened},
        },
        workspace::tests::GO,
    },
    waiting,
};

fn holding(path: &Path) -> usize {
    fs::read_dir("/proc/self/fd").map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter(|entry| fs::read_link(entry.path()).is_ok_and(|target| target == path))
            .count()
    })
}

/// Syncs `audio` and renders its mixes until nothing holds the file at
/// `path` open any more
fn released(audio: &mut Audio, workspace: &Workspace, mixes: [&mut Mix; 2], path: &Path) {
    let [first, second] = mixes;
    waiting::until("the files closing", || {
        render(first, 80);
        render(second, 80);
        audio.sync(workspace.clone(), READY_AHEAD);
        (holding(path) == 0).then_some(())
    });
}

#[cfg(target_os = "linux")]
#[test]
fn many_gos_made_ready_ahead_leave_no_file_open_once_the_cue_has_stopped() {
    let (mut audio, workspace, mut mix_a, mut mix_b, directory) = on_both();
    let path = directory.path().join("silence.wav");
    let workspace = started(&mut audio, workspace, 2);
    // The mixes render in between, as devices do, so that their rings of
    // commands do not fill
    let workspace = (0..15).fold(workspace, |workspace, _| {
        render(&mut mix_a, 400);
        render(&mut mix_b, 400);
        let ready = readied(&mut audio, workspace);
        audio.sync(ready.apply(GO), READY_AHEAD)
    });
    let stopped = audio.sync(workspace.apply(Command::Stop(CueId(1))), READY_AHEAD);
    released(&mut audio, &stopped, [&mut mix_a, &mut mix_b], &path);
    assert!(audio.voices.is_empty());
    assert!(!audio.preloader.hurrying());
}

#[cfg(target_os = "linux")]
#[test]
fn many_gos_that_wait_on_a_hung_drive_leave_no_thread_or_file_behind_once_it_wakes() {
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, mut mix_b, directory) = on_both();
    let path = directory.path().join("silence.wav");
    let hang = gate.clone();
    audio.preloader = Preloader::with(move |wanted| {
        hang.pass();
        opened(wanted)
    });
    gate.close();
    let workspace = (0..8).fold(workspace, |workspace, _| {
        let fired = synced(&mut audio, workspace);
        assert!(audio.preloader.hurrying(), "the files are opening");
        let stopped = audio.sync(fired.apply(Command::Stop(CueId(1))), READY_AHEAD);
        assert!(
            !audio.preloader.hurrying(),
            "a stopped run is not waited for"
        );
        stopped
            .apply(Command::Standby {
                list: 0,
                cue: Some(CueId(1)),
            })
            .apply(GO)
    });
    let stopped = audio.sync(workspace.apply(Command::Stop(CueId(1))), READY_AHEAD);
    gate.release();
    released(&mut audio, &stopped, [&mut mix_a, &mut mix_b], &path);
    assert!(audio.voices.is_empty());
    assert!(!audio.preloader.hurrying());
    assert_eq!(audio.checks(), None);
}
