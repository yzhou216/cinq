// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::decoder::{self, Sent, UNDECODABLE};

#[test]
fn pass_that_panics_fails_like_a_damaged_file_and_the_next_pass_ends() {
    let failed = decoder::concluded(|| panic!("odd stream"));
    assert!(matches!(failed, Some(Sent::Failed(reason)) if reason == UNDECODABLE));
    assert!(matches!(decoder::concluded(|| Ok(3)), Some(Sent::Ended)));
}
