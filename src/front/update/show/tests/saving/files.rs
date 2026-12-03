// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[cfg(unix)]
#[test]
fn refused_save_tells_its_kind_without_paths_or_error_numbers() {
    use std::os::unix::fs::PermissionsExt;
    let directory = temporary();
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o500))
        .expect("the directory can be made read only");
    let file = directory.path().join("storm.cinq.toml");
    let refused = write(&file, "text", Cached);
    // Restored first, so that the directory can go
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700))
        .expect("the directory can be restored");
    // Root writes anywhere, so that nothing is refused
    if let Err(error) = refused {
        assert_eq!(
            crate::front::update::show::saving::refused(&file, &error),
            "permission denied"
        );
    }
}

#[test]
fn chosen_file_gets_the_ending_of_a_show_whatever_toml_ending_it_has() {
    [
        ("storm", STORM),
        ("storm.toml", STORM),
        ("storm.cinq.toml", STORM),
        // Darwin may add a toml to the ending that the operator typed
        ("storm.toml.toml", STORM),
        ("storm.cinq.toml.toml", STORM),
        ("storm.v2", "/shows/storm.v2.cinq.toml"),
        ("storm.v2.cinq.toml", "/shows/storm.v2.cinq.toml"),
        ("storm.cinq", "/shows/storm.cinq.cinq.toml"),
        (".toml", "/shows/.toml.cinq.toml"),
    ]
    .into_iter()
    .for_each(|(chosen, saved)| {
        assert_eq!(
            with_extension(&Path::new("/shows").join(chosen)),
            Path::new(saved),
            "{chosen}"
        );
    });
}

#[cfg(unix)]
#[test]
fn saving_keeps_the_permissions_of_the_show_and_the_link_to_it() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let directory = temporary();
    let show = directory.path().join("storm.cinq.toml");
    fs::write(&show, SHOW).expect("the show can be written");
    fs::set_permissions(&show, fs::Permissions::from_mode(0o640))
        .expect("the permissions can be set");
    let link = directory.path().join("link.cinq.toml");
    symlink(&show, &link).expect("the link can be made");
    write(&link, "changed", Synced).expect("the show can be saved");
    assert_eq!(fs::read_to_string(&show).ok().as_deref(), Some("changed"));
    assert!(fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.file_type().is_symlink()));
    let mode = fs::metadata(&show).map(|metadata| metadata.permissions().mode() & 0o777);
    assert_eq!(mode.ok(), Some(0o640));
}

#[cfg(unix)]
#[test]
fn saving_through_a_link_to_a_file_that_is_not_there_creates_that_file() {
    use std::os::unix::fs::symlink;

    let directory = temporary();
    let show = directory.path().join("storm.cinq.toml");
    let middle = directory.path().join("middle.cinq.toml");
    let link = directory.path().join("link.cinq.toml");
    symlink("storm.cinq.toml", &middle).expect("the link can be made");
    symlink("middle.cinq.toml", &link).expect("the link can be made");
    write(&link, "changed", Synced).expect("the show can be saved");
    assert_eq!(fs::read_to_string(&show).ok().as_deref(), Some("changed"));
    assert!(fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.file_type().is_symlink()));
}

#[test]
fn saving_writes_the_text_that_the_file_holds_and_marks_the_show_saved() {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    let changed = renamed(storm(), "Cue");
    let messages = run(changed.save_to(file.clone()));
    let [Message::Report(Report::Saved(saved))] = messages.as_slice() else {
        panic!("saving gives one answer");
    };
    assert_eq!(saved.result, Ok(()));
    assert_eq!(
        fs::read_to_string(&file).ok(),
        Some(changed.workspace.show(file.parent()))
    );
    assert!(!changed.saved(saved.clone()).show.unsaved());
}
