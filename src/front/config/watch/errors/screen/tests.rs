// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    sync::{
        Mutex,
        atomic::{AtomicU16, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use terminal_size::{Height, Width};

use super::{redrawn, screen_on};
use crate::front::config::{Config, Problem};

const PAUSE: Duration = Duration::from_millis(1);

/// Columns and number of problems of one redraw
type Drawing = (u16, usize);

fn broken() -> Config {
    Config {
        problems: vec![Problem::new("no setting is named `colour`")],
        ..Config::default()
    }
}

/// Runs the loop of the screen on a terminal 80 columns wide while `test`
/// runs, which takes the way to send readings, the receiver of the redraws,
/// the columns, and the problems shown.  Returns what `test` returns, and
/// the redraws that came after it, once the loop ends with the sender.
fn driven<T>(
    test: impl FnOnce(
        mpsc::Sender<Config>,
        &mpsc::Receiver<Drawing>,
        &AtomicU16,
        &Mutex<Option<Config>>,
    ) -> T,
) -> (T, Vec<Drawing>) {
    let columns = AtomicU16::new(80);
    let shown = Mutex::new(None);
    let (sender, configs) = mpsc::channel();
    let (log, drawn) = mpsc::channel();
    thread::scope(|scope| {
        let (shown, columns, log) = (&shown, &columns, &log);
        let looping = scope.spawn(move || {
            screen_on(
                &configs,
                shown,
                PAUSE,
                || Some((Width(columns.load(Ordering::SeqCst)), Height(24))),
                |shown, config| {
                    let _ = log.send((columns.load(Ordering::SeqCst), config.problems.len()));
                    *shown = (!config.problems.is_empty()).then_some(config);
                },
            );
        });
        let result = test(sender, &drawn, columns, shown);
        looping
            .join()
            .expect("the loop ends once the sender is gone");
        (result, drawn.try_iter().collect())
    })
}

#[test]
fn problems_on_show_are_drawn_again_when_the_terminal_changes_size() {
    let ((), later) = driven(|sender, drawn, columns, _| {
        sender.send(broken()).expect("the loop takes it");
        assert_eq!(drawn.recv(), Ok((80, 1)));
        columns.store(100, Ordering::SeqCst);
        assert_eq!(drawn.recv(), Ok((100, 1)));
    });
    assert_eq!(later, vec![], "the same size draws nothing more");
}

#[test]
fn a_new_size_draws_nothing_once_the_problems_are_gone() {
    let (cleared, later) = driven(|sender, drawn, columns, shown| {
        sender.send(broken()).expect("the loop takes it");
        assert_eq!(drawn.recv(), Ok((80, 1)));
        sender.send(Config::default()).expect("the loop takes it");
        assert_eq!(drawn.recv(), Ok((80, 0)));
        columns.store(100, Ordering::SeqCst);
        shown.lock().expect("the lock is free").is_none()
    });
    assert!(cleared);
    assert_eq!(later, vec![]);
}

#[test]
fn redrawing_without_problems_leaves_none_shown() {
    let mut shown = None;
    redrawn(&mut shown, Config::default());
    assert!(shown.is_none());
}
