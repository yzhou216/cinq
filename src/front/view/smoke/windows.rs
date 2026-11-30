// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{Point, Size};

use super::{
    SIZES, USUAL, drawn,
    fixtures::{every_kind, running, searching, states},
    holds, main_window,
};
use crate::{
    back::OutputId,
    front::{
        App,
        view::{hint, stage, widget::probe::Rig},
    },
};

#[test]
fn the_main_window_draws_every_state_at_every_size() {
    states().iter().for_each(|app| {
        SIZES.iter().for_each(|&(width, height)| {
            main_window(app, Size::new(width, height));
        });
    });
}

#[test]
fn a_search_shows_its_text_with_and_without_matches() {
    [("cue", false), ("zzz", true)]
        .iter()
        .for_each(|&(text, missed)| {
            let texts = main_window(&searching(every_kind(), text, missed), USUAL);
            assert!(holds(&texts, text), "the search line holds {text}");
        });
}

#[test]
fn the_outputs_draw_each_selected_at_every_size() {
    [OutputId(1), OutputId(2)].iter().for_each(|&output| {
        let app = every_kind().navigating(|navigation| {
            navigation
                .with_outputs_shown(true)
                .with_output(Some(output))
        });
        SIZES.iter().for_each(|&(width, height)| {
            main_window(&app, Size::new(width, height));
        });
    });
}

#[test]
fn the_labels_of_hint_mode_draw_at_every_size() {
    SIZES.iter().for_each(|&(width, height)| {
        let labels = [
            ("sa", Point::new(4.0, 4.0)),
            ("sd", Point::new(width, height)),
        ];
        drawn(Rig::sized(
            hint::layer(labels.into_iter()),
            Size::new(width, height),
        ));
    });
}

#[test]
fn the_stage_window_draws_with_and_without_pictures_at_every_size() {
    let shown = [App::default(), every_kind(), running(every_kind())];
    shown.iter().for_each(|app| {
        SIZES.iter().for_each(|&(width, height)| {
            drawn(Rig::sized(stage::view(app), Size::new(width, height)));
        });
    });
}

#[test]
fn an_empty_show_draws_at_every_size() {
    SIZES.iter().for_each(|&(width, height)| {
        main_window(&App::default(), Size::new(width, height));
    });
}
