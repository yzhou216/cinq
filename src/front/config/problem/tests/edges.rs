// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{draw, lying, read};

#[test]
fn problems_of_any_cut_of_a_file_with_wide_characters_list_and_draw() {
    let text = "# Zażółć 日本語\u{1f3a7}\nkeymap = \"vi\" # é\n[keys]\n\
                go = [\"Space\", \"F5é\", 3]\nnext = \"\u{feff}\u{1f3a7}\"\r\ncolour = \"日\"\n";
    let cuts = text.char_indices().map(|(at, _)| at).chain([text.len()]);
    cuts.for_each(|at| {
        let prefix = &text[..at];
        // A quote and a bracket at the cut break what follows in other ways
        [
            prefix.to_owned(),
            format!("{prefix}\""),
            format!("{prefix}["),
        ]
        .into_iter()
        .for_each(|cut| {
            let config = read(&cut);
            assert_eq!(config.warnings().count(), config.problems.len(), "{cut:?}");
            assert!(
                !draw(&config).is_empty() || config.problems.is_empty(),
                "{cut:?}"
            );
        });
    });
}

#[test]
fn problems_lie_in_the_text_after_a_byte_order_mark_and_in_files_with_crlf() {
    let marked = read("\u{feff}colour = 1\n");
    assert_eq!(
        lying(&marked),
        [("no setting is named `colour`", Some("colour"))]
    );
    let crlf = read("keymap = \"vi\"\r\n\r\ncolour = 1\r\n");
    assert_eq!(
        crlf.warnings().collect::<Vec<_>>(),
        ["config.toml:3: no setting is named `colour`"]
    );
}

#[test]
fn sidebar_lists_the_problems_of_an_array_by_the_line_each_starts_on() {
    let config = read("[keys]\ngo = [\n  \"Bogus\",\n]\ncolour = 1\n");
    let lines: Vec<usize> = config
        .warnings()
        .filter_map(|warning| {
            warning
                .strip_prefix("config.toml:")?
                .split(':')
                .next()?
                .parse()
                .ok()
        })
        .collect();
    assert!(lines.is_sorted(), "{lines:?}");
}
