// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{
    back::{Cue, CueId, Kind},
    front::{
        App, Problems,
        view::sidebar::problems::{Line, limited, lines},
    },
    testing::fresh,
};

#[test]
fn the_sidebar_lists_three_warnings_and_counts_the_rest() {
    assert_eq!(limited(vec![1, 2, 3]), (vec![1, 2, 3], 0));
    assert_eq!(
        limited(vec![1, 2, 3, 4]),
        (vec![1, 2, 3, 4], 0),
        "a line for one warning takes the room of the warning"
    );
    assert_eq!(limited(vec![1, 2, 3, 4, 5]), (vec![1, 2, 3], 2));
    assert_eq!(limited(vec![1, 2, 3, 4, 5, 6, 7, 8]), (vec![1, 2, 3], 5));
    assert_eq!(limited(Vec::<u8>::new()), (Vec::new(), 0));
}

#[test]
fn many_problem_cues_list_the_first_three_and_count_the_rest() {
    let cues = (1..=100)
        .map(|id| Cue::new(CueId(id), id.to_string(), Kind::Fade, "Duck").build())
        .collect();
    let app = App {
        workspace: fresh(cues),
        ..App::default()
    };
    let (shown, left) = limited(lines(&app));
    let told: Vec<&str> = shown
        .iter()
        .map(|line| match line {
            Line::Plain(told, _) | Line::Press(told, _) => told.as_str(),
        })
        .collect();
    assert_eq!(
        told,
        [
            "1 Duck: no target cue",
            "2 Duck: no target cue",
            "3 Duck: no target cue"
        ]
    );
    assert_eq!(left, 97, "and 97 more");
    assert_eq!(crate::front::warnings::warnings(&app), 100);
}

#[test]
fn a_worker_that_survived_a_panic_is_listed_and_counted_until_it_recovers() {
    let told = |app: &App| {
        lines(app)
            .map(|line| match line {
                Line::Plain(told, _) | Line::Press(told, _) => told,
            })
            .collect::<Vec<_>>()
    };
    let calm = App::default();
    let crashed = App {
        problems: Problems {
            crashed: vec!["light output".to_owned()],
            ..Problems::default()
        },
        ..App::default()
    };
    assert_eq!(told(&calm), Vec::<String>::new());
    assert_eq!(told(&crashed), ["Light output: internal error"]);
    assert_eq!(
        crate::front::warnings::warnings(&crashed),
        crate::front::warnings::warnings(&calm) + 1
    );
    let recovered = App {
        problems: Problems {
            crashed: Vec::new(),
            ..crashed.problems
        },
        ..crashed
    };
    assert_eq!(told(&recovered), Vec::<String>::new());
}
