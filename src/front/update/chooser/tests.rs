// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use super::*;
use crate::{front::update::show::tests::run, testing::temporary};

/// Returns the purpose of the chooser of the file of cue 2 of the show of
/// the second opening
fn cue() -> Purpose {
    Purpose::Cue {
        show: ShowId::default().next(),
        cue: CueId(2),
    }
}

#[test]
fn chooser_of_a_cue_tells_that_it_closed_after_the_file_chosen_or_without_one() {
    let file = Path::new("sounds").join("rain.flac");
    let chosen = run(cue().answer(Some(file.clone()), None));
    assert!(
        matches!(
            &chosen[..],
            [Message::FileChosen(show, CueId(2), path), Message::ChooserClosed]
                if *show == ShowId::default().next() && *path == file
        ),
        "{chosen:?}"
    );
    let closed = run(cue().answer(None, None));
    assert!(matches!(closed[..], [Message::ChooserClosed]), "{closed:?}");
}

#[test]
fn chooser_of_a_save_saves_in_the_file_chosen_with_the_ending_of_a_show() {
    let save = Purpose::Save("untitled.cinq.toml".to_owned());
    let chosen = run(save.answer(Some(PathBuf::from("storm")), None));
    assert!(
        matches!(&chosen[..], [Message::SaveTo(file)] if file == Path::new("storm.cinq.toml")),
        "{chosen:?}"
    );
    assert!(run(save.answer(None, None)).is_empty());
}

#[test]
fn chooser_of_a_show_opens_the_file_chosen_and_nothing_without_one() {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    let chosen = run(Purpose::Open.answer(Some(file), None));
    assert!(matches!(chosen[..], [Message::Opened(_)]), "{chosen:?}");
    assert!(run(Purpose::Open.answer(None, None)).is_empty());
}
