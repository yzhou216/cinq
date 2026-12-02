// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const MAIN: &str = "[[list]]\nname = \"Main\"\n";

#[test]
fn show_file_with_a_byte_order_mark_opens() {
    // Notepad of Windows writes one at the start of a text file
    let read = Workspace::from_show(&format!("\u{feff}{MAIN}"), "/show");
    assert!(read.is_ok(), "{:?}", read.err());
}

#[test]
fn show_file_with_dos_line_endings_opens_and_names_the_line_of_a_mistake() {
    let text = format!("{MAIN}[[list.cue]]\nid = 1\nkind = \"memo\"\nnotes = \"a\\nb\"\n");
    let dos = text.replace('\n', "\r\n");
    let read = Workspace::from_show(&dos, "/show").expect("the show opens");
    assert_eq!(
        read.cue(CueId(1)).map(|cue| cue.notes.as_str()),
        Some("a\nb")
    );
    let typo = dos.replace("notes", "note");
    let problem = Workspace::from_show(&typo, "/show")
        .err()
        .unwrap_or_default();
    assert!(problem.starts_with("line 6, column "), "{problem}");
}

#[test]
fn relative_files_keep_their_place_when_the_show_goes_below_or_above() {
    let cue = |id: u32, file: &str| Cue::new(CueId(id), "", Kind::Audio, "").file(file).build();
    let workspace = workspace(vec![
        // Surrounding spaces do not count
        cue(1, " sounds/near.ogg\n"),
        cue(2, "../library/up.ogg"),
    ])
    .directory("/show");
    let text = |directory: &str| workspace.show(Some(Path::new(directory)));
    let file = |name: &str| format!("file = \"{name}\"\n");
    let same = text("/show");
    assert!(same.contains(&file("sounds/near.ogg")), "{same}");
    assert!(same.contains(&file("../library/up.ogg")), "{same}");
    let below = text("/show/sub");
    assert!(below.contains(&file("../sounds/near.ogg")), "{below}");
    assert!(below.contains(&file("../../library/up.ogg")), "{below}");
    let root = text("/");
    assert!(root.contains(&file("show/sounds/near.ogg")), "{root}");
}
