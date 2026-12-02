// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{screen::Screen, show};
use crate::{
    back::CueId,
    front::{
        Message, Report,
        layout::Tops,
        update::{Measured, rows::paging::viewport::Shape},
    },
};

/// Keys that read the measure: pages, half pages, lines, rows in view, and
/// rows put at a height
const KEYS: [&str; 13] = [
    "Control+f",
    "PageDown",
    "Control+b",
    "PageUp",
    "Control+d",
    "Control+u",
    "Control+e",
    "Control+y",
    "H",
    "M",
    "L",
    "z t",
    "z z",
];

/// Returns the row selected, counted from one, and the offset of the list
fn landed(screen: &Screen) -> (Option<usize>, f32) {
    (screen.row(), screen.offset)
}

#[test]
fn the_first_key_after_the_mouse_scrolled_the_list_lands_as_after_a_measure_of_it() {
    // A measure is kept before the mouse moves the list, as after a key
    let kept = |cue| Screen::of(show(Some(CueId(cue)))).measured();
    let moves: [fn(Screen) -> Screen; 2] =
        [|screen| screen.wheeled(4.0), |screen| screen.dragged(4.0)];
    moves.into_iter().for_each(|moved| {
        [1, 6, 12].into_iter().for_each(|cue| {
            KEYS.into_iter().chain(["z b"]).for_each(|keys| {
                // Used to be measured at once, on the message of the mouse
                let before = moved(kept(cue)).measured().typing(keys);
                let after = moved(kept(cue)).typing(keys);
                assert_eq!(landed(&after), landed(&before), "{keys} from cue {cue}");
                // The next key reads what the landing left
                let (before, after) = (before.typing(keys), after.typing(keys));
                assert_eq!(
                    landed(&after),
                    landed(&before),
                    "{keys} twice from cue {cue}"
                );
            });
        });
    });
    // Not a measure kept from before, which a page down from the top would read
    let moved = kept(1).wheeled(4.0).typing("Control+f");
    assert_eq!(landed(&moved), (Some(12), 140.0));
}

#[test]
fn an_answer_to_a_measure_asked_before_the_wheel_turned_does_not_replace_the_measure() {
    let list = Screen::of(show(Some(CueId(1)))).measured();
    let (rows, count, serial) = (
        list.app.rows(),
        list.app.row_count(),
        list.app.measures.serial(),
    );
    let mut late = list.wheeled(4.0);
    late.deliver(Message::Report(Report::Measured(Measured::Rows {
        serial,
        rows,
        count,
        shape: Shape {
            view: 100.0,
            content: 240.0,
            scrolled: 0.0,
            tops: Tops::default(),
        },
    })));
    let on_time = Screen::of(show(Some(CueId(1))))
        .measured()
        .wheeled(4.0)
        .typing("Control+f");
    assert_eq!(landed(&late.typing("Control+f")), landed(&on_time));
}

#[test]
fn a_notch_and_a_page_key_cost_the_messages_that_they_did_and_a_run_of_notches_far_fewer() {
    let counted = |notches: usize, measuring: bool| {
        let list = Screen::of(show(Some(CueId(1)))).measured();
        let list = Screen {
            messages: 0,
            ..list
        };
        let turned = (0..notches).fold(list, |list, _| {
            let list = list.wheeled(1.0);
            if measuring { list.measured() } else { list }
        });
        turned.typing("Control+f").messages
    };
    // A notch, then the page: the message of the wheel, the landing, and the
    // measure after it, where it was the wheel, its measure, and the page
    // measuring again
    assert_eq!((counted(1, true), counted(1, false)), (3, 3));
    // Twenty notches, with no page in between
    assert_eq!((counted(20, true), counted(20, false)), (41, 3));
}
