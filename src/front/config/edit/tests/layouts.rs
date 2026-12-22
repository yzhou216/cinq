// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use toml::Table;

use super::super::with_audio_device;
use crate::back::Device;

/// Returns the table of `text`, without `audio_device`
fn others(text: &str) -> Table {
    let mut table = toml::from_str::<Table>(text).expect("the text is TOML");
    table.remove("audio_device");
    table
}

fn device_of(text: &str) -> Option<String> {
    let table = toml::from_str::<Table>(text).ok()?;
    table.get("audio_device")?.as_str().map(str::to_owned)
}

#[test]
fn ids_of_any_characters_come_back_as_they_went_in() {
    let ids = [
        "line\nbreak",
        "tab\there",
        "bell\u{7}",
        "del\u{7f}",
        "it's",
        "\"\"\"",
        "'''",
        "back\\slash",
        "caf\u{e9} \u{1f3a7}",
        " ",
        "a\r\nb",
    ];
    let faults: Vec<_> = ids
        .into_iter()
        .filter(|id| {
            ["", "keymap = \"vi\"\n", "audio_device = \"old\"\n"]
                .into_iter()
                .any(|text| {
                    let kept =
                        with_audio_device(text, &Device::by_id(id)).expect("the text is TOML");
                    device_of(&kept).as_deref() != Some(*id)
                })
        })
        .collect();
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn choosing_a_device_touches_nothing_else_in_any_layout() {
    let layouts = [
        "\"audio_device\" = \"old\"\nkeymap = \"vi\"\n",
        "audio_device = \"\"\"\nold\n\"\"\"\nkeymap = \"vi\"\n",
        "keymap = \"vi\"\r\naudio_device = \"old\" # house\r\nready_ahead = 3\r\n",
        "keymap = \"vi\"\naudio_device = \"old\"",
        "  audio_device = \"old\"\n  keymap = \"vi\"\n",
        "keys.go = \"F5\"\naudio_device = \"old\"\n",
        "keys = { go = \"F5\" }\n[other]\na = 1\n",
        "[[cues]]\na = 1\n",
        "# one\n\n# two\n\n  \nosc_listen = \"127.0.0.1:53000\"\n",
        "audio_device = [\n  \"old\",\n] # list\nkeymap = \"vi\"\n",
    ];
    let faults: Vec<_> = layouts
        .into_iter()
        .filter_map(|text| {
            let with = with_audio_device(text, &Device::by_id("new")).ok()?;
            let without = with_audio_device(&with, &Device::Default).ok()?;
            let said = if device_of(&with).as_deref() != Some("new") {
                "does not keep the device"
            } else if toml::from_str::<Table>(&without).ok() != Some(others(text)) {
                "loses or changes another setting once the device goes"
            } else if others(&with) != others(text) {
                "loses or changes another setting"
            } else {
                return None;
            };
            Some(format!("{text:?} -> {with:?} -> {without:?} {said}"))
        })
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn line_added_to_a_file_with_crlf_ends_like_the_rest() {
    let kept =
        with_audio_device("keymap = \"vi\"\r\n", &Device::by_id("new")).expect("the text is TOML");
    assert!(!kept.replace("\r\n", "").contains('\n'), "{kept:?}");
}

#[cfg(unix)]
#[test]
fn device_is_kept_through_a_link_to_a_file_not_there_yet() -> std::io::Result<()> {
    use std::{fs, os::unix::fs::symlink};

    let home = tempfile::TempDir::new()?;
    let dotfiles = home.path().join("dotfiles");
    fs::create_dir(&dotfiles)?;
    let target = dotfiles.join("config.toml");
    let file = home.path().join("config.toml");
    symlink(&target, &file)?;
    super::super::keep_audio_device(&file, &Device::by_id("alsa:default"))
        .expect("the device is kept through the link");
    assert!(file.symlink_metadata()?.is_symlink());
    assert!(fs::read_to_string(&target)?.contains("audio_device = \"alsa:default\""));
    Ok(())
}

#[test]
fn line_added_after_comments_without_a_final_break_ends_like_the_rest() {
    let kept = with_audio_device("# a\r\n# b", &Device::by_id("new")).expect("the text is TOML");
    assert_eq!(kept, "# a\r\n# b\r\naudio_device = \"new\"\r\n");
}
