// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod edges;
mod numbers;
mod reports;

use std::path::PathBuf;

use miette::{GraphicalReportHandler, GraphicalTheme};

use crate::front::config::{Config, Source, parse};

fn read(text: &str) -> Config {
    let (keymap, sound, osc_listen, problems) = parse(text);
    Config {
        keymap,
        sound,
        osc_listen,
        source: Source::File(PathBuf::from("/home/operator/.config/cinq/config.toml")),
        text: Some(text.to_owned()),
        problems,
    }
}

fn lying(config: &Config) -> Vec<(&str, Option<&str>)> {
    let text = config.text.as_deref().unwrap_or_default();
    config
        .problems
        .iter()
        .map(|problem| {
            let span = problem.span.clone().map(|span| &text[span]);
            (problem.message.as_str(), span)
        })
        .collect()
}

/// Returns the problems as miette draws them in plain ASCII, so that they
/// do not depend on the terminal that runs the tests
fn draw(config: &Config) -> String {
    let handler = GraphicalReportHandler::new_themed(GraphicalTheme::none());
    config.reports().fold(String::new(), |mut drawn, report| {
        handler
            .render_report(&mut drawn, report.as_ref())
            .expect("a report draws into a string");
        drawn
    })
}

#[test]
fn problems_lie_in_the_part_of_the_file_they_are_about() {
    let config = read(concat!(
        "colour = 1\n",
        "keymap = \"booth\"\n",
        "[keymaps.booth]\n",
        "from = \"emacs\"\n",
        "fly = \"f\"\n",
        "[keymaps.vi]\n",
        "[keys]\n",
        "next = [\"Foo\", 2]\n",
    ));
    assert_eq!(
        lying(&config),
        [
            ("no setting is named `colour`", Some("colour")),
            ("no keymap is named `emacs`", Some("\"emacs\"")),
            ("keymaps.booth: no action is named `fly`", Some("fly")),
            (
                "keymaps.vi goes unused, since vi is a shipped keymap",
                Some("vi")
            ),
            ("next: `Foo` names no key", Some("\"Foo\"")),
            ("next should be keys or a list of keys", Some("2")),
        ]
    );
}

#[test]
fn settings_of_the_wrong_kind_lie_in_their_values() {
    let config = read("keymap = 1\nkeys = \"j\"\nkeymaps = { booth = 2, mine = { from = 3 } }\n");
    assert_eq!(
        lying(&config),
        [
            ("keymap should be the name of a keymap", Some("1")),
            ("keys should be a table", Some("\"j\"")),
            ("keymaps.booth should be a table", Some("2")),
            (
                "keymaps.mine.from should be the name of a keymap",
                Some("3")
            ),
        ]
    );
    let config = read("keymap = \"booth\"\nkeymaps = { booth = 2 }\n");
    assert_eq!(
        lying(&config),
        [("keymaps.booth should be a table", Some("2"))]
    );
    let config = read("keymap = \"mine\"\nkeymaps = { mine = { from = 3 } }\n");
    assert_eq!(
        lying(&config),
        [(
            "keymaps.mine.from should be the name of a keymap",
            Some("3")
        )]
    );
}

#[test]
fn keymap_that_starts_from_itself_lies_where_the_loop_closes() {
    let text = "keymap = \"a\"\n[keymaps.a]\nfrom = \"b\"\n[keymaps.b]\nfrom = \"a\"\n";
    let config = read(text);
    assert_eq!(
        lying(&config),
        [("keymap a starts from itself", Some("\"a\""))]
    );
    // Last `"a"`, which the keymap b starts from, rather than the first
    let closing = text.rfind("\"a\"").map(|start| start..start + 3);
    assert_eq!(config.problems[0].span, closing);
}

/// Text of `count` keymaps that start each from the next, each with a problem
fn chained(count: usize) -> String {
    let keymaps: String = (0..count)
        .map(|index| {
            let from = if index + 1 < count {
                format!("k{}", index + 1)
            } else {
                "vi".to_owned()
            };
            format!("[keymaps.k{index}]\nfrom = \"{from}\"\nnonesuch = [\"F5\"]\n")
        })
        .collect();
    format!("keymap = \"k0\"\n{keymaps}")
}

/// Returns the shortest of a few readings of `count` chained keymaps, which
/// a busy machine slows by a share that the shortest leaves out
fn reading(count: usize) -> std::time::Duration {
    let text = chained(count);
    (0..5)
        .map(|_| {
            let start = std::time::Instant::now();
            let config = read(&text);
            let taken = start.elapsed();
            assert_eq!(config.problems.len(), count);
            taken
        })
        .min()
        .unwrap_or_default()
}

#[test]
fn chained_keymaps_with_problems_read_in_time_that_grows_with_their_number() {
    let (few, many) = (500, 4_000);
    let (small, large) = (reading(few), reading(many));
    // Eight times the keymaps take about eight times as long, and sixty-four
    // times as long when each keymap copies the problems of those after it,
    // which leaves room for a busy machine between the two
    assert!(
        large < small * 24,
        "{many} keymaps took {large:?}, {few} took {small:?}"
    );
}
