// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::net::{IpAddr, Ipv4Addr};

use iced::window;

use super::super::told;
use crate::{
    back::{Heard, Load, Remote},
    front::{
        App, Message, Report,
        config::{Config, Source},
        update::tests::show,
    },
    testing::load_files,
};

/// Returns how many subscriptions the state holds
fn units(app: &App) -> usize {
    app.subscription().units()
}

/// Returns the default configuration once `set` has changed it, since its
/// text is private to the module
fn configured(set: impl FnOnce(&mut Config)) -> Config {
    let mut config = Config::default();
    set(&mut config);
    config
}

#[test]
fn files_that_cues_have_read_are_watched_and_a_show_without_any_is_not() {
    let app = show(None);
    let before = units(&app);
    let found = load_files(Load::all(&app.workspace, app.workspace.unloaded()));
    let (loading, _) = app.load();
    let show = loading.show.id();
    let read = loading.loaded(show, Some(found));
    assert_eq!(units(&read), before + 1);
}

#[test]
fn the_file_of_the_configuration_is_watched_when_there_is_one() {
    let with = |source| {
        units(&App {
            config: configured(|config| config.source = source),
            ..App::default()
        })
    };
    let none = with(Source::NoDirectory);
    assert_eq!(with(Source::File("config.toml".into())), none + 1);
    assert_eq!(with(Source::Missing("config.toml".into())), none + 1);
}

#[test]
fn an_address_to_listen_on_starts_a_listener_and_none_does_not() {
    let with = |address| {
        units(&App {
            config: configured(|config| config.osc_listen = address),
            ..App::default()
        })
    };
    let none = with(None);
    assert_eq!(with(Some("127.0.0.1:53000".parse().unwrap())), none + 1);
}

#[test]
fn what_the_listener_hears_becomes_the_message_that_tells_it() {
    let from = IpAddr::V4(Ipv4Addr::LOCALHOST);
    assert!(matches!(
        told(Heard::Command(from, Remote::Go)),
        Message::Remote(address, Remote::Go) if address == from
    ));
    assert!(matches!(
        told(Heard::Ignored("odd".into())),
        Message::Report(Report::OscIgnored(line)) if line == "odd"
    ));
    assert!(matches!(
        told(Heard::Failed("in use".into())),
        Message::Report(Report::OscFailed(problem)) if problem == "in use"
    ));
    assert!(matches!(
        told(Heard::Listening),
        Message::Report(Report::OscListening)
    ));
}

#[test]
fn ticks_wait_for_no_window_except_on_windows() {
    let app = App {
        main: Some(window::Id::unique()),
        ..App::default()
    };
    assert_eq!(app.paced_windows().len(), usize::from(cfg!(windows)));
}
