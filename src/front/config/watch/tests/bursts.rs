// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs, io, iter,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

use tempfile::TempDir;

use super::super::{SETTLE, place::watch_nearest, settled};

#[cfg(unix)]
#[test]
fn changes_by_the_real_path_of_a_linked_directory_touch_the_file() -> io::Result<()> {
    use std::os::unix::fs::symlink;

    use notify::{Event, EventKind, event::CreateKind};

    use super::super::place::{names, touches};

    let home = TempDir::new()?;
    let real = home.path().join("real");
    fs::create_dir(&real)?;
    let link = home.path().join("link");
    symlink(&real, &link)?;
    let file = link.join("config.toml");
    // FSEvents on Darwin reports a change past every symbolic link
    let event = Event::new(EventKind::Create(CreateKind::File))
        .add_path(real.canonicalize()?.join("config.toml"));
    assert!(touches(
        &[Ok(event)],
        &names(&file, std::slice::from_ref(&link))
    ));
    Ok(())
}

#[test]
fn a_directory_made_and_removed_in_one_burst_still_touches_the_file() {
    use notify::{
        Event, EventKind,
        event::{CreateKind, RemoveKind},
    };

    use super::super::place::touches;

    let directory = PathBuf::from("config").join("cinq");
    let file = directory.join("config.toml");
    // FSEvents on Darwin reports a directory removed soon after it was made
    // as both at once, and a debouncer takes that pair for a directory that
    // never was
    let burst = [
        Ok(Event::new(EventKind::Create(CreateKind::Folder)).add_path(directory.clone())),
        Ok(Event::new(EventKind::Remove(RemoveKind::Folder)).add_path(directory)),
    ];
    assert!(touches(&burst, &[file]));
}

#[test]
fn events_that_come_close_together_make_one_burst() {
    let (sender, incoming) = mpsc::channel();
    (0..3).for_each(|_| {
        let _ = sender.send(Err(notify::Error::generic("again")));
    });
    let burst = settled(&incoming).expect("the events came");
    assert_eq!(burst.len(), 3);
    // Watcher that has gone sends no more
    drop(sender);
    assert!(settled(&incoming).is_none());
}

#[test]
fn events_that_come_far_apart_make_bursts_of_their_own() {
    let (sender, incoming) = mpsc::channel();
    let slow = thread::spawn(move || {
        let _ = sender.send(Err(notify::Error::generic("first")));
        thread::sleep(SETTLE * 4);
        let _ = sender.send(Err(notify::Error::generic("second")));
    });
    let sizes = iter::from_fn(|| settled(&incoming))
        .map(|burst| burst.len())
        .collect::<Vec<_>>();
    assert_eq!(sizes, [1, 1]);
    slow.join().expect("the sending thread ran");
}

#[test]
fn a_directory_that_vanishes_before_it_is_watched_gives_way_to_the_next_up() -> io::Result<()> {
    let home = TempDir::new()?;
    let nearest = home.path().join("config").join("cinq");
    fs::create_dir_all(&nearest)?;
    let file = nearest.join("config.toml");
    // Directory goes after the check that it exists, so watching it fails
    let add = |directory: &Path| {
        if directory == nearest {
            fs::remove_dir(directory)?;
        }
        directory
            .is_dir()
            .then_some(())
            .ok_or_else(notify::Error::path_not_found)
    };
    let watched = watch_nearest(&file, add).map_err(io::Error::other)?;
    assert_eq!(watched, Some(home.path().join("config")));
    Ok(())
}

#[test]
fn a_directory_that_refuses_the_watch_but_is_there_is_an_error() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    let refuse =
        |directory: &Path| Err(notify::Error::generic("refused").add_path(directory.into()));
    let error = watch_nearest(&file, refuse).expect_err("the nearest directory refuses the watch");
    assert_eq!(error.paths, [home.path()]);
    Ok(())
}

#[test]
fn a_rescan_after_lost_events_touches_the_file() {
    use notify::{Event, EventKind, event::Flag};

    use super::super::place::touches;

    // Where inotify overflows, the changes between are gone
    let lost = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    assert!(touches(
        &[Ok(lost)],
        &[PathBuf::from("config").join("config.toml")]
    ));
}
