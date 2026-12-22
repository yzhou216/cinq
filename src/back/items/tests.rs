// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::replaced;

#[test]
fn item_changes_in_its_place_and_the_others_keep_their_order() {
    let items = || vec![1, 2, 3, 4];
    let changed = |index| replaced(items(), index, |item| item * 10);
    assert_eq!(changed(0), [10, 2, 3, 4]);
    assert_eq!(changed(1), [1, 20, 3, 4]);
    assert_eq!(changed(3), [1, 2, 3, 40]);
    assert_eq!(changed(4), [1, 2, 3, 4]);
    assert_eq!(replaced(Vec::new(), 0, |item: u8| item + 1), []);
}
