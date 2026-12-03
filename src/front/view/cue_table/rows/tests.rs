// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod building;
mod peek;
mod timing;
mod tops;

use iced::Size;

use super::super::{SCROLL_BAR, heights::tests::cues, list};
use crate::{
    back::CueId,
    front::{App, view::widget::probe::Rig},
    testing::fresh,
};

/// Size of the window that the tests lay the list out in
const WINDOW: Size = Size::new(1000.0, 600.0);

fn app(count: u32, selected: u32) -> App {
    App {
        workspace: fresh(cues(count, true)),
        ..App::default()
    }
    .navigating(|navigation| navigation.with_selected(Some(CueId(selected))))
}

/// Returns the list of `app` laid out in the window, which builds only the
/// rows near the window from `virtual_from` rows on
fn rig(app: &App, virtual_from: usize) -> Rig<'_> {
    Rig::sized(list(app, WINDOW.width - SCROLL_BAR, virtual_from), WINDOW)
}
