// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    file::{read_kept, remove},
    *,
};

fn kept_of(path: &str) -> PathBuf {
    kept_file(Path::new("/unsaved"), Some(Path::new(path)))
}

#[test]
fn kept_file_takes_away_a_directory_for_each_parent_mark() {
    assert_eq!(
        kept_of("/shows/storm.cinq.toml"),
        Path::new("/unsaved/shows/shows/storm.cinq.toml")
    );
    assert_eq!(
        kept_of("/a/b/../c.cinq.toml"),
        Path::new("/unsaved/shows/a/c.cinq.toml")
    );
    assert_eq!(
        kept_of("/../c.cinq.toml"),
        Path::new("/unsaved/shows/c.cinq.toml")
    );
    assert_eq!(
        kept_file(Path::new("/unsaved"), None),
        Path::new("/unsaved/untitled.cinq.toml")
    );
}

#[cfg(windows)]
#[test]
fn kept_file_leads_with_the_drive_or_the_share() {
    assert_eq!(
        kept_of(r"C:\shows\storm.cinq.toml"),
        Path::new(r"/unsaved")
            .join("shows")
            .join("C")
            .join("shows")
            .join("storm.cinq.toml")
    );
    assert_eq!(
        kept_of(r"\\server\share\storm.cinq.toml"),
        Path::new(r"/unsaved")
            .join("shows")
            .join(r"server\share")
            .join("storm.cinq.toml")
    );
}

#[test]
fn kept_file_that_reads_as_a_show_is_returned_and_a_missing_one_is_none() {
    let directory = temporary();
    let file = directory.path().join("kept.cinq.toml");
    assert_eq!(read_kept(&file, directory.path(), None), Ok(None));
    fs::write(&file, SHOW).expect("the file can be written");
    assert_eq!(
        read_kept(&file, directory.path(), None),
        Ok(Some(SHOW.to_owned()))
    );
    assert!(file.exists(), "a good file stays");
}

#[test]
fn kept_file_that_is_no_show_is_set_aside_without_losing_an_earlier_one() {
    let directory = temporary();
    let file = directory.path().join("kept.cinq.toml");
    let aside = |suffix: &str| directory.path().join(format!("kept.cinq.toml{suffix}"));
    fs::write(&file, "not [a show").expect("the file can be written");
    let reason = read_kept(&file, directory.path(), None).expect_err("the file is no show");
    assert!(
        reason.ends_with(", set aside as kept.cinq.toml.unreadable"),
        "{reason}"
    );
    assert!(!file.exists());
    fs::write(&file, "again [bad").expect("the file can be written");
    let reason = read_kept(&file, directory.path(), None).expect_err("the file is no show");
    assert!(reason.ends_with("kept.cinq.toml.unreadable.2"), "{reason}");
    assert_eq!(
        fs::read_to_string(aside(".unreadable")).ok().as_deref(),
        Some("not [a show")
    );
    assert_eq!(
        fs::read_to_string(aside(".unreadable.2")).ok().as_deref(),
        Some("again [bad")
    );
}

#[test]
fn removing_a_file_that_is_gone_is_no_error_but_any_other_failure_is() {
    let directory = temporary();
    let file = directory.path().join("kept.cinq.toml");
    assert!(remove(&file).is_ok(), "no such file");
    fs::write(&file, SHOW).expect("the file can be written");
    assert!(remove(&file).is_ok());
    assert!(!file.exists());
    // Failure of the system's own, which differs between systems
    let kind = fs::remove_file(directory.path())
        .expect_err("a directory is no file")
        .kind();
    assert_eq!(
        remove(directory.path()).map_err(|error| error.kind()),
        Err(kind),
        "a directory stays"
    );
}

#[test]
fn opening_reads_the_show_and_reports_it_as_opened() {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    fs::write(&file, SHOW).expect("the file can be written");
    let messages = run(open(Some(file.clone()), None));
    let [Message::Opened(read)] = messages.as_slice() else {
        panic!("one message is expected, not {messages:?}");
    };
    assert_eq!(read.file.as_deref(), Some(file.as_path()));
    assert_eq!(read.directory, directory.path());
    assert_eq!(read.text, Ok(Some(SHOW.to_owned())));
    assert_eq!(read.kept, Ok(None));
}

#[test]
fn unsaved_changes_are_kept_under_cinq_unsaved_of_a_state_directory() {
    if let Some(directory) = unsaved_directory() {
        assert!(directory.ends_with(Path::new("cinq").join("unsaved")));
    }
}

#[test]
fn revision_counts_only_a_change_of_the_show() {
    let app = storm();
    let version = app.show.version;
    let app = app.with_revision();
    assert_eq!(app.show.version, version);
    let changed = renamed(app, "Cue");
    assert_eq!(changed.show.version, version + 1);
    assert_eq!(changed.with_revision().show.version, version + 1);
}

#[test]
fn show_given_by_a_relative_path_is_read_by_its_absolute_path_from_the_start_directory() {
    let start = env::current_dir().expect("the program has a directory");
    let read = Read::new(Some(PathBuf::from("storm.cinq.toml")), None);
    assert_eq!(read.file, Some(start.join("storm.cinq.toml")));
    assert_eq!(read.directory, start);
}
