// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{draw, lying, read};
use crate::front::config::{Config, Problem};

#[test]
fn sidebar_lists_each_problem_after_the_line_it_lies_on() {
    let warnings = |text: &str| read(text).warnings().collect::<Vec<_>>();
    assert_eq!(
        warnings("[keys]\nfly = \"f\"\nhelp = \"g\"\n"),
        [
            "config.toml:2: no action is named `fly`",
            // Binding that hides another lies in no one place
            "config.toml: `g` comes first, so `g j` can never be typed",
            "config.toml: `g` comes first, so `g k` can never be typed",
            "config.toml: `g` comes first, so `g g` can never be typed",
            "config.toml: `g` comes first, so `g t` can never be typed",
            "config.toml: `g` comes first, so `g T` can never be typed",
        ]
    );
    assert_eq!(
        warnings("keymap = \"vi\"\n[keys\n"),
        ["config.toml:2: is not TOML: unclosed table, expected `]`"]
    );
    assert_eq!(
        warnings("# Keys\nkeymap = \"cua\"\n"),
        ["config.toml:2: cinq no longer ships the cua keymap, so vi stands in for it"]
    );
}

#[test]
fn standard_error_shows_each_problem_in_the_lines_around_it() {
    let drawn = draw(&read(
        "keymap = \"vi\"\n[keys]\nfly = \"f\"\nhelp = \"g\"\n",
    ));
    let parts = [
        "  ! config.toml: no action is named `fly`\n",
        "[/home/operator/.config/cinq/config.toml:3:1]",
        " 3 | fly = \"f\"\n   : ^^^\n",
        // Problem that lies in no one place shows no lines of the file
        "can never be typed\n  ! config.toml: `g` comes first, so `g t`",
    ];
    assert!(parts.iter().all(|part| drawn.contains(part)), "{drawn}");
    // Mark past the last character of a file without a final line break
    let drawn = draw(&read("[keys"));
    assert!(drawn.contains(" 1 | [keys\n   :      ^\n"), "{drawn}");
}

#[test]
fn a_key_bound_twice_lies_in_the_entry_that_cannot_be_reached() {
    let config = read("keymap = \"vi\"\n[keys]\ngo = [\"F9\"]\nnext = [\"F9\"]\n");
    assert_eq!(
        lying(&config),
        [(
            "`F9` is bound to both go and next, so go keeps it and next loses it",
            Some("next")
        )]
    );
    assert_eq!(
        config.warnings().collect::<Vec<_>>(),
        ["config.toml:4: `F9` is bound to both go and next, so go keeps it and next loses it"]
    );
}

#[test]
fn problems_come_in_the_order_of_the_file() {
    let config = read("keymap = \"vi\"\n[keys]\nfly = \"f\"\ngo = [\"F9\"]\nnext = [\"F9\"]\n");
    let lines = config
        .warnings()
        .map(|warning| warning.split(':').nth(1).unwrap_or_default().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(lines, ["3", "5"]);
}

#[test]
fn a_key_that_cuts_two_default_sequences_short_tells_it_once() {
    // Control+y scrolls the cue list up and picks in a menu
    let config = read("keymap = \"vi\"\n[keys]\ngo = [\"y\"]\n");
    let said = config.warnings().filter(|said| said.contains("Control+y"));
    assert_eq!(
        said.collect::<Vec<_>>(),
        ["config.toml: `y` acts at once as go, so `Control+y` can never be typed"]
    );
}

#[test]
fn problem_far_along_a_line_draws_without_its_mark() {
    // Miette pads a line to the column of a mark with a width that Rust
    // refuses past 65535, which a file of 65536 invalid bytes, read as
    // replacement characters, goes past
    let drawn = draw(&read(&"\u{fffd}".repeat(65_536)));
    assert!(drawn.contains("config.toml: is not TOML"), "{drawn}");
    let text = format!("{}\n", "x".repeat(70_000));
    let config = Config {
        problems: vec![Problem::at(69_990..69_995, "is far along")],
        text: Some(text),
        ..Config::default()
    };
    assert!(draw(&config).contains("config.toml: is far along"));
}
