// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use std::path::Path;

/// Returns the problem that `text` gives as a show, or fails the test where
/// it opens
fn refused(text: &str) -> String {
    Workspace::from_show(text, "/show")
        .err()
        .unwrap_or_else(|| panic!("the show opens: {text}"))
}

/// Asserts that `text` fails to open in one short line that names `line` and
/// `key` and none of the keys that are known
fn assert_names(text: &str, line: usize, key: &str) {
    let problem = refused(text);
    assert!(
        problem.starts_with(&format!("line {line}, column ")),
        "{problem}"
    );
    assert!(
        problem.ends_with(&format!("unknown field `{key}`")),
        "{problem}"
    );
    assert!(!problem.contains("expected"), "{problem}");
}

#[test]
fn cue_with_a_misspelled_level_fails_to_open() {
    assert_names(
        "[[list]]\nname = \"Main\"\n[[list.cue]]\nid = 1\nkind = \"audio\"\nlevl = -10.0\n",
        6,
        "levl",
    );
}

#[test]
fn wait_cue_with_a_misspelled_duration_fails_to_open() {
    assert_names(
        "[[list]]\nname = \"Main\"\n[[list.cue]]\nid = 1\nkind = \"wait\"\ndurration = 3.0\n",
        6,
        "durration",
    );
}

#[test]
fn table_that_is_not_known_fails_to_open() {
    assert_names("[[lists]]\nname = \"Main\"\n", 1, "lists");
    assert_names(
        "[[list]]\nname = \"Main\"\n\n[settings]\nx = 1\n",
        4,
        "settings",
    );
}

#[test]
fn output_and_instrument_with_a_key_that_is_not_known_fail_to_open() {
    let output = "[[output]]\nname = \"Main\"\nchannels = \"1\"\nvolume = 3\n";
    assert_names(output, 4, "volume");
    let instrument = "[[instrument]]\nid = 1\naddress = 1\ncolor = 3\n";
    assert_names(instrument, 4, "color");
}

#[test]
fn show_with_only_the_keys_that_are_known_opens() {
    let text = "[[output]]\nname = \"Main\"\nchannels = \"1\"\nnew_cues = -3.0\n\n\
                [[instrument]]\nid = 1\nname = \"Par\"\nuniverse = 2\naddress = 5\n\n\
                [[list]]\nname = \"Main\"\n\n\
                [[list.cue]]\nid = 1\nnumber = \"1\"\nkind = \"audio\"\nname = \"Rain\"\n\
                file = \"rain.ogg\"\nlevel = -10.0\nloop = true\nnotes = \"x\"\n";
    assert!(Workspace::from_show(text, "/show").is_ok());
}

#[test]
fn every_show_of_the_demo_opens() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("doc/demo");
    // The package leaves the directory out
    let Ok(entries) = std::fs::read_dir(&demo) else {
        return;
    };
    let shows: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with(".cinq.toml"))
        .collect();
    assert!(!shows.is_empty(), "{demo:?} holds no show");
    shows.iter().for_each(|path| {
        let text = std::fs::read_to_string(path).expect("the show can be read");
        let read = Workspace::from_show(&text, &demo);
        assert!(read.is_ok(), "{path:?}: {:?}", read.err());
    });
}
