// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

use super::recheck::{directory, looked_at, read};
use crate::{
    back::{
        Command, CueId, Edit, Workspace,
        load::{Watched, watch::Watch},
    },
    testing::{GO, loaded, sound, temporary},
};

/// Serial of the opening of the show in these tests
const SHOW: u64 = 1;

/// Returns `watched` kept up to date for `workspace`, once it has checked
/// that it holds the files that a listing anew finds
fn kept(watched: Watched<u64>, workspace: &Workspace) -> Watched<u64> {
    let kept = watched.of(workspace, SHOW);
    let anew: Arc<[Watch]> = Watch::all(workspace, workspace.to_recheck()).into();
    assert_eq!(kept.files(), anew);
    kept
}

/// Returns the identity that the subscription gives the watch
fn identity(watched: &Watched<u64>) -> u64 {
    let mut hasher = DefaultHasher::new();
    watched.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn kept_files_follow_every_change_to_the_files_that_cues_hold() {
    let directory = directory();
    let elsewhere = temporary();
    let workspace = read(&directory, &["good.wav", "fake.wav"]);
    let first = kept(Watched::default(), &workspace);
    assert_eq!(first.files().len(), 2);
    let changes: [fn(Workspace) -> Workspace; 8] = [
        |workspace| workspace.apply(GO),
        |workspace| workspace.apply(Command::Stop(CueId(1))),
        |workspace| workspace.apply(Command::Delete(vec![CueId(2)])),
        |workspace| workspace.apply(Command::Undo),
        |workspace| workspace.apply(Command::Redo),
        |workspace| workspace.apply(Command::Undo),
        |workspace| workspace.apply(loaded(1, "good.wav", sound(2.0))),
        |workspace| workspace.apply(Command::Edit(CueId(2), Edit::File("good.wav".to_owned()))),
    ];
    let (watched, workspace) =
        changes
            .iter()
            .fold((first, workspace), |(watched, workspace), change| {
                let after = change(workspace);
                (kept(watched, &after), after)
            });
    kept(watched, &workspace.relocated(elsewhere.path()));
}

#[test]
fn files_kept_for_a_show_that_has_not_changed_them_are_not_listed_again() {
    let directory = directory();
    let workspace = read(&directory, &["good.wav", "fake.wav"]);
    let first = kept(Watched::default(), &workspace);
    let renamed = workspace.apply(Command::Edit(CueId(1), Edit::Name("Bells".to_owned())));
    let after_rename = kept(first.clone(), &renamed);
    // Listed again for the new revision, as the same files under the same
    // identity, so that the watch goes on
    assert_eq!(identity(&after_rename), identity(&first));
    let standby = renamed.apply(Command::Standby {
        list: 0,
        cue: Some(CueId(2)),
    });
    let after_standby = kept(after_rename.clone(), &standby);
    assert!(Arc::ptr_eq(&after_standby.files(), &after_rename.files()));
}

#[test]
fn file_read_anew_gives_the_watch_another_identity() {
    let directory = directory();
    let workspace = read(&directory, &["good.wav"]);
    let before = kept(Watched::default(), &workspace);
    std::fs::remove_file(directory.path().join("good.wav")).expect("the file can be removed");
    let after = kept(before.clone(), &looked_at(workspace));
    assert_ne!(identity(&after), identity(&before));
}
