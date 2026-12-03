// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{
    back::{Command, Cue, CueId, Edit, Kind, Media, OutputId, Sends},
    front::{
        App,
        view::sidebar::problems::{Line, lines},
        warnings::warnings,
    },
    testing::{audio, fresh, loaded, sound},
};

fn told(app: &App) -> Vec<String> {
    lines(app)
        .map(|line| match line {
            Line::Plain(told, _) | Line::Press(told, _) => told,
        })
        .collect()
}

fn stranded(id: u32) -> Command {
    let sends: Sends = [(OutputId(9), 0.0)].into();
    Command::Edit(CueId(id), Edit::Sends(Some(sends)))
}

fn show() -> App {
    let fade = Cue::new(CueId(1), "1", Kind::Fade, "Duck").build();
    let light = Cue::new(CueId(2), "2", Kind::Light, "Look").build();
    let workspace = fresh(vec![fade, light, audio(3), audio(4)])
        .apply(loaded(3, "sound.ogg", sound(5.0)))
        .apply(loaded(4, "sound.ogg", Media::Failed("gone".to_owned())))
        .apply(stranded(3))
        .apply(stranded(4));
    App {
        workspace,
        ..App::default()
    }
}

#[test]
fn the_count_and_the_list_agree_through_undo_and_redo() {
    let agree = |app: &App, count: usize| {
        assert_eq!(told(app).len(), count, "{:?}", told(app));
        assert_eq!(warnings(app), count);
    };
    let app = show();
    // No target, no levels, and sends to no output twice, one of which also fails to load
    agree(&app, 5);
    let undone = App {
        workspace: app.workspace.apply(Command::Undo),
        ..app
    };
    agree(&undone, 4);
    let redone = App {
        workspace: undone.workspace.apply(Command::Redo),
        ..undone
    };
    agree(&redone, 5);
}

#[test]
fn a_cue_whose_file_is_still_loading_is_no_warning() {
    let app = App {
        workspace: fresh(vec![audio(1)]),
        ..App::default()
    };
    assert_eq!(told(&app), Vec::<String>::new());
    assert_eq!(warnings(&app), 0);
}

#[test]
fn a_cue_whose_file_fails_to_load_is_one_warning() {
    let app = App {
        workspace: fresh(vec![audio(1)]).apply(loaded(
            1,
            "sound.ogg",
            Media::Failed("gone".into()),
        )),
        ..App::default()
    };
    assert_eq!(told(&app), ["1 Sound: gone"].map(String::from));
    assert_eq!(warnings(&app), 1);
}
