// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use strum::VariantArray;

use super::{
    USUAL,
    fixtures::{applying, every_kind, selecting, warned},
    holds, main_window,
};
use crate::{
    back::{Command, Kind},
    front::Tab,
};

#[test]
fn each_kind_of_cue_draws_selected_on_each_tab() {
    Kind::VARIANTS.iter().zip(1..).for_each(|(kind, id)| {
        Tab::VARIANTS.iter().for_each(|&tab| {
            let app = selecting(every_kind(), id).navigating(|navigation| navigation.with_tab(tab));
            let texts = main_window(&app, USUAL);
            assert!(
                tab != Tab::Basics || holds(&texts, &format!("{kind} cue")),
                "the name of the {kind} cue shows in its fields"
            );
        });
    });
}

#[test]
fn each_warning_draws_selected_on_each_tab() {
    (1..=6).for_each(|id| {
        Tab::VARIANTS.iter().for_each(|&tab| {
            let app = selecting(warned(), id).navigating(|navigation| navigation.with_tab(tab));
            main_window(&app, USUAL);
        });
    });
}

#[test]
fn show_mode_draws_each_kind_selected_on_each_tab() {
    let locked = || applying(every_kind(), [Command::ShowMode(true)]);
    (1..=Kind::VARIANTS.len() as u32).for_each(|id| {
        Tab::VARIANTS.iter().for_each(|&tab| {
            main_window(
                &selecting(locked(), id).navigating(|navigation| navigation.with_tab(tab)),
                USUAL,
            );
        });
    });
}
