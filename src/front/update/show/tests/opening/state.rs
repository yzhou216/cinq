// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::{Direction, Message, app::Navigation};

#[test]
fn opening_another_show_clears_the_places_to_go_back_to() {
    let lists = SHOW.replace("Main", "Main\"\n\n[[list]]\nname = \"Preshow");
    let app = App::default()
        .opened(found(Some(STORM), Some(&lists), None))
        .next(Message::SwitchList(1))
        .0;
    assert!(app.can_go_back());
    let app = app.opened(found(Some(CALM), Some(SHOW), None));
    assert!(!app.can_go_back() && !app.can_go_forward());
}

#[test]
fn opening_another_show_resets_the_rows_of_a_half_page_that_a_count_set() {
    let app = App {
        navigation: Navigation::default().with_scroll(Some(5)),
        ..App::default()
    };
    let app = app.opened(found(Some(CALM), Some(SHOW), None));
    assert_eq!(app.navigation.scroll(), None);
}

#[test]
fn opening_a_show_closes_the_search_line() {
    let (searching, _) = storm().searching(Direction::Backward);
    assert!(searching.typing.search().is_some());
    let app = searching.opened(found(Some(CALM), Some(SHOW), None));
    assert!(app.typing.search().is_none());
}

#[test]
fn opening_a_show_over_the_outputs_selects_one_of_its_outputs() {
    let app = storm().handled(Message::ShowOutputs).0;
    let added = (0..2).fold(app, |app, _| app.handled(Message::Add(Place::After, 1)).0);
    let opened = added.opened(found(Some(CALM), Some(SHOW), None));
    assert!(opened.navigation.outputs_shown());
    assert!(opened.output_row().is_some());
}

#[test]
fn opening_a_show_leaves_hint_mode_since_its_labels_stand_for_the_old_show() {
    let (hinting, _) = storm().hinting();
    assert!(hinting.typing.hints().is_some());
    let opened = hinting.opened(found(Some(CALM), Some(SHOW), None));
    assert!(opened.typing.hints().is_none());
}

#[test]
fn opening_a_show_loads_its_files_though_the_loading_of_the_one_that_went_never_ends() {
    let audio = SHOW.replace("memo", "audio") + "file = \"rain.ogg\"\n";
    let stuck = App {
        loading: true,
        rechecking: true,
        ..storm()
    };
    let (opened, task) = stuck.opened(found(Some(CALM), Some(&audio), None)).load();
    assert_eq!(task.units(), 2);
    assert!(opened.loading);
    assert!(!opened.rechecking);
    // What the show that went found is for no show on screen
    let gone = opened.show.id().wrapping_sub(1);
    assert!(opened.loaded(gone, None).loading);
}
