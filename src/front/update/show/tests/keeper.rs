// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use super::*;

#[test]
fn keeper_keeps_unsaved_changes_until_they_are_gone() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let app = storm();
    assert_eq!(kept_by(&mut keeper, &app), None);
    keeper.settled();
    assert!(!kept.exists());
    let changed = renamed(app, "Cue");
    assert_eq!(kept_by(&mut keeper, &changed), None);
    keeper.settled();
    assert_eq!(fs::read_to_string(&kept).ok(), Some(text_of(&changed)));
    assert_eq!(kept_by(&mut keeper, &changed.send(Command::Undo)), None);
    keeper.settled();
    assert!(!kept.exists());
}

#[test]
fn keeper_leaves_the_kept_changes_of_a_show_that_another_takes_the_place_of() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let changed = renamed(storm(), "Cue");
    kept_by(&mut keeper, &changed);
    let other = changed.opened(found(Some(CALM), Some(SHOW), None));
    assert_eq!(kept_by(&mut keeper, &other), None);
    keeper.settled();
    assert!(kept.exists());
}

#[test]
fn kept_changes_move_along_with_their_show() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let moved = "/elsewhere/storm.cinq.toml";
    let changed = renamed(storm(), "Cue");
    kept_by(&mut keeper, &changed);
    let save = saving(&changed, moved);
    let saved = renamed(changed, "Later").saved(save);
    assert_eq!(kept_by(&mut keeper, &saved), None);
    keeper.settled();
    assert!(!kept.exists());
    assert!(kept_file(directory.path(), Some(Path::new(moved))).exists());
}

#[test]
fn saving_over_another_show_takes_away_the_changes_kept_for_that_show() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    kept_by(&mut keeper, &renamed(storm(), "Cue"));
    let calm = renamed(storm(), "Cue").opened(found(Some(CALM), Some(SHOW), None));
    let changed = renamed(calm, "Later");
    kept_by(&mut keeper, &changed);
    keeper.settled();
    assert!(kept.exists());
    let save = saving(&changed, STORM);
    let saved = changed.saved(save);
    assert_eq!(kept_by(&mut keeper, &saved), None);
    keeper.settled();
    assert!(!kept.exists());
}

#[test]
fn show_named_through_a_parent_directory_keeps_its_changes_as_by_its_plain_path() {
    let kept = |file: &str| kept_file(Path::new("/unsaved"), Some(Path::new(file)));
    assert_eq!(kept("/shows/old/../storm.cinq.toml"), kept(STORM));
}

#[test]
fn keeper_tells_at_its_next_turn_why_a_change_failed() {
    let directory = temporary();
    // File where the directory of unsaved changes would go
    let blocked = directory.path().join("unsaved");
    fs::write(&blocked, "").expect("the file can be written");
    let mut keeper = Keeper::new(Some(blocked));
    let changed = renamed(storm(), "Cue");
    assert_eq!(kept_by(&mut keeper, &changed), None);
    keeper.settled();
    let failed = kept_by(&mut keeper, &changed);
    assert!(
        failed.as_deref().is_some_and(
            |why| why.starts_with("Cannot keep the unsaved changes to storm.cinq.toml: ")
        ),
        "{failed:?}"
    );
}

#[test]
fn keeper_makes_every_change_sent_to_it_before_it_goes() {
    let (mut keeper, directory) = keeper();
    let kept = kept_file(directory.path(), Some(Path::new(STORM)));
    let changed = renamed(storm(), "Cue");
    kept_by(&mut keeper, &changed);
    drop(keeper);
    assert_eq!(fs::read_to_string(&kept).ok(), Some(text_of(&changed)));
}

#[cfg(windows)]
#[test]
fn shows_on_other_drives_keep_their_changes_in_other_files() {
    let kept = |file: &str| kept_file(Path::new(r"C:\unsaved"), Some(Path::new(file)));
    let shows = Path::new(r"C:\unsaved\shows");
    assert_eq!(kept(r"C:\x\a.cinq.toml"), shows.join(r"C\x\a.cinq.toml"));
    assert_eq!(kept(r"D:\x\a.cinq.toml"), shows.join(r"D\x\a.cinq.toml"));
    assert_eq!(
        kept(r"\\server\share\x\a.cinq.toml"),
        shows.join(r"server\share\x\a.cinq.toml")
    );
    assert_eq!(kept(r"\\?\C:\x\a.cinq.toml"), kept(r"C:\x\a.cinq.toml"));
    assert_eq!(kept(r"C:\x\..\a.cinq.toml"), kept(r"C:\a.cinq.toml"));
}

#[test]
fn reading_kept_changes_waits_for_the_newest_change_sent_before_the_asking() {
    let (mut keeper, _directory) = keeper();
    let reader = keeper.reader().expect("the keeper has a directory");
    let file = Some(Path::new(STORM));
    assert_eq!(reader.read(file, Path::new("/shows")), Ok(None));
    let release = stalled(&keeper);
    let changed = renamed(storm(), "Cue");
    kept_by(&mut keeper, &changed);
    let later = renamed(changed, "Later");
    kept_by(&mut keeper, &later);
    let answer = reader.asked(file, Path::new("/shows"));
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
