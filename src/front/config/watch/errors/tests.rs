// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod panicking;

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use super::screen::{CLEAR, ENTER, LEAVE, drawn_on, restored_on, switched, written};
use crate::front::config::{Config, Problem};

pub(super) fn broken() -> Config {
    Config {
        problems: vec![Problem::new("no setting is named `colour`")],
        ..Config::default()
    }
}

/// Terminal that keeps the bytes it takes, so that a test can read them
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("the bytes can be locked")
            .extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Returns the bytes that a redraw writes from `shown` to `config`, and
/// whether `shown` holds problems afterwards
fn drawn(mut shown: Option<Config>, config: Config) -> (String, bool) {
    let taken = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&taken);
    drawn_on(move || Ok(Kept(kept)), &mut shown, config);
    (text(&taken), shown.is_some())
}

/// Returns the bytes that a restore writes from `shown`, whether `shown`
/// holds problems afterwards, and whether the restore returns any
fn restored(mut shown: Option<Config>) -> (String, bool, bool) {
    let taken = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&taken);
    let returned = restored_on(move || Ok(Kept(kept)), &mut shown);
    (text(&taken), shown.is_some(), returned.is_some())
}

fn text(taken: &Mutex<Vec<u8>>) -> String {
    let bytes = taken.lock().expect("the bytes can be locked").clone();
    String::from_utf8(bytes).expect("the bytes are text")
}

#[test]
fn problems_take_a_screen_of_their_own_until_none_are_left() {
    let fine = Config::default();
    let entered = switched(false, &broken());
    assert!(
        entered.starts_with(&format!("{ENTER}{CLEAR}")),
        "{entered:?}"
    );
    assert!(entered.contains("config.toml: no setting is named `colour`"));
    let redrawn = switched(true, &broken());
    assert!(
        redrawn.starts_with(CLEAR) && !redrawn.contains(ENTER),
        "{redrawn:?}"
    );
    assert_eq!(switched(true, &fine), LEAVE);
    assert_eq!(switched(false, &fine), "");
}

#[test]
fn log_takes_the_problems_of_each_reading_and_nothing_without_them() {
    assert!(written(&broken()).contains("config.toml: no setting is named `colour`"));
    assert_eq!(written(&Config::default()), "");
}

#[test]
fn showing_problems_enters_the_screen_and_then_draws_them() {
    let (bytes, showing) = drawn(None, broken());
    assert_eq!(bytes, format!("{ENTER}{CLEAR}{}", written(&broken())));
    assert!(showing);
}

#[test]
fn redrawing_while_shown_clears_and_draws_without_entering_again() {
    let other = Config {
        problems: vec![Problem::new("no setting is named `pitch`")],
        ..Config::default()
    };
    let (bytes, showing) = drawn(Some(broken()), other.clone());
    assert_eq!(bytes, format!("{CLEAR}{}", written(&other)));
    assert!(showing);
}

#[test]
fn clearing_the_problems_leaves_the_screen_and_keeps_none_shown() {
    assert_eq!(
        drawn(Some(broken()), Config::default()),
        (LEAVE.to_owned(), false)
    );
}

#[test]
fn no_problems_from_the_main_screen_write_nothing() {
    assert_eq!(drawn(None, Config::default()), (String::new(), false));
}

#[test]
fn restoring_leaves_the_screen_and_returns_the_problems_for_the_main_screen() {
    assert_eq!(restored(Some(broken())), (LEAVE.to_owned(), false, true));
}

#[test]
fn restoring_without_problems_shown_writes_nothing() {
    assert_eq!(restored(None), (String::new(), false, false));
}
