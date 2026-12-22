// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod deleting;
mod numbering;
mod running;

use super::*;
use crate::testing::found;

#[test]
fn show_mode_blocks_edits_but_not_playback() {
    let workspace = workspace(vec![audio(1), audio(2)])
        .apply(Command::ShowMode(true))
        .apply(rename(1, "Renamed"))
        .apply(moving(1, 1))
        .apply(GO);
    assert_eq!(workspace.cue(CueId(1)).unwrap().name, "Sound");
    assert_eq!(ids(&workspace), [1, 2]);
    assert_eq!(workspace.active().len(), 1);
}

#[test]
fn new_cue_before_another_targets_the_cue_it_follows() {
    let workspace =
        workspace(vec![audio(1), audio(2)]).apply(add(0, Kind::Fade, Place::Before(CueId(2))));
    assert_eq!(ids(&workspace), [1, 3, 2]);
    assert_eq!(workspace.lists()[0].cues[1].target, Some(CueId(1)));
}

#[test]
fn new_fade_cue_targets_the_picture_or_video_cue_it_follows() {
    [picture(1), video(1)].into_iter().for_each(|cue| {
        let kind = cue.kind;
        let workspace = workspace(vec![cue]).apply(add(0, Kind::Fade, Place::After(CueId(1))));
        assert_eq!(
            workspace.lists()[0].cues[1].target,
            Some(CueId(1)),
            "{kind:?}"
        );
    });
}

#[test]
fn cue_added_waits_on_standby_only_at_the_end_of_a_list_played_to_its_end() {
    let played = workspace(vec![audio(1)]).apply(GO);
    assert_eq!(standby(&played), None);
    let id = played.next_cue_id().expect("identities remain").0;
    let above = played
        .clone()
        .apply(add(0, Kind::Audio, Place::Before(CueId(1))));
    assert_eq!(standby(&above), None);
    let below = played.apply(add(0, Kind::Audio, Place::After(CueId(1))));
    assert_eq!(standby(&below), Some(id));
    let waiting = workspace(vec![audio(1), audio(2)]).apply(add(0, Kind::Audio, Place::End));
    assert_eq!(standby(&waiting), Some(1));
}

#[test]
fn moved_cue_stops_at_either_end_of_its_list_and_keeps_standby() {
    let shown = workspace(vec![audio(1), audio(2), audio(3)]);
    let down = shown.clone().apply(moving(1, 5));
    assert_eq!(ids(&down), [2, 3, 1]);
    assert_eq!(standby(&down), Some(1));
    assert_eq!(ids(&shown.clone().apply(moving(3, -1))), [1, 3, 2]);
    // A distance as large as a number can hold does not overflow
    assert_eq!(ids(&shown.clone().apply(moving(2, isize::MAX))), [1, 3, 2]);
    assert_eq!(ids(&shown.apply(moving(2, isize::MIN))), [2, 1, 3]);
}

#[test]
fn loading_ignores_a_file_that_has_been_replaced() {
    let replaced = workspace(vec![audio(1)]).apply(edit(1, Edit::File("other.ogg".to_owned())));
    let stale = replaced.clone().apply(loaded(1, "sound.ogg", sound(10.0)));
    let cue = stale.cue(CueId(1)).unwrap();
    assert_eq!(stale.problem(cue), Some(Problem::NotLoaded));
    // Failure of the file that was replaced leaves the cue playing
    let playing = replaced
        .apply(loaded(1, "other.ogg", sound(10.0)))
        .apply(GO)
        .apply(not_found(1));
    assert!(playing.active_of(CueId(1)).is_some());
}

#[test]
fn files_read_together_are_recorded_as_if_each_had_come_alone() {
    let fired = lists_of(vec![
        vec![continuing_after(1, 2.0), audio(2), audio(3)],
        vec![audio(4)],
    ])
    .apply(GO)
    .apply(edit(3, Edit::File("other.ogg".to_owned())));
    let failed = Media::Failed("file not found".to_owned());
    let together = fired.apply(Command::Loaded(vec![
        found(1, "sound.ogg", failed.clone()),
        found(2, "sound.ogg", sound(5.0)),
        found(3, "sound.ogg", sound(5.0)),
        found(4, "sound.ogg", failed.clone()),
        found(4, "sound.ogg", sound(7.0)),
    ]));
    // Run that could not start ends and its chain plays on
    assert_eq!(running(&together), [2]);
    let media = |id| together.cue(CueId(id)).map(|cue| cue.media.clone());
    assert_eq!(media(1), Some(failed));
    assert_eq!(media(2), Some(sound(5.0)));
    // Cue given another file since keeps waiting for it
    assert_eq!(media(3), Some(Media::Unloaded));
    assert_eq!(media(4), Some(sound(7.0)));
}

#[test]
fn new_cues_are_numbered_after_the_highest_number_of_any_list() {
    let lists = vec![
        CueList::new("Main", vec![audio(1), audio(7)]),
        CueList::new("Preshow", Vec::new()),
    ];
    let workspace = Workspace::new(lists).apply(add(1, Kind::Memo, Place::End));
    assert_eq!(workspace.lists()[1].cues[0].number, "8");
}

#[test]
fn run_whose_sound_cannot_start_ends_and_its_chain_plays_on() {
    let workspace = workspace(vec![continuing_after(1, 2.0), audio(2)])
        .apply(GO)
        .apply(not_found(1));
    assert_eq!(running(&workspace), [2]);
    let cue = workspace.cue(CueId(1)).unwrap();
    assert_eq!(
        workspace.problem(cue),
        Some(Problem::LoadFailed("file not found"))
    );
}

#[test]
fn files_that_were_read_are_listed_for_another_look_unless_their_cues_run() {
    let workspace = workspace(vec![audio(1), audio(2), audio(3)])
        .apply(not_found(1))
        .apply(GO)
        .apply(GO);
    let listed: Vec<CueId> = workspace.to_recheck().map(|cue| cue.id).collect();
    assert_eq!(workspace.active().len(), 1, "the second GO fires cue 2");
    assert_eq!(listed, [CueId(1), CueId(3)]);
}
