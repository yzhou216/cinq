// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::survived;

#[test]
fn work_that_finishes_gives_its_value() {
    assert_eq!(survived("test worker", || 7), Ok(7));
}

#[test]
fn work_that_panics_gives_the_message_of_the_panic() {
    assert_eq!(
        survived("test worker", || panic!("plain text")),
        Err::<(), _>("plain text".to_owned())
    );
    let number = 3;
    assert_eq!(
        survived("test worker", || panic!("item {number}")),
        Err::<(), _>("item 3".to_owned())
    );
    assert_eq!(
        survived("test worker", || std::panic::panic_any(5_u8)),
        Err::<(), _>("no message".to_owned())
    );
}

#[test]
fn a_worker_stays_failed_until_it_finishes_an_item() {
    let failed = || super::failed().contains(&"failing test worker".to_owned());
    assert!(!failed());
    let _ = survived("failing test worker", || panic!("item"));
    assert!(failed());
    assert_eq!(survived("failing test worker", || 1), Ok(1));
    assert!(!failed());
}
