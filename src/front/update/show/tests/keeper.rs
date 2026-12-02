// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(unix)]
mod ending;
mod waiting;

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
        matches!(&failed, Some(Keeping::Failed(why))
            if why.starts_with("Cannot keep the unsaved changes to storm.cinq.toml: ")),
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
