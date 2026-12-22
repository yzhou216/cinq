// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{sync::Arc, time::Duration};

use super::Claims;
use crate::waiting;

const WAIT: Duration = Duration::from_secs(5);

#[test]
fn ask_that_answered_leaves_the_key_free_for_the_next() {
    static CLAIMS: Claims<u8> = Claims::new();
    let first = CLAIMS.answered(1, WAIT, "ask", || "one");
    let second = CLAIMS.answered(1, WAIT, "ask", || "two");
    assert_eq!((first, second), (Some("one"), Some("two")));
}

#[test]
fn ask_that_panicked_leaves_the_key_free_for_the_next() {
    static CLAIMS: Claims<u8> = Claims::new();
    let lost = CLAIMS.answered(1, WAIT, "ask", || -> u8 { panic!("a stat that panics") });
    assert_eq!(lost, None);
    // The thread gives the claim back as it unwinds, a moment after the
    // asker has seen that there is no answer
    let later = waiting::until("the key to be free", || {
        CLAIMS.answered(1, WAIT, "ask", || "again")
    });
    assert_eq!(later, "again");
}

#[test]
fn key_whose_ask_is_still_going_is_not_asked_again_and_stays_claimed() {
    static CLAIMS: Claims<u8> = Claims::new();
    let (_held, blocked) = std::sync::mpsc::channel::<()>();
    let first = CLAIMS.answered(1, Duration::from_millis(20), "ask", move || {
        // Waits until the test ends, as a stat on a dead mount does
        let _ = blocked.recv();
    });
    let again = CLAIMS.answered(1, WAIT, "ask", || ());
    let once_more = CLAIMS.answered(1, WAIT, "ask", || ());
    let other = CLAIMS.answered(2, WAIT, "ask", || ());
    assert_eq!(
        (first, again, once_more, other),
        (None, None, None, Some(()))
    );
}

#[test]
fn pass_goes_on_past_an_ask_that_panicked() {
    static CLAIMS: Claims<u8> = Claims::new();
    let items: Arc<[u8]> = Arc::new([1, 2]);
    let ask = |item: &u8| {
        assert_ne!(*item, 1, "a stat that panics");
        *item == 2
    };
    assert!(CLAIMS.any(&items, |item| item, WAIT, "ask", ask));
}
