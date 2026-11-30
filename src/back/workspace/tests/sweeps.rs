// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn sample() -> Workspace {
    workspace(vec![
        Cue::new(CueId(1), "1", Kind::Audio, "Storm")
            .file("storm.ogg")
            .level(-4.0)
            .build(),
        Cue::new(CueId(2), "2", Kind::Fade, "Storm out")
            .target(CueId(1))
            .build(),
    ])
}

/// Returns the examples of the manual page and the show of `sample`, as the
/// texts of valid show files
fn texts() -> Vec<String> {
    let page = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/man/cinq-show.5.scd"));
    page.split("```")
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .chain([shown(&sample())])
        .collect()
}

fn read(bytes: &[u8]) {
    let _ = Workspace::from_show(&String::from_utf8_lossy(bytes), "/show");
}

#[test]
fn every_truncation_of_a_show_reads_or_is_refused() {
    texts().iter().for_each(|text| {
        (0..=text.len()).for_each(|length| read(&text.as_bytes()[..length]));
    });
}

#[test]
fn every_single_byte_change_of_a_short_show_reads_or_is_refused() {
    texts()
        .iter()
        .filter(|text| text.len() <= 600)
        .for_each(|text| {
            let bytes = text.as_bytes();
            (0..bytes.len()).for_each(|offset| {
                [0x00, 0xFF, 0x2F, b'"'].into_iter().for_each(|byte| {
                    read(&[&bytes[..offset], &[byte], &bytes[offset + 1..]].concat());
                });
            });
        });
}
