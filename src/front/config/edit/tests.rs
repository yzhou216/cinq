// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod layouts;

use std::{fs, io};

use tempfile::TempDir;

use super::{super::Rewriter, keep_audio_device, with_audio_device};
use crate::back::Device;

const MADE: &str = "# Settings of cinq\n";

#[test]
fn new_setting_goes_after_the_comments_and_before_the_tables() {
    let device = &Device::by_id("alsa:plughw:CARD=1,DEV=0");
    let cases = [
        ("", "audio_device = \"alsa:plughw:CARD=1,DEV=0\"\n"),
        (
            MADE,
            "# Settings of cinq\naudio_device = \"alsa:plughw:CARD=1,DEV=0\"\n",
        ),
        (
            "# Settings of cinq\n\nkeymap = \"vi\" # Booth keys\n[keys]\ngo = \"F5\"\n",
            "# Settings of cinq\n\naudio_device = \"alsa:plughw:CARD=1,DEV=0\"\nkeymap = \"vi\" # Booth keys\n[keys]\ngo = \"F5\"\n",
        ),
        (
            "# No line break at the end",
            "# No line break at the end\naudio_device = \"alsa:plughw:CARD=1,DEV=0\"\n",
        ),
    ];
    cases.into_iter().for_each(|(text, expected)| {
        assert_eq!(
            with_audio_device(text, device).as_deref(),
            Ok(expected),
            "{text:?}"
        );
    });
}

#[test]
fn setting_there_changes_in_place_or_goes_for_the_default_device() {
    let text = "keymap = \"vi\"\naudio_device = \"alsa:default\" # House\nready_ahead = 5\n";
    assert_eq!(
        with_audio_device(text, &Device::by_id("alsa:pipewire")).as_deref(),
        Ok("keymap = \"vi\"\naudio_device = \"alsa:pipewire\" # House\nready_ahead = 5\n")
    );
    assert_eq!(
        with_audio_device(text, &Device::Default).as_deref(),
        Ok("keymap = \"vi\"\nready_ahead = 5\n")
    );
    assert_eq!(
        with_audio_device(MADE, &Device::Default).as_deref(),
        Ok(MADE)
    );
}

#[test]
fn id_with_quotes_stays_one_string() {
    let id = "coreaudio:Studio \"A\" \\ B";
    let text = with_audio_device("", &Device::by_id(id)).expect("empty text is TOML");
    let read: toml::Table = toml::from_str(&text).expect("the setting is TOML");
    assert_eq!(read["audio_device"].as_str(), Some(id));
}

#[test]
fn file_that_is_not_toml_keeps_no_device() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "[keys\n")?;
    let kept = keep_audio_device(&file, &Device::by_id("alsa:default"));
    assert_eq!(
        kept,
        Err("config.toml cannot keep the audio device: it is not TOML".to_owned())
    );
    assert_eq!(fs::read_to_string(&file)?, "[keys\n");
    Ok(())
}

#[test]
fn missing_file_is_made_to_keep_the_device() -> io::Result<()> {
    let home = TempDir::new()?;
    let file = home.path().join("cinq").join("config.toml");
    assert_eq!(
        keep_audio_device(&file, &Device::by_id("alsa:default")),
        Ok(())
    );
    assert!(fs::read_to_string(&file)?.ends_with("\naudio_device = \"alsa:default\"\n"));
    Ok(())
}

#[test]
fn new_setting_goes_after_the_byte_order_mark_that_an_editor_wrote() {
    let device = &Device::by_id("alsa:default");
    let cases = [
        ("\u{feff}", "\u{feff}\naudio_device = \"alsa:default\"\n"),
        (
            "\u{feff}# Booth\n",
            "\u{feff}# Booth\naudio_device = \"alsa:default\"\n",
        ),
        (
            "\u{feff}keymap = \"vi\"\n",
            "\u{feff}audio_device = \"alsa:default\"\nkeymap = \"vi\"\n",
        ),
    ];
    cases.into_iter().for_each(|(text, expected)| {
        let kept = with_audio_device(text, device).expect("the text is TOML");
        assert_eq!(kept, expected, "{text:?}");
        assert!(toml::from_str::<toml::Table>(&kept).is_ok(), "{kept:?}");
    });
}

#[test]
fn table_named_audio_device_stays_since_it_has_no_line_to_replace() {
    let cases = [
        "[audio_device]\ngo = 1\n",
        "keymap = \"vi\"\n[[audio_device]]\na = 1\n",
        "audio_device.a = 1\nkeymap = \"vi\"\n",
    ];
    cases.into_iter().for_each(|text| {
        [Device::by_id("alsa:default"), Device::Default]
            .iter()
            .for_each(|device| {
                assert_eq!(
                    with_audio_device(text, device),
                    Err("audio_device is a table, not an ID".to_owned()),
                    "{text:?}"
                );
            });
    });
    let inline = "audio_device = { a = 1 }\n";
    assert_eq!(
        with_audio_device(inline, &Device::by_id("alsa:default")).as_deref(),
        Ok("audio_device = \"alsa:default\"\n")
    );
}

#[cfg(unix)]
#[test]
fn file_stays_when_its_directory_cannot_take_the_new_one() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "keymap = \"vi\"\n")?;
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o500))?;
    let kept = keep_audio_device(&file, &Device::by_id("alsa:default"));
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o700))?;
    // Root writes anywhere, so that nothing is refused
    if kept.is_err() {
        assert_eq!(fs::read_to_string(&file)?, "keymap = \"vi\"\n");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn read_only_file_stays_in_a_directory_that_takes_the_new_one() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    fs::write(&file, "keymap = \"vi\"\n")?;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444))?;
    let kept = keep_audio_device(&file, &Device::by_id("alsa:default"));
    // Root writes anywhere, so that nothing is refused
    if kept.is_err() {
        assert_eq!(fs::read_to_string(&file)?, "keymap = \"vi\"\n");
    }
    Ok(())
}

#[test]
fn the_latest_choice_of_a_device_wins_whichever_write_comes_last() -> io::Result<()> {
    let rewriter = Rewriter::default();
    let home = TempDir::new()?;
    let file = home.path().join("config.toml");
    // The thread of the second choice reaches the file before the first's
    assert_eq!(
        rewriter.keep_latest_audio_device(&file, &Device::by_id("alsa:b"), 2),
        Ok(())
    );
    assert_eq!(
        rewriter.keep_latest_audio_device(&file, &Device::by_id("alsa:a"), 1),
        Ok(())
    );
    assert!(fs::read_to_string(&file)?.ends_with("audio_device = \"alsa:b\"\n"));
    // The default device is a choice as well, and a later one still applies
    assert_eq!(
        rewriter.keep_latest_audio_device(&file, &Device::Default, 3),
        Ok(())
    );
    assert!(!fs::read_to_string(&file)?.contains("audio_device"));
    assert_eq!(
        rewriter.keep_latest_audio_device(&file, &Device::by_id("alsa:c"), 4),
        Ok(())
    );
    assert!(fs::read_to_string(&file)?.ends_with("audio_device = \"alsa:c\"\n"));
    Ok(())
}
