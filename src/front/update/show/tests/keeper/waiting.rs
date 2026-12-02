// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use super::*;

#[test]
fn reading_kept_changes_waits_for_the_newest_change_sent_before_the_asking() {
    let (mut keeper, _directory) = keeper();
    let reader = keeper.reader().expect("the keeper has a directory");
    let file = Some(Path::new(STORM));
    assert_eq!(reader.read(file, Path::new("/shows"), None), Ok(None));
    let release = stalled(&keeper);
    let changed = renamed(storm(), "Cue");
    kept_by(&mut keeper, &changed);
    let later = renamed(changed, "Later");
    kept_by(&mut keeper, &later);
    let answer = reader.asked(file, Path::new("/shows"), None);
    drop(release);
    assert_eq!(answer.recv(), Ok(Ok(Some(text_of(&later)))));
}

#[test]
fn waiting_for_a_thread_that_a_slow_disk_holds_ends_at_the_limit() {
    let (keeper, _directory) = keeper();
    let release = stalled(&keeper);
    assert!(!keeper.settled_within(Duration::from_millis(50)));
    drop(release);
    assert!(keeper.settled_within(Duration::from_secs(10)));
}

#[test]
fn keeper_goes_on_keeping_after_a_job_panics() {
    let (mut keeper, directory) = keeper();
    keeper.after(|| panic!("the job failed"));
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let changed = renamed(storm(), "Cue");
    assert_eq!(kept_by(&mut keeper, &changed), None);
    assert!(
        keeper.settled_within(Duration::from_secs(10)),
        "the thread is still there to settle"
    );
    assert_eq!(fs::read_to_string(&kept).ok(), Some(text_of(&changed)));
}

#[test]
fn kept_file_holds_the_newest_of_ten_rapid_edits_while_the_disk_is_held() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let release = stalled(&keeper);
    let last = (1..=10).fold(storm(), |app, number| {
        let app = renamed(app, &format!("Cue {number}"));
        // Keeping never waits for the thread, which the disk holds
        assert_eq!(kept_by(&mut keeper, &app), None);
        app
    });
    drop(release);
    keeper.settled();
    let text = fs::read_to_string(&kept).expect("the newest change is written");
    assert_eq!(text, text_of(&last));
    assert!(text.contains("Cue 10"), "{text}");
}

#[test]
fn kept_file_goes_by_the_directory_of_the_show_at_the_time_it_is_kept() {
    let (mut keeper, directory) = keeper();
    // Windows takes a drive for the root of an absolute path
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let shows = root.join("shows");
    let elsewhere = root.join("elsewhere").join("storm.cinq.toml");
    let sound = Cue::new(CueId(1), "1", Kind::Audio, "Sound")
        .file("sound.ogg")
        .build();
    let text = fresh(vec![sound]).show(Some(&shows));
    let storm = App::default().opened(Read {
        directory: shows,
        ..found(Some(STORM), Some(&text), None)
    });
    let changed = renamed(storm, "Cue");
    let save = saving(&changed, &elsewhere.to_string_lossy());
    let saved = renamed(changed, "Later").saved(save);
    assert_eq!(kept_by(&mut keeper, &saved), None);
    keeper.settled();
    let kept = kept_file(directory.path(), Some(&elsewhere));
    let held = fs::read_to_string(&kept).expect("the change made since saving is kept");
    assert_eq!(held, text_of(&saved));
    assert!(held.contains("../shows/sound.ogg"), "{held}");
}

#[test]
fn keeper_holds_one_draft_while_the_disk_is_held_whatever_the_edits() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let release = stalled(&keeper);
    let last = (1..=200).fold(storm(), |app, number| {
        let app = renamed(app, &format!("Cue {number}"));
        assert_eq!(kept_by(&mut keeper, &app), None);
        assert_eq!(keeper.drafts_waiting(), 1);
        app
    });
    drop(release);
    keeper.settled();
    assert_eq!(keeper.drafts_waiting(), 0);
    assert_eq!(fs::read_to_string(&kept).ok(), Some(text_of(&last)));
}
