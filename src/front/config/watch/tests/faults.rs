// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs,
    io::{self, Write},
    sync::{Arc, Mutex},
};

use tempfile::TempDir;

use super::{BOOTH, defaults, from_file, until, watched};
use crate::{
    front::config::{Config, Source, watch::Errors},
    waiting,
};

/// Text with a setting that no setting is named after
const BROKEN: &str = "colour = 1\n";

fn broken(config: &Config) -> bool {
    !config.problems.is_empty()
}

fn restored(config: &Config) -> bool {
    from_file("booth")(config) && config.problems.is_empty()
}

fn listing(what: &'static str) -> impl Fn(&Config) -> bool {
    move |config| config.warnings().any(|warning| warning.contains(what))
}

/// Log that keeps what the watcher writes, so that a test can read it
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Kept {
    fn text(&self) -> String {
        let bytes = self.0.lock().expect("the bytes can be locked").clone();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("the bytes can be locked")
            .extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Standard error that is gone, as when its terminal has closed
struct Gone;

impl Write for Gone {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn problems_reach_the_log_and_the_sidebar_and_clear_with_the_next_save() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BOOTH)?;
    let log = Kept::default();
    let configs = watched(file.clone(), Errors::Log(Box::new(log.clone())));
    until(&configs, from_file("booth"));
    fs::write(&file, BROKEN)?;
    until(&configs, listing("colour"));
    waiting::until("the problem in the log", || {
        log.text().contains("colour").then_some(())
    });
    fs::write(&file, BOOTH)?;
    until(&configs, restored);
    Ok(())
}

#[test]
fn problems_clear_when_the_file_goes_and_come_back_with_it() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BROKEN)?;
    let configs = watched(file.clone(), Errors::Log(Box::new(io::sink())));
    until(&configs, broken);
    fs::remove_file(&file)?;
    until(&configs, |config| {
        defaults(config) && config.problems.is_empty()
    });
    fs::write(&file, BROKEN)?;
    until(&configs, broken);
    Ok(())
}

#[test]
fn a_file_that_becomes_a_directory_cannot_be_read_until_the_file_returns() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BOOTH)?;
    let configs = watched(file.clone(), Errors::Log(Box::new(io::sink())));
    until(&configs, from_file("booth"));
    fs::remove_file(&file)?;
    fs::create_dir(&file)?;
    until(&configs, |config| {
        matches!(config.source, Source::File(_)) && listing("cannot be read")(config)
    });
    fs::remove_dir(&file)?;
    fs::write(&file, BOOTH)?;
    until(&configs, restored);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_tells_so_until_it_can() -> io::Result<()> {
    use std::{
        fs::{OpenOptions, Permissions},
        os::unix::fs::{OpenOptionsExt, PermissionsExt},
    };

    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BOOTH)?;
    let configs = watched(file.clone(), Errors::Log(Box::new(io::sink())));
    until(&configs, from_file("booth"));
    // Saved by renaming, which an editor does and the watcher always sees
    let draft = home.path().join("config.toml.draft");
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o000)
        .open(&draft)?
        .write_all(BOOTH.as_bytes())?;
    fs::rename(&draft, &file)?;
    // The owner of a file reads it anyway when it is the superuser
    if fs::read(&file).is_ok() {
        return Ok(());
    }
    until(&configs, listing("cannot be read"));
    fs::set_permissions(&file, Permissions::from_mode(0o644))?;
    let again = home.path().join("config.toml.again");
    fs::write(&again, BOOTH)?;
    fs::rename(&again, &file)?;
    until(&configs, restored);
    Ok(())
}

// Darwin's FSEvents did not tell of the directory coming back in the build
// sandbox of CI, which is not yet understood, so this runs elsewhere
#[cfg(not(target_os = "macos"))]
#[test]
fn keys_follow_a_directory_that_goes_and_comes_back_with_the_file() -> io::Result<()> {
    let home = TempDir::new()?;
    let directory = home.path().join("config").join("cinq");
    fs::create_dir_all(&directory)?;
    let file = directory.join("config.toml");
    fs::write(&file, BOOTH)?;
    let configs = watched(file.clone(), Errors::Log(Box::new(io::sink())));
    until(&configs, from_file("booth"));
    fs::remove_dir_all(home.path().join("config"))?;
    until(&configs, defaults);
    fs::create_dir_all(&directory)?;
    fs::write(&file, "keymap = \"vi\"\n")?;
    until(&configs, from_file("vi"));
    Ok(())
}

#[test]
fn problems_still_reach_the_sidebar_while_standard_error_is_gone() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, BROKEN)?;
    let configs = watched(file.clone(), Errors::Log(Box::new(Gone)));
    until(&configs, listing("colour"));
    fs::write(&file, BOOTH)?;
    until(&configs, restored);
    Ok(())
}
