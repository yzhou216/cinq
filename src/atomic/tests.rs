// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs, io,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

use tempfile::TempDir;

use super::{Durability::Cached, next_serial, renamed_in_order, staged, write, write_ordered};

#[cfg(unix)]
#[test]
fn reader_sees_the_old_text_or_the_new_never_a_part() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    let old = "a".repeat(1 << 20);
    let new = "b".repeat(1 << 20);
    fs::write(&file, &old)?;
    let done = AtomicBool::new(false);
    thread::scope(|scope| {
        let reader = scope.spawn(|| {
            let mut seen = 0;
            while !done.load(Ordering::Relaxed) {
                let text = fs::read_to_string(&file).expect("the file is always there");
                assert!(
                    text == old || text == new,
                    "half-written file of {}",
                    text.len()
                );
                seen += 1;
            }
            seen
        });
        (0..50).for_each(|round| {
            let text = if round % 2 == 0 { &new } else { &old };
            write(&file, text, Cached).expect("the file can be written");
        });
        done.store(true, Ordering::Relaxed);
        assert!(reader.join().expect("the reader ends") > 0);
    });
    Ok(())
}

#[cfg(unix)]
#[test]
fn concurrent_writes_end_with_one_whole_file() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    let texts: Vec<String> = (b'a'..=b'h')
        .map(|letter| char::from(letter).to_string().repeat(100_000))
        .collect();
    thread::scope(|scope| {
        texts.iter().for_each(|text| {
            scope.spawn(|| {
                (0..20).for_each(|_| write(&file, text, Cached).expect("the file can be written"));
            });
        });
    });
    let last = fs::read_to_string(&file)?;
    assert!(texts.contains(&last), "the file mixes writes");
    assert_eq!(
        fs::read_dir(home.path())?.count(),
        1,
        "no temporary file stays"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn failed_write_leaves_the_old_file() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "old")?;
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o500))?;
    let refused = write(&file, "new", Cached);
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o700))?;
    // Root writes anywhere, so that nothing is refused
    if refused.is_err() {
        assert_eq!(fs::read_to_string(&file)?, "old");
    }
    Ok(())
}

#[test]
fn older_write_that_finishes_last_leaves_the_newer_text() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("show.cinq");
    let (held, release) = mpsc::channel();
    let (reached, reach) = mpsc::channel();
    thread::scope(|scope| {
        let file_ref = &file;
        // Held after the text is ready, where a slow disk would hold it
        let older = scope.spawn(move || {
            let (temporary, named) = staged(file_ref, "one", Cached)?;
            reached.send(()).expect("the test waits");
            release.recv().expect("the test releases");
            renamed_in_order(temporary, &named, 1)
        });
        reach.recv().expect("the older write is ready");
        write_ordered(&file, "two", Cached, 2).expect("the newer write succeeds");
        held.send(()).expect("the older write waits");
        older
            .join()
            .expect("the older write ends")
            .expect("the older write is not an error");
    });
    assert_eq!(fs::read_to_string(&file)?, "two");
    assert_eq!(
        fs::read_dir(home.path())?.count(),
        1,
        "no temporary file stays"
    );
    Ok(())
}

#[test]
fn ordered_write_into_a_directory_that_is_gone_fails_and_creates_nothing() -> io::Result<()> {
    let home = TempDir::new()?;
    // As a show on a drive that was taken out
    let gone = home.path().join("drive");
    let refused = write_ordered(&gone.join("show.cinq.toml"), "text", Cached, 1);
    assert_eq!(
        refused.map_err(|error| error.kind()),
        Err(io::ErrorKind::NotFound)
    );
    assert!(!gone.exists());
    Ok(())
}

#[test]
fn write_to_a_bare_relative_name_lands_in_the_current_directory() -> io::Result<()> {
    let name = format!("r28-probe-{}.cinq.toml", std::process::id());
    let file = Path::new(&name);
    write(file, "text", Cached)?;
    let text = fs::read_to_string(file);
    fs::remove_file(file)?;
    assert_eq!(text?, "text");
    Ok(())
}

#[test]
fn write_creates_the_directory_that_is_not_there() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("a").join("b").join("config.toml");
    write(&file, "text", Cached)?;
    assert_eq!(fs::read_to_string(&file)?, "text");
    Ok(())
}

#[test]
fn each_save_that_begins_gets_a_larger_serial() {
    let serials: Vec<u64> = (0..3).map(|_| next_serial()).collect();
    assert!(serials.windows(2).all(|pair| pair[0] < pair[1]));
}
