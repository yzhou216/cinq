// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod faults;

use std::{
    fs,
    io::{self, Write},
    iter,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use futures::executor;
use iced::futures::{StreamExt, future};
use tempfile::TempDir;

use super::{Errors, SETTLE, settled, watch, watch_nearest};
use crate::{
    front::config::{Config, Source},
    waiting,
};

/// Text of a file that chooses a keymap of its own, which the defaults lack
const BOOTH: &str = "keymap = \"booth\"\n[keymaps.booth]\nfrom = \"vi\"\n";

fn until(configs: &mpsc::Receiver<Config>, wanted: impl Fn(&Config) -> bool) {
    let found =
        iter::from_fn(|| configs.recv_timeout(waiting::LIMIT).ok()).any(|config| wanted(&config));
    assert!(found, "the watcher sent no such configuration");
}

fn from_file(name: &'static str) -> impl Fn(&Config) -> bool {
    move |config| matches!(config.source, Source::File(_)) && config.keymap.name() == name
}

fn defaults(config: &Config) -> bool {
    matches!(config.source, Source::Missing(_))
}

fn watched(file: PathBuf, errors: Errors) -> mpsc::Receiver<Config> {
    let (sender, configs) = mpsc::channel();
    thread::spawn(move || {
        executor::block_on(watch(file, errors).for_each(|config| {
            let _ = sender.send(config);
            future::ready(())
        }));
    });
    configs
}

/// Standard error that takes nothing written to it, as a terminal paused
/// with Control+s does
struct Paused;

impl Write for Paused {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        loop {
            thread::park();
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn keys_follow_the_file_as_it_comes_changes_and_goes() -> io::Result<()> {
    let home = TempDir::new()?;
    // Directories of the file, which come later as well
    let directory = home.path().join("config").join("cinq");
    let file = directory.join("config.toml");
    let configs = watched(file.clone(), Errors::Log(Box::new(io::sink())));
    until(&configs, defaults);
    fs::create_dir_all(&directory)?;
    fs::write(&file, BOOTH)?;
    until(&configs, from_file("booth"));
    // Saved as editors often save, by renaming another file over it
    let draft = directory.join("config.toml.draft");
    fs::write(&draft, "keymap = \"vi\"\n")?;
    fs::rename(&draft, &file)?;
    until(&configs, from_file("vi"));
    fs::remove_file(&file)?;
    until(&configs, defaults);
    Ok(())
}

#[test]
fn reading_the_file_does_not_make_the_watcher_read_it_again() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BOOTH)?;
    let start = Instant::now();
    let configs = watched(file, Errors::Log(Box::new(io::sink())));
    until(&configs, from_file("booth"));
    // The first reading shows how long the watcher takes to send what it
    // has seen, which a slow machine makes longer, so that the quiet after it
    // lasts a multiple of that, and at least as long as it always did
    let quiet = (start.elapsed() * 8).max(Duration::from_secs(2));
    // Reading opens the file, which the watcher sees as well, so a watcher
    // that took the opening for a change would read the file over and over.
    // FSEvents on Darwin may still report the write made just before the
    // watch began, which reads the file once more, and no more.
    let again = iter::from_fn(|| configs.recv_timeout(quiet).ok())
        .take(2)
        .count();
    assert!(again <= 1, "the watcher kept reading the file unasked");
    Ok(())
}

#[cfg(unix)]
#[test]
fn changes_by_the_real_path_of_a_linked_directory_touch_the_file() -> io::Result<()> {
    use std::os::unix::fs::symlink;

    use notify::{Event, EventKind, event::CreateKind};

    use super::{names, touches};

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

    use super::touches;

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
fn a_save_comes_back_formatted() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BOOTH)?;
    let configs = watched(file.clone(), Errors::Log(Box::new(io::sink())));
    until(&configs, from_file("booth"));
    fs::write(&file, "keymap=\"vi\"\n")?;
    // Reading that brings the keys of the save formats the file first
    until(&configs, from_file("vi"));
    assert_eq!(fs::read_to_string(&file)?, "keymap = \"vi\"\n");
    Ok(())
}

#[test]
fn keys_follow_the_file_while_standard_error_takes_nothing() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "colour = 1\n")?;
    let configs = watched(file.clone(), Errors::Log(Box::new(Paused)));
    // Problems of the first reading leave the thread that writes them
    // waiting for good
    until(&configs, |config| !config.problems.is_empty());
    fs::write(&file, BOOTH)?;
    until(&configs, from_file("booth"));
    Ok(())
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

#[cfg(unix)]
#[test]
fn keys_follow_the_target_of_a_linked_file() -> io::Result<()> {
    use std::os::unix::fs::symlink;

    let home = TempDir::new()?;
    let dotfiles = home.path().join("dotfiles");
    let directory = home.path().join("config").join("cinq");
    fs::create_dir_all(&dotfiles)?;
    fs::create_dir_all(&directory)?;
    let target = dotfiles.join("config.toml");
    fs::write(&target, "keymap = \"vi\"\n")?;
    let file = directory.join("config.toml");
    symlink(&target, &file)?;
    let configs = watched(file, Errors::Log(Box::new(io::sink())));
    until(&configs, from_file("vi"));
    // Edit that reaches neither the link nor its directory
    fs::write(&target, BOOTH)?;
    until(&configs, from_file("booth"));
    Ok(())
}
