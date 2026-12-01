// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Data directories that `XDG_DATA_HOME` and `XDG_DATA_DIRS` give, with
/// `/home/alice` as the home directory
#[cfg(unix)]
fn data(home: Option<&str>, dirs: Option<&str>) -> Vec<PathBuf> {
    data_directories(
        home.map(OsString::from),
        dirs.map(OsStr::new),
        Some(PathBuf::from("/home/alice")),
    )
}

#[cfg(unix)]
#[test]
fn data_directories_default_as_the_xdg_specification_sets_out() {
    let defaults =
        ["/home/alice/.local/share", "/usr/local/share", "/usr/share"].map(PathBuf::from);
    assert_eq!(data(None, None), defaults);
    assert_eq!(data(Some(""), Some("")), defaults);
    assert_eq!(data(Some("data"), Some("share:other/share")), defaults);
}

#[cfg(unix)]
#[test]
fn data_directories_put_the_users_first_and_skip_relative_paths() {
    let found = data(Some("/data"), Some("/nix/profile/share:share:/usr/share"));
    assert_eq!(
        found,
        ["/data", "/nix/profile/share", "/usr/share"].map(PathBuf::from)
    );
}

#[test]
fn missing_tutorial_names_every_directory_searched() {
    let directories = ["a", "b", "c"].map(PathBuf::from);
    let missing = |count| not_found("tutorial.pdf", &directories[..count]);
    assert_eq!(missing(0), "cannot find tutorial.pdf");
    assert_eq!(missing(1), "cannot find tutorial.pdf in a");
    assert_eq!(missing(2), "cannot find tutorial.pdf in a or b");
    assert_eq!(missing(3), "cannot find tutorial.pdf in a, b, or c");
}

/// Records the target that an opener is asked to open
fn recording(
    seen: &std::cell::RefCell<Vec<OsString>>,
) -> impl FnOnce(&OsStr) -> Result<(), String> {
    |target| {
        seen.borrow_mut().push(target.to_owned());
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn configuration_file_is_made_and_then_opened() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("nested/config.toml");
    let seen = Default::default();
    assert_eq!(edit_config_with(&file, recording(&seen)), Ok(()));
    assert_eq!(*seen.borrow(), [file.clone().into_os_string()]);
    assert!(std::fs::read_to_string(&file).unwrap().contains("cinq(5)"));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn configuration_file_that_is_there_stays_as_it_is() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("config.toml");
    std::fs::write(&file, "osc_listen = 1\n").unwrap();
    assert_eq!(edit_config_with(&file, |_| Ok(())), Ok(()));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "osc_listen = 1\n");
}

#[test]
fn configuration_file_that_cannot_be_made_is_told_and_not_opened() {
    let directory = tempfile::tempdir().unwrap();
    let blocker = directory.path().join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let file = blocker.join("config.toml");
    let seen = Default::default();
    let told = edit_config_with(&file, recording(&seen)).unwrap_err();
    assert!(told.starts_with(&format!("Cannot make {}: ", file.display())));
    assert!(seen.borrow().is_empty());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn failure_of_the_opener_goes_back_as_it_told_it() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("config.toml");
    let told = edit_config_with(&file, |_| Err("no opener".to_owned()));
    assert_eq!(told, Err("no opener".to_owned()));
}

#[test]
fn tutorial_is_opened_from_the_first_directory_that_holds_it() {
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let empty = tempfile::tempdir().unwrap();
    let held = |directory: &tempfile::TempDir| {
        let file = directory.path().join("tutorial.pdf");
        std::fs::write(&file, "").unwrap();
        file
    };
    let (wanted, _later) = (held(&first), held(&second));
    let places = vec![
        empty.path().to_owned(),
        first.path().to_owned(),
        second.path().to_owned(),
    ];
    let seen = Default::default();
    assert_eq!(
        open_tutorial_in((places, "tutorial.pdf"), recording(&seen)),
        Ok(())
    );
    assert_eq!(*seen.borrow(), [wanted.into_os_string()]);
}

#[test]
fn missing_tutorial_is_told_in_one_line_and_not_opened() {
    let empty = tempfile::tempdir().unwrap();
    let seen = Default::default();
    let told = open_tutorial_in(
        (vec![empty.path().to_owned()], "tutorial.pdf"),
        recording(&seen),
    );
    assert_eq!(told, Err("The tutorial is not installed".to_owned()));
    assert!(seen.borrow().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn tutorial_is_looked_for_under_doc_cinq_in_the_data_directories() {
    let (directories, name) = tutorial_places();
    assert_eq!(name, "doc/cinq/tutorial.pdf");
    assert!(!directories.is_empty());
    assert!(directories.iter().all(|directory| directory.is_absolute()));
}
