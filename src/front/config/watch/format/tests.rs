// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod preserved;

use std::{fs, io};

use tempfile::TempDir;

use super::{formatted, reformat};
use crate::{back::Device, front::config::Rewriter};

#[test]
fn spaces_and_blank_lines_even_out_and_comments_line_up() {
    let sloppy = "# Keys\nkeymap=\"booth\"\n\n\n\n[keymaps.booth]\n  from  =  \"vi\"   # base\n\
                  go=[ \"Space\",\"F5\" ]\nfly = { action=\"go\" }";
    let tidy = "# Keys\nkeymap = \"booth\"\n\n\n[keymaps.booth]\nfrom = \"vi\"             # base\n\
                go = [\"Space\", \"F5\"]\nfly = { action = \"go\" }\n";
    assert_eq!(formatted(sloppy).as_deref(), Some(tidy));
    assert_eq!(formatted(tidy), None);
}

#[test]
fn keys_and_items_keep_their_order_while_arrays_fit_the_width() {
    assert_eq!(
        formatted("zeta = 1\nalpha = 2\nnext = [\"Z\", \"A\"]\n"),
        None
    );
    let several = "next = [\n  \"PageDown\",\n  \"ArrowDown\",\n]\n";
    assert_eq!(
        formatted(several).as_deref(),
        Some("next = [\"PageDown\", \"ArrowDown\"]\n")
    );
    let long = format!("next = [{}]\n", ["\"PageDown\""; 12].join(", "));
    let unfolded = format!("next = [\n{}]\n", "  \"PageDown\",\n".repeat(12));
    assert_eq!(formatted(&long), Some(unfolded));
}

#[test]
fn line_endings_stay_and_what_is_not_toml_stays() {
    assert_eq!(
        formatted("a=1\r\nb=2\r\n").as_deref(),
        Some("a = 1\r\nb = 2\r\n")
    );
    assert_eq!(formatted("next = [\"F5\"\n"), None);
}

#[test]
fn reformatting_writes_only_toml_that_formatting_changes() -> io::Result<()> {
    let rewriter = Rewriter::default();
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "keymap=\"vi\"\n")?;
    reformat(&rewriter, &file);
    assert_eq!(fs::read_to_string(&file)?, "keymap = \"vi\"\n");
    fs::write(&file, "keymap=\n")?;
    reformat(&rewriter, &file);
    assert_eq!(fs::read_to_string(&file)?, "keymap=\n");
    Ok(())
}

#[test]
fn file_nested_beyond_what_toml_reads_stays_since_taplo_would_overflow_its_stack() {
    let depth = 100_000;
    let arrays = format!("a={}{}\n", "[".repeat(depth), "]".repeat(depth));
    let tables = format!("a={}1{}\n", "{a=".repeat(depth), "}".repeat(depth));
    assert_eq!(formatted(&arrays), None);
    assert_eq!(formatted(&tables), None);
}

#[test]
fn keeping_the_device_while_reformatting_loses_neither() -> io::Result<()> {
    let rewriter = Rewriter::default();
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "keymap=\"vi\"\nosc_listen=\"127.0.0.1:53000\"\n")?;
    std::thread::scope(|scope| {
        scope.spawn(|| (0..30).for_each(|_| reformat(&rewriter, &file)));
        scope.spawn(|| {
            (1..=30).for_each(|choice| {
                rewriter
                    .keep_latest_audio_device(&file, &Device::by_id("alsa:default"), choice)
                    .expect("the device is kept");
            });
        });
    });
    let text = fs::read_to_string(&file)?;
    assert!(text.parse::<toml::Table>().is_ok(), "{text:?}");
    assert!(text.contains("audio_device = \"alsa:default\""), "{text:?}");
    assert!(text.contains("keymap = \"vi\""), "{text:?}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn read_only_file_stays_unformatted() -> io::Result<()> {
    let rewriter = Rewriter::default();
    use std::os::unix::fs::PermissionsExt;
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "keymap=\"vi\"\n")?;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444))?;
    reformat(&rewriter, &file);
    // Root writes anywhere, so that the text may change
    if fs::OpenOptions::new().write(true).open(&file).is_err() {
        assert_eq!(fs::read_to_string(&file)?, "keymap=\"vi\"\n");
    }
    Ok(())
}
