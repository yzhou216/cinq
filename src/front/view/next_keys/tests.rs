// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::keyboard::{Key, Modifiers};

use super::{listed, view};
use crate::{
    back::Command,
    front::{App, keymap::Press},
};

fn after(keys: &[&str]) -> App {
    App::default().typing_changed(|typing| {
        typing.with_keys(
            keys.iter()
                .filter_map(|key| {
                    Press::from_key(&Key::Character((*key).into()), Modifiers::empty())
                })
                .collect(),
        )
    })
}

#[test]
fn the_keys_of_one_action_share_a_line_after_an_operator() {
    let lines = listed(&after(&["d"]));
    let line = |description: &str| {
        lines
            .iter()
            .find(|(_, shown)| shown == description)
            .map(|(keys, _)| keys.as_str())
    };
    assert_eq!(
        line("Cut the selected cue and the next"),
        Some("j, gj, ArrowDown, Control+n, +")
    );
    assert_eq!(
        line("Cut the selected cue and the previous"),
        Some("k, gk, ArrowUp, Control+p, -")
    );
    assert_eq!(line("Cut the selected cue to the clipboard"), Some("d"));
}

#[test]
fn a_prefix_lists_each_key_that_completes_a_binding() {
    let lines = listed(&after(&["g"]));
    assert!(lines.contains(&(
        "g".to_owned(),
        "Select the first cue or menu option, or the row counted".to_owned()
    )));
}

#[test]
fn the_box_names_outputs_while_they_show_and_cues_while_a_cue_list_does() {
    let outputs = after(&["d"]).navigating(|navigation| navigation.with_outputs_shown(true));
    let lines = listed(&outputs);
    let has = |description: &str| lines.iter().any(|(_, shown)| shown == description);
    assert!(has("Cut the selected output and the next"));
    assert!(has("Cut the selected output to the clipboard"));
    assert!(!has("Cut the selected cue to the clipboard"));
    let cues = listed(&after(&["d"]));
    assert!(cues.iter().all(|(_, shown)| !shown.contains("output")));
}

#[test]
fn the_line_of_the_key_typed_again_comes_first() {
    let lines = listed(&after(&["g"]));
    assert_eq!(lines.first().map(|(keys, _)| keys.as_str()), Some("g"));
    assert_eq!(
        lines
            .iter()
            .skip(1)
            .map(|(keys, _)| keys.as_str())
            .collect::<Vec<_>>(),
        ["j", "k", "t", "T"]
    );
    let after_d = listed(&after(&["d"]));
    assert_eq!(after_d.first().map(|(keys, _)| keys.as_str()), Some("d"));
}

#[test]
fn the_doubled_line_counts_the_rows_that_the_count_takes() {
    let line = |keys: &[&str]| {
        listed(&after(keys))
            .into_iter()
            .find(|(shown, _)| shown == "d")
            .map(|(_, description)| description)
    };
    assert_eq!(
        line(&["3", "d"]).as_deref(),
        Some("Cut the selected cue and the next 2")
    );
    assert_eq!(
        line(&["d"]).as_deref(),
        Some("Cut the selected cue to the clipboard")
    );
    assert_eq!(
        line(&["1", "d"]).as_deref(),
        Some("Cut the selected cue to the clipboard")
    );
}

#[test]
fn show_mode_teaches_no_key_that_it_refuses() {
    let locked = |keys: &[&str]| {
        let app = after(keys);
        App {
            workspace: app.workspace.apply(Command::ShowMode(true)),
            ..app
        }
    };
    let lines = listed(&locked(&["d"]));
    let names = |text: &str| lines.iter().any(|(_, shown)| shown.contains(text));
    assert!(!names("Cut") && !names("Delete"));
    // Copy acts in show mode, so that its keys stay
    let copying = listed(&locked(&["y"]));
    assert!(
        copying
            .iter()
            .any(|(keys, shown)| keys == "y" && shown.starts_with("Copy"))
    );
}

#[test]
fn the_box_shows_after_a_prefix_key_and_not_otherwise() {
    assert!(view(&after(&["g"])).is_some());
    assert!(view(&after(&["d"])).is_some());
    assert!(view(&after(&[])).is_none());
}

#[test]
fn the_help_page_hides_the_box() {
    let app = after(&["g"]).typing_changed(|typing| typing.with_help(true));
    assert!(view(&app).is_none());
}

#[test]
fn the_box_teaches_no_key_that_does_nothing_while_the_outputs_show() {
    let dead: Vec<_> = ["g", "z", ">", "<"]
        .into_iter()
        .flat_map(|prefix| {
            let outputs =
                after(&[prefix]).navigating(|navigation| navigation.with_outputs_shown(true));
            listed(&outputs)
                .into_iter()
                .filter(|(_, description)| {
                    ["inspector tab", "group", "Indent", "Outdent"]
                        .iter()
                        .any(|word| description.contains(word))
                })
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(dead.is_empty(), "{dead:?}");
}
