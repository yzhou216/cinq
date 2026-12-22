// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use std::path::Path;

#[test]
fn restoring_kept_lists_is_one_change_that_undo_takes_back() {
    let saved = storm();
    let kept = vec![
        CueList::new("Main", vec![audio(1), audio(9)]),
        CueList::new("Preshow", Vec::new()),
    ];
    let restored = saved
        .clone()
        .apply(Command::Restore(kept, Vec::new(), Vec::new()));
    assert_eq!(restored.lists().len(), 2);
    assert_eq!(restored.next_cue_id(), Some(CueId(10)));
    let undone = restored.apply(Command::Undo);
    assert_eq!(shown(&undone), shown(&saved));
    let redone = undone.apply(Command::Redo);
    assert_eq!(redone.lists().len(), 2);
}

#[test]
fn show_mode_keeps_the_lists_from_being_restored() {
    let locked = storm()
        .apply(Command::ShowMode(true))
        .apply(Command::Restore(Vec::new(), Vec::new(), Vec::new()));
    assert_eq!(ids(&locked), [1, 2]);
}

#[test]
fn show_always_holds_a_list() {
    assert_eq!(Workspace::default().lists().len(), 1);
    assert_eq!(Workspace::new(Vec::new()).lists().len(), 1);
    let emptied = storm().apply(Command::Restore(Vec::new(), Vec::new(), Vec::new()));
    assert_eq!(emptied.lists().len(), 1);
    let read = Workspace::from_show("", "/show").expect("a file without lists reads");
    assert_eq!(read.lists().len(), 1);
    assert!(read.lists()[0].cues.is_empty());
}

#[test]
fn show_file_with_a_level_that_no_cue_could_be_given_cannot_be_read() {
    let cue = |level: &str| format!("[[list.cue]]\nid = 1\nkind = \"audio\"\nlevel = {level}\n");
    let beyond = |level: &str| {
        format!(
            "the cue with the id 1 has the level {level} dB, which is not between -60 and 12 dB"
        )
    };
    assert_eq!(read_list(&cue("60.0")).err(), Some(beyond("60")));
    assert_eq!(read_list(&cue("nan")).err(), Some(beyond("NaN")));
    assert!(read_list(&cue("-6.0")).is_ok());
}

#[test]
fn show_whose_identities_have_run_out_adds_no_cue() {
    let full =
        read_list("[[list.cue]]\nid = 4294967295\nkind = \"memo\"\n").expect("the show reads");
    assert_eq!(full.next_cue_id(), None);
    let added = full.apply(add(0, Kind::Memo, Place::End));
    assert_eq!(ids(&added), [u32::MAX]);
}

#[test]
fn examples_of_the_manual_page_open_as_shows() {
    let page = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/man/cinq-show.5.scd"));
    let examples: Vec<&str> = page.split("```").skip(1).step_by(2).collect();
    assert_eq!(examples.len(), 9);
    examples.into_iter().for_each(|example| {
        let read = Workspace::from_show(example, "/show");
        assert!(read.is_ok(), "{example}: {:?}", read.err());
    });
}

#[test]
fn show_file_leaves_out_a_loop_that_a_cue_does_not_set() {
    let text = shown(&workspace(vec![looped(audio(1))]));
    assert!(text.contains("loop = true\n"), "{text}");
    assert!(!text.contains("loop_"), "{text}");
}

#[test]
fn show_file_leaves_out_a_loop_for_a_kind_that_plays_no_file() {
    let read = read_list(
        "[[list.cue]]\nid = 1\nkind = \"memo\"\nloop_start = 2.0\nloop_end = 6.0\n\n\
         [[list.cue]]\nid = 2\nkind = \"picture\"\nfile = \"slide.png\"\nloop_start = 2.0\n\n\
         [[list.cue]]\nid = 3\nkind = \"devamp\"\ntarget = 4\nloop_end = 6.0\n\n\
         [[list.cue]]\nid = 4\nkind = \"audio\"\nfile = \"sound.ogg\"\nloop_start = 2.0\n",
    )
    .expect("the show reads");
    let text = shown(&read);
    assert_eq!(text.matches("loop_").count(), 1, "{text}");
    assert!(text.contains("loop_start = 2.0\n"), "{text}");
}

#[test]
fn draft_holds_the_show_as_it_was_when_taken_and_writes_the_same_text() {
    let before = storm();
    let draft = before.draft();
    let after = before.clone().apply(rename(1, "Thunder"));
    let directory = Some(Path::new("/elsewhere"));
    assert_eq!(draft.show(directory), before.show(directory));
    assert_eq!(draft.show(None), before.show(None));
    assert_ne!(draft.show(directory), after.show(directory));
    assert_eq!(after.draft().show(directory), after.show(directory));
}
