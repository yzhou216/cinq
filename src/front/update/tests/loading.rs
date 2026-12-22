// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::show;
use crate::{
    back::{Load, Media},
    front::App,
    testing::{load_files, loaded},
};

#[test]
fn one_load_runs_at_a_time_until_what_it_found_comes_back() {
    let app = show(None);
    let found = load_files(Load::all(&app.workspace, app.workspace.unloaded()));
    let (loading, first) = app.load();
    let (still, again) = loading.load();
    assert_eq!(first.units(), 2);
    assert_eq!(again.units(), 0);
    assert!(still.loading);
    let show = still.show.id();
    let found = still.loaded(show, Some(found));
    assert!(found.loading);
    assert_eq!(found.workspace.unloaded().count(), 0);
    assert!(!found.loaded(show, None).loading);
}

#[test]
fn window_draws_before_a_show_has_opened() {
    let _ = crate::front::view::view(&App::default());
}

fn read_once() -> App {
    let app = show(None);
    let found = load_files(Load::all(&app.workspace, app.workspace.unloaded()));
    let id = app.show.id();
    app.loaded(id, Some(found))
}

#[test]
fn one_recheck_runs_at_a_time_until_what_it_found_comes_back() {
    let app = read_once();
    assert_eq!(app.workspace.to_recheck().count(), 14);
    let (rechecking, first) = app.recheck();
    let (still, again) = rechecking.recheck();
    assert_eq!(first.units(), 2);
    assert_eq!(again.units(), 0);
    assert!(still.rechecking);
    let id = still.show.id();
    let found = still.rechecked(id, Some(Vec::new()));
    assert!(found.rechecking);
    assert!(!found.rechecked(id, None).rechecking);
}

#[test]
fn nothing_is_rechecked_before_a_file_has_been_read() {
    let (app, task) = show(None).recheck();
    assert_eq!(task.units(), 0);
    assert!(!app.rechecking);
}

#[test]
fn a_recheck_of_another_show_changes_nothing() {
    let (app, _) = read_once().recheck();
    let other = app.show.id().next();
    let kept = app.rechecked(other, None);
    assert!(kept.rechecking);
    let after = kept.rechecked(other, Some(Vec::new()));
    assert!(after.rechecking);
}

#[test]
fn what_a_recheck_found_for_the_show_is_applied() {
    let app = read_once();
    let id = app.show.id();
    let (cue, file) = app
        .workspace
        .to_recheck()
        .next()
        .map(|cue| (cue.id, cue.file_name().unwrap_or_default().to_owned()))
        .expect("a cue to recheck");
    let found = loaded(cue.0, &file, Media::Failed("drive gone".to_owned()));
    let media = |app: &App| {
        app.workspace
            .cues()
            .find(|each| each.id == cue)
            .map(|each| each.media.clone())
    };
    let other = read_once();
    let stale = other.show.id().next();
    let ignored = other.rechecked(stale, Some(vec![found.clone()]));
    assert_ne!(
        media(&ignored),
        Some(Media::Failed("drive gone".to_owned()))
    );
    let after = app.rechecked(id, Some(vec![found]));
    assert_eq!(media(&after), Some(Media::Failed("drive gone".to_owned())));
}
