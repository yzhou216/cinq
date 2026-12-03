// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::output_names;

#[test]
fn a_name_that_differs_from_another_only_by_spaces_around_it_is_refused() {
    let show = house_and_sub()
        .apply(rename_output(2, "House "))
        .apply(rename_output(2, " House"));
    assert_eq!(output_names(&show), ["House", "Sub"]);
}

#[test]
fn show_file_keeps_names_with_quotes_dots_and_spaces_and_the_sends_to_them() {
    let awkward = [
        "a.b",
        "\"q\"",
        "back\\slash",
        " lead",
        "trail ",
        "x = 1",
        "[t]",
    ];
    let named = awkward
        .iter()
        .zip(3..)
        .fold(house_and_sub(), |show, (name, id)| {
            show.apply(Command::add_output(usize::MAX, 1))
                .apply(rename_output(id, name))
        });
    let levels: Vec<(u32, f32)> = (1..=9).map(|id| (id, -3.0)).collect();
    let show = named
        .apply(rename_output(1, "# House"))
        .apply(send_on(&levels));
    let text = show.show(None);
    let read = Workspace::from_show(&text, "/").expect("the show reads back");
    assert_eq!(read.outputs(), show.outputs());
    assert_eq!(sends_of_cue(&read), sends_of_cue(&show), "{text}");
}

#[test]
fn a_cut_output_that_comes_back_by_undo_and_redo_keeps_the_sends_to_it() {
    let show = house_and_sub().apply(send_on(&[(1, 0.0), (2, -3.0)]));
    let back = show
        .apply(Command::CutOutputs(vec![OutputId(2)]))
        .apply(Command::Undo)
        .apply(Command::Redo)
        .apply(Command::Undo);
    assert_eq!(sends_of_cue(&back), sends(&[(1, 0.0), (2, -3.0)]));
}
