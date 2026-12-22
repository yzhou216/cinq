// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

use futures::{FutureExt, StreamExt};

use super::recheck::{directory, looked_at, read};
use crate::{
    back::{
        Workspace,
        audio::tests::silence,
        bounded::Claims,
        load::{
            watch,
            watch::{Watch, following, looked},
        },
    },
    lock::lock,
    waiting,
};

/// Time between the looks of a watch at its files
const EVERY: Duration = Duration::from_millis(10);

fn watched(workspace: &Workspace) -> Arc<[Watch]> {
    Watch::all(workspace, workspace.to_recheck()).into()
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

#[cfg(unix)]
#[test]
fn pipe_among_the_files_does_not_hold_back_the_others() {
    use std::process::Command;

    let directory = directory();
    // Absent when read, so that the cue holds no stamp and the watch opens
    // the file to see whether it has come back
    let workspace = read(&directory, &["hung.wav", "good.wav"]);
    let made = Command::new("mkfifo")
        .arg(directory.path().join("hung.wav"))
        .status();
    assert!(
        made.as_ref().is_ok_and(std::process::ExitStatus::success),
        "{made:?}"
    );
    fs::write(directory.path().join("good.wav"), silence(2.0)).expect("the file can be written");
    waking(&workspace);
}

#[test]
fn file_that_never_answers_costs_one_wait_and_hides_no_change_after_it() {
    static BUSY: Claims<PathBuf> = Claims::new();
    let directory = directory();
    let files = watched(&read(&directory, &["good.wav", "fake.wav"]));
    let hung = files[0].clone();
    let (_held, blocked) = mpsc::channel::<()>();
    let blocked = Arc::new(Mutex::new(blocked));
    let (began, beginning) = mpsc::channel();
    // First file tells that its look began and then waits until the test
    // ends, as a stat on a dead mount does, and holds the lock meanwhile, so
    // that a second look at it waits too.  Every other file has changed.
    let look = move |file: &Watch| {
        if *file == hung {
            let _ = began.send(());
            let _ = lock(&blocked).recv();
        }
        true
    };
    let started = Instant::now();
    let first = looked(&BUSY, &files, Duration::from_millis(20), look.clone());
    // Helper that the first pass left has claimed the file once its look
    // began, however late the helper started
    assert!(beginning.recv_timeout(waiting::LIMIT).is_ok());
    let again = looked(&BUSY, &files, Duration::from_secs(5), look);
    assert!(first && again);
    // One short wait in all, and none for the file that still holds its helper
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn dropped_watch_ends_its_thread_without_waiting_out_the_interval() {
    /// Tells when the thread lets go of it, which is when the thread ends
    struct Ends(mpsc::Sender<()>);
    impl Drop for Ends {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    let (ended, ends) = mpsc::channel();
    let thread_owns = Ends(ended);
    let woken = following(Arc::new([]), Duration::from_secs(3600), move |_| {
        let _ = &thread_owns;
        false
    });
    drop(woken);
    assert!(ends.recv_timeout(waiting::LIMIT).is_ok());
}
