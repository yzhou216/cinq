// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the watch over the files that cues have read, which wakes the
//! interface only for a file that is not as its cue saw it

use std::{fs, time::Duration};

use iced::futures::{FutureExt, StreamExt};

use super::recheck::{directory, looked_at, read};
use crate::{
    back::{
        Workspace,
        audio::tests::silence,
        load::{Watch, watch, watch::following},
    },
    waiting,
};

/// Time between the looks of a watch at its files
const EVERY: Duration = Duration::from_millis(10);

fn watched(workspace: &Workspace) -> Vec<Watch> {
    Watch::all(workspace, workspace.to_recheck())
}

/// Returns how long the watch of the files that have been read takes to
/// wake, which is a few intervals unless the machine is busy, and fails the
/// test if it does not wake
fn waking(workspace: &Workspace) -> Duration {
    let mut woken = watch(watched(workspace), EVERY).boxed();
    waiting::latency("the watch waking", || woken.next().now_or_never().flatten())
}

/// Returns the time to watch for a wake that must not come, which is ten
/// times as long as `control`, a watch that did wake, took, and at least
/// twenty intervals.  A watch that is merely slow stays silent for any fixed
/// time, so that the time follows what the control showed.
fn quiet_window(control: Duration) -> Duration {
    (control * 10).max(EVERY * 20)
}

fn stays_quiet(workspace: &Workspace, window: Duration) -> bool {
    let mut woken = watch(watched(workspace), EVERY).boxed();
    waiting::quiet_for(window, || woken.next().now_or_never().flatten().is_some())
}

#[test]
fn files_that_stay_as_they_were_never_wake_the_watch() {
    // Control that does wake, on a file of its own, sets how long to watch
    let control = directory();
    let changing = read(&control, &["good.wav"]);
    fs::write(control.path().join("good.wav"), silence(2.0)).expect("the file can be written");
    let window = quiet_window(waking(&changing));
    let directory = directory();
    assert!(stays_quiet(
        &read(&directory, &["good.wav", "fake.wav"]),
        window
    ));
}

#[test]
fn file_that_changes_wakes_the_watch() {
    let directory = directory();
    let workspace = read(&directory, &["good.wav"]);
    fs::write(directory.path().join("good.wav"), silence(2.0)).expect("the file can be written");
    waking(&workspace);
}

#[test]
fn file_that_goes_wakes_the_watch_once_and_wakes_it_again_when_it_comes_back() {
    let directory = directory();
    let workspace = read(&directory, &["good.wav"]);
    let path = directory.path().join("good.wav");
    let kept = fs::read(&path).expect("the file can be read");
    fs::remove_file(&path).expect("the file can be removed");
    let window = quiet_window(waking(&workspace));
    let gone = looked_at(workspace);
    assert!(stays_quiet(&gone, window));
    fs::write(&path, kept).expect("the file can be written");
    waking(&gone);
}

#[test]
fn reading_a_file_anew_gives_the_next_watch_another_identity() {
    let directory = directory();
    let workspace = read(&directory, &["good.wav"]);
    let before = watched(&workspace);
    fs::remove_file(directory.path().join("good.wav")).expect("the file can be removed");
    assert_ne!(watched(&looked_at(workspace)), before);
}

#[test]
fn look_that_panics_costs_one_interval_and_not_the_watch() {
    let directory = directory();
    let workspace = read(&directory, &["good.wav"]);
    let every = Duration::from_millis(10);
    let looks = std::cell::Cell::new(0);
    let mut woken = following(watched(&workspace), every, move |_| {
        looks.set(looks.get() + 1);
        assert!(looks.get() > 1, "the look failed");
        true
    })
    .boxed();
    waiting::until("the watch waking after a look that panicked", || {
        woken.next().now_or_never().flatten()
    });
}
