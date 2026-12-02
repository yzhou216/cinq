// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::Workspace;

#[test]
fn kept_changes_of_a_new_show_keep_the_relative_names_of_its_files() {
    let (mut keeper, _directory) = keeper();
    let new = App::default()
        .opened(found(None, None, None))
        .send(Command::Add {
            list: 0,
            kind: Kind::Audio,
            at: Place::End,
            count: 1,
        })
        .send(Command::Edit(CueId(1), Edit::File("storm.ogg".to_owned())));
    assert_eq!(kept_by(&mut keeper, &new), None);
    keeper.settled();
    let reader = keeper.reader().expect("the keeper has a directory");
    let kept = reader
        .read(None, Path::new("/shows"), None)
        .expect("the kept file reads")
        .expect("the changes are kept");
    let back = Workspace::from_show(&kept, "/shows").expect("the kept file is a show");
    let file = back.cue(CueId(1)).and_then(Cue::file_name);
    assert_eq!(file, Some("storm.ogg"));
}
