// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use super::{
    clip,
    movie::{movie, picture_number},
    patiently,
    player::shown,
    showing, showing_cues,
};
use crate::back::{
    Command, Cue, CueId, Kind, Shown, Video, Workspace, cue::widen, video::player::Player,
    workspace::tests::GO,
};

/// Syncs `video` with `workspace` until the newest picture of each cue in
/// `wanted` is the one numbered in `wanted`, and returns the workspace along
/// with the numbers of every picture that came, in order, each with its cue
fn until(
    video: &mut Video,
    workspace: Workspace,
    wanted: &[(CueId, usize)],
) -> (Workspace, Vec<(CueId, usize)>) {
    let (workspace, seen) = patiently((workspace, Vec::new()), |(workspace, seen)| {
        let (workspace, pictures) = video.sync(workspace);
        let seen = [
            seen,
            pictures
                .iter()
                .map(|(cue, picture)| (*cue, picture_number(&picture.pixels)))
                .collect(),
        ]
        .concat();
        let newest: HashMap<CueId, usize> = seen.iter().copied().collect();
        let done = wanted
            .iter()
            .all(|(cue, number)| newest.get(cue) == Some(number));
        ((workspace, seen), done)
    });
    (workspace, seen)
}

#[test]
fn restarted_video_hands_on_the_pictures_of_its_new_run_alone() {
    let (_directory, path) = movie(25, 5);
    let mut video = Video::default();
    let playing = showing(&path, Kind::Video).apply(GO);
    let (playing, _) = until(&mut video, playing, &[(CueId(1), 0)]);
    let (playing, _) = until(
        &mut video,
        playing.apply(Command::Tick(0.2)),
        &[(CueId(1), 6)],
    );
    let old = playing.active_of(CueId(1)).expect("the cue runs").run;
    let restarted = playing.apply(Command::Start(CueId(1)));
    assert_ne!(
        restarted.active_of(CueId(1)).map(|active| active.run),
        Some(old)
    );
    let (_, seen) = until(&mut video, restarted, &[(CueId(1), 0)]);
    assert!(seen.iter().all(|&(_, number)| number == 0), "{seen:?}");
}

#[test]
fn paused_video_holds_its_picture_and_goes_on_from_it_once_resumed() {
    let (_directory, path) = movie(25, 5);
    let mut video = Video::default();
    let playing = showing(&path, Kind::Video).apply(GO);
    let (playing, _) = until(
        &mut video,
        playing.apply(Command::Tick(0.2)),
        &[(CueId(1), 6)],
    );
    let paused = playing
        .apply(Command::Pause(true))
        .apply(Command::Tick(0.5));
    let (paused, pictures) = video.sync(paused);
    assert!(pictures.is_empty());
    assert_eq!(video.next_due(&paused), None);
    let resumed = paused
        .apply(Command::Pause(false))
        .apply(Command::Tick(0.1));
    let (_, seen) = until(&mut video, resumed, &[(CueId(1), 9)]);
    assert!(
        seen.iter().all(|&(_, number)| (7..=9).contains(&number)),
        "{seen:?}"
    );
}

#[test]
fn two_cues_of_one_file_each_follow_the_clock_of_their_own_run() {
    let (_directory, path) = movie(25, 5);
    let cue = |id: u32| {
        Cue::new(CueId(id), id.to_string(), Kind::Video, "Movie")
            .file("movie.mp4")
            .build()
    };
    let mut video = Video::default();
    let first = showing_cues(&path, vec![cue(1), cue(2)]).apply(GO);
    let (first, _) = until(
        &mut video,
        first.apply(Command::Tick(0.3)),
        &[(CueId(1), 9)],
    );
    let both = first.apply(GO);
    let (_, seen) = until(&mut video, both, &[(CueId(1), 9), (CueId(2), 0)]);
    let second: Vec<usize> = seen
        .iter()
        .filter(|(cue, _)| *cue == CueId(2))
        .map(|&(_, number)| number)
        .collect();
    assert_eq!(second, [0]);
}

#[test]
fn panic_fades_a_video_out_and_its_run_and_players_go_with_it() {
    let (_directory, path) = movie(25, 5);
    let mut video = Video::default();
    let playing = showing(&path, Kind::Video).apply(GO);
    let (playing, _) = until(&mut video, playing, &[(CueId(1), 0)]);
    let (fading, _) = video.sync(playing.apply(Command::Panic));
    assert_eq!(video.runs.len(), 1);
    let (gone, pictures) = video.sync(fading.apply(Command::Tick(1.5)));
    assert!(pictures.is_empty() && gone.active().is_empty());
    assert!(video.runs.is_empty() && video.ready.is_empty());
}

#[test]
fn panic_of_a_paused_video_ends_its_run_at_once() {
    let (_directory, path) = movie(25, 5);
    let mut video = Video::default();
    let playing = showing(&path, Kind::Video).apply(GO);
    let (playing, _) = until(&mut video, playing, &[(CueId(1), 0)]);
    let (gone, _) = video.sync(playing.apply(Command::Pause(true)).apply(Command::Panic));
    assert!(gone.active().is_empty());
    assert!(video.runs.is_empty());
}

#[test]
fn player_of_a_loop_that_fell_many_passes_behind_catches_up_to_the_pass_of_the_clock() {
    let (_directory, path) = movie(12, 4);
    // Three pictures make a pass of a tenth of a second
    let player = Player::start(path, Shown::Clip(clip(0.1, 0.2, true)));
    // Fifty-odd passes later, the clock is half way through the loop
    let (_, seen) = shown(player, 5.05, 4);
    assert!(
        seen.iter().all(|&number| (3..=5).contains(&number)),
        "{seen:?}"
    );
}

#[test]
fn clip_that_starts_on_a_picture_in_single_precision_starts_with_that_picture() {
    let (_directory, path) = movie(25, 5);
    let start = widen(0.7);
    let player = Player::start(path, Shown::Clip(clip(start, 0.8, false)));
    let (_, seen) = shown(player, 0.0, 21);
    assert_eq!(seen, [21]);
}
