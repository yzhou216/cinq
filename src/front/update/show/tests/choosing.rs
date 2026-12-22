// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Filters of the choosers of show files
fn shows() -> Vec<Filter> {
    vec![Filter {
        name: "Shows",
        endings: vec!["cinq.toml".to_owned()],
    }]
}

#[test]
fn chooser_of_a_show_to_open_offers_shows_from_the_directory_of_the_show_on_screen() {
    let (_, chooser) = storm().choosing_show().without_chooser();
    let expected = Chooser {
        title: "Open show",
        filters: shows(),
        directory: Some(PathBuf::from("/shows")),
        purpose: Purpose::Open,
    };
    assert_eq!(chooser, Some(expected));
    let (_, new) = App::default().choosing_show().without_chooser();
    assert_eq!(new.and_then(|chooser| chooser.directory), None);
}

#[test]
fn chooser_of_a_file_to_save_in_offers_the_name_of_the_show_or_untitled() {
    let (_, chooser) = storm().choosing_file().without_chooser();
    let expected = Chooser {
        title: "Save show",
        filters: shows(),
        directory: Some(PathBuf::from("/shows")),
        purpose: Purpose::Save("storm.cinq.toml".to_owned()),
    };
    assert_eq!(chooser, Some(expected));
    let (_, new) = App::default().choosing_file().without_chooser();
    let new = new.expect("a new show asks where to save");
    assert_eq!(new.purpose, Purpose::Save("untitled.cinq.toml".to_owned()));
    assert_eq!(new.directory, None);
}

#[test]
fn saving_asks_where_only_for_a_show_without_a_file() {
    let (saved, task) = storm().save();
    assert!(saved.chooser.is_none() && task.units() > 0);
    let (new, task) = App::default().save();
    assert!(new.chooser.is_some() && task.units() == 0);
}
