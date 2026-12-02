// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{after, show};
use crate::front::{App, Message, Tab};

fn on(app: App, messages: impl IntoIterator<Item = Message>) -> Tab {
    after(app, messages).navigation.tab()
}

#[test]
fn tabs_wrap_at_both_ends_and_whatever_the_count() {
    assert_eq!(Tab::Patch.stepped(1), Tab::Basics);
    assert_eq!(Tab::Basics.stepped(-1), Tab::Patch);
    assert_eq!(Tab::Basics.stepped(isize::MIN), Tab::Basics);
    assert_eq!(Tab::Basics.stepped(isize::MAX), Tab::Patch);
    assert_eq!(Tab::numbered(0), Tab::Basics);
    assert_eq!(Tab::numbered(2), Tab::Time);
    assert_eq!(Tab::numbered(usize::MAX), Tab::Patch);
}

#[test]
fn count_before_the_key_of_next_tab_shows_that_tab_and_the_last_when_it_is_past_the_end() {
    assert_eq!(on(show(None), [Message::ShowTab(3)]), Tab::Levels);
    assert_eq!(on(show(None), [Message::ShowTab(9)]), Tab::Patch);
    assert_eq!(
        on(show(None), [Message::ShowTab(3), Message::StepTab(-2)]),
        Tab::Basics
    );
}
