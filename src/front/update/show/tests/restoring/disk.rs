// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns a show file in a new temporary directory, the kept file of the
/// show, and a keeper that keeps in that directory
fn on_disk() -> (TempDir, PathBuf, PathBuf, Keeper) {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    let unsaved_directory = directory.path().join("unsaved");
    write(&file, SHOW, Synced).expect("the show can be written");
    let kept = kept_file(&unsaved_directory, Some(&file));
    (directory, file, kept, Keeper::new(Some(unsaved_directory)))
}

/// Returns the show that opens from a show file and the kept file that
/// `prepare` makes, read through a keeper as opening reads them
fn opened_from_disk(prepare: impl FnOnce(&Path)) -> App {
    let (_directory, file, kept, keeper) = on_disk();
    prepare(&kept);
    App::default().opened(Read::new(Some(file), keeper.reader().as_ref()))
}

fn kept_in(file: &Path, bytes: &[u8]) {
    fs::create_dir_all(file.parent().expect("a kept file has a directory"))
        .expect("the directory can be made");
    fs::write(file, bytes).expect("the kept file can be written");
}

#[test]
fn kept_file_cut_off_in_a_character_is_told_and_the_saved_show_opens() {
    // A crash can leave the file ending halfway through a character
    let app = opened_from_disk(|kept| kept_in(kept, &[b'a', 0xC3]));
    assert!(note(&app).starts_with(BRING_BACK), "{}", note(&app));
    assert!(note(&app).contains("UTF-8"), "{}", note(&app));
    assert_saved_show_on_screen(&app);
}

#[cfg(unix)]
#[test]
fn directory_in_place_of_a_kept_file_is_told_by_why_and_the_saved_show_opens() {
    let app = opened_from_disk(|kept| {
        fs::create_dir_all(kept).expect("the directory can be made");
    });
    assert_told(
        &app,
        "is a directory, set aside as storm.cinq.toml.unreadable",
    );
    assert_saved_show_on_screen(&app);
}

#[test]
fn kept_file_that_is_a_show_comes_back_as_one_change_through_the_keeper() {
    let kept = SHOW.replace("Note", "Changed");
    let app = opened_from_disk(|file| kept_in(file, kept.as_bytes()));
    assert_eq!(app.problems.file, None);
    assert!(app.show.unsaved());
}

/// Checks that a kept file of `bytes` is told as failing, with a note that
/// ends as given, set aside, and replaced by the next change
fn assert_set_aside_and_replaced(bytes: &[u8], ending: &str) {
    let (_directory, file, kept, mut keeper) = on_disk();
    kept_in(&kept, bytes);
    let app = App::default().opened(Read::new(Some(file), keeper.reader().as_ref()));
    assert!(note(&app).starts_with(BRING_BACK), "{}", note(&app));
    assert!(note(&app).ends_with(ending), "{}", note(&app));
    assert!(!kept.exists());
    let changed = renamed(app, "Cue");
    assert_eq!(kept_by(&mut keeper, &changed), None);
    keeper.settled();
    let aside = kept.with_file_name("storm.cinq.toml.unreadable");
    assert_eq!(fs::read(aside).ok().as_deref(), Some(bytes));
    assert_eq!(fs::read_to_string(&kept).ok(), Some(text_of(&changed)));
}

#[test]
fn kept_file_that_cannot_be_read_is_set_aside_so_that_the_next_change_keeps_it() {
    assert_set_aside_and_replaced(
        b"\xFFfirst",
        "UTF-8, set aside as storm.cinq.toml.unreadable",
    );
}

#[test]
fn files_set_aside_one_after_another_are_all_kept() {
    let (directory, file, kept, keeper) = on_disk();
    let reader = keeper.reader().expect("the keeper has a directory");
    kept_in(&kept, b"\xFFfirst");
    let first = reader
        .read(Some(&file), directory.path(), None)
        .expect_err("the file is damaged");
    assert!(
        first.ends_with("set aside as storm.cinq.toml.unreadable"),
        "{first}"
    );
    kept_in(&kept, b"\xFFsecond");
    let reason = reader
        .read(Some(&file), directory.path(), None)
        .expect_err("the file is damaged");
    assert!(reason.ends_with("set aside as storm.cinq.toml.unreadable.2"));
    let aside = |name: &str| fs::read(kept.with_file_name(name)).ok();
    assert_eq!(
        aside("storm.cinq.toml.unreadable"),
        Some(b"\xFFfirst".to_vec())
    );
    assert_eq!(
        aside("storm.cinq.toml.unreadable.2"),
        Some(b"\xFFsecond".to_vec())
    );
    assert_eq!(reader.read(Some(&file), directory.path(), None), Ok(None));
}

#[test]
fn kept_file_that_reads_but_is_not_a_show_is_set_aside_so_that_the_next_change_keeps_it() {
    // A crash or a full disk can cut a kept file short
    assert_set_aside_and_replaced(
        b"[[list]]\nname = \"Ma",
        ", set aside as storm.cinq.toml.unreadable",
    );
}

#[test]
fn kept_file_that_is_a_show_stays_in_place_as_it_comes_back() {
    let (directory, file, kept, keeper) = on_disk();
    kept_in(&kept, SHOW.as_bytes());
    let reader = keeper.reader().expect("the keeper has a directory");
    assert!(matches!(
        reader.read(Some(&file), directory.path(), None),
        Ok(Some(_))
    ));
    assert!(kept.exists());
}
