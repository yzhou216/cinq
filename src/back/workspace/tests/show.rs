// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod restoring;

use super::*;
use std::path::{Path, PathBuf};

/// Returns a show in `/show` of a storm, an audio cue at -4 dB, and a fade
/// cue that fades it out
fn storm() -> Workspace {
    workspace(vec![
        Cue::new(CueId(1), "1", Kind::Audio, "Storm")
            .file("storm.ogg")
            .level(-4.0)
            .build(),
        Cue::new(CueId(2), "2", Kind::Fade, "Storm out")
            .target(CueId(1))
            .build(),
    ])
    .directory("/show")
}

fn read_list(cues: &str) -> Result<Workspace, String> {
    Workspace::from_show(&format!("[[list]]\nname = \"Main\"\n{cues}"), "/show")
}

#[test]
fn show_file_holds_the_settings_that_each_kind_of_cue_uses() {
    assert_eq!(
        shown(&storm()),
        r#"[[list]]
name = "Main"

[[list.cue]]
id = 1
number = "1"
kind = "audio"
name = "Storm"
file = "storm.ogg"
level = -4.0

[[list.cue]]
id = 2
number = "2"
kind = "fade"
name = "Storm out"
target = 1
duration = 5.0
level = -60.0
stop_target = true
"#
    );
}

#[test]
fn settings_that_a_file_leaves_out_take_the_defaults_of_their_kind() {
    let read = read_list("[[list.cue]]\nid = 7\nkind = \"fade\"\n").expect("the show reads");
    let fade = read.cue(CueId(7)).expect("the fade is there");
    assert_eq!(fade.duration.value(), 5.0);
    assert_eq!(fade.level, SILENCE);
    assert!(fade.stop_target);
    assert_eq!(fade.pre_wait.text(), "");
}

#[test]
fn saving_leaves_out_a_file_and_a_target_that_the_kind_does_not_use() {
    let read = read_list(
        "[[list.cue]]\nid = 1\nkind = \"memo\"\nfile = \"storm.ogg\"\ntarget = 2\n\n\
         [[list.cue]]\nid = 2\nkind = \"audio\"\nfile = \"storm.ogg\"\ntarget = 1\n\n\
         [[list.cue]]\nid = 3\nkind = \"picture\"\nfile = \"slide.png\"\n",
    )
    .expect("the show reads");
    let saved = shown(&read);
    assert_eq!(saved.matches("storm.ogg").count(), 1, "{saved}");
    assert!(saved.contains("slide.png"), "{saved}");
    assert!(!saved.contains("\ntarget = "), "{saved}");
}

#[test]
fn show_file_whose_cues_share_an_identity_cannot_be_read() {
    let twice = "[[list.cue]]\nid = 1\nkind = \"memo\"\n".repeat(2);
    assert_eq!(
        read_list(&twice).err().as_deref(),
        Some("more than one cue has the id 1")
    );
}

#[test]
fn relative_sound_files_go_from_wherever_the_file_is() {
    // Windows takes a drive for the root of an absolute path
    let root = Path::new(if cfg!(windows) { r"C:\" } else { "/" });
    let near = Path::new("sounds").join("near.ogg");
    let far = root.join("library").join("far.ogg");
    let workspace = workspace(vec![
        Cue::new(CueId(1), "1", Kind::Audio, "Near")
            .file(near.to_string_lossy())
            .build(),
        Cue::new(CueId(2), "2", Kind::Audio, "Far")
            .file(far.to_string_lossy())
            .build(),
    ])
    .directory(root.join("show"));
    let names = |show: &str, file: PathBuf| {
        let file = toml::Value::from(file.to_string_lossy().as_ref());
        show.contains(&format!("file = {file}"))
    };
    let elsewhere = workspace.show(Some(&root.join("elsewhere")));
    // Relative names join their parts with a slash on every platform
    assert!(
        names(&elsewhere, "../show/sounds/near.ogg".into()),
        "{elsewhere}"
    );
    assert!(names(&elsewhere, far), "{elsewhere}");
    let nowhere = workspace.show(None);
    assert!(names(&nowhere, root.join("show").join(near)), "{nowhere}");
}
