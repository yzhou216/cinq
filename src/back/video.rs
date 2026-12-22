// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Video output, where the back end has side effects
//!
//! [`Video::sync`] runs after every change to the workspace, as
//! [`super::Audio::catch_up`] does.  Each run of a video or picture cue gets a
//! [`Player`] once its picture shows, and each sync hands on the newest
//! picture that the clock of the run has reached, so that the picture holds
//! still while the run is paused.  The sound follows the clock of the audio
//! device instead, from which the clock of the show drifts over a long
//! video, as cinq-show(5) tells.
//!
//! The pictures that may show within the seconds that `ready_ahead` sets,
//! of the runs that have yet to show and of what the next GO of each list
//! may start, are made ready ahead, as their sounds are, since decoding has
//! to start at the sync sample before the start of a clip, a few seconds
//! before it in many files, and a large picture file takes a moment to
//! decode.  [`ahead`] tells which, and how many at most.  The workspace
//! stays the only record of what should be seen, so a picture that cannot
//! play goes back to it as a file that cannot be played.
//!
//! Video files hold H.264 in MP4, which [`track`] reads and [`decoder`]
//! decodes with `rust_h264`.  Picture files hold PNG or JPEG, which [`still`]
//! decodes.

mod ahead;
mod decoder;
mod player;
mod showing;
mod still;
#[cfg(test)]
pub(super) mod tests;
mod track;

use std::collections::HashMap;

use itertools::{Either, Itertools};

use super::{
    Active, Command, Cue, CueId, Problem, Shown, Workspace, failure::unplayable, items::taken,
};
use ahead::made_ready;
pub use decoder::Picture;
use player::{Advanced, Player};
use showing::Showing;
pub(super) use still::probe as probe_still;
pub(super) use track::probe;

#[derive(Default)]
pub struct Video {
    runs: Runs,
    ready: Ready,
}

impl Video {
    /// Returns the workspace with the files whose picture cannot play, along
    /// with the pictures that have come due since the last sync, each with
    /// its cue.  A run whose picture starts to show takes the player that
    /// [`Video::make_ready`] made for it.
    pub fn sync(&mut self, workspace: Workspace) -> (Workspace, Vec<(CueId, Picture)>) {
        // Players whose run has ended stay behind and go at the end
        let mut ended = std::mem::take(&mut self.runs);
        let (runs, pictures, failures) = advanced_runs(&workspace, &mut ended, &mut self.ready);
        self.runs = runs;
        (
            failures.into_iter().fold(workspace, Workspace::apply),
            pictures,
        )
    }

    /// Makes ready the pictures that may show within `ahead` seconds, once
    /// the runs have taken theirs: those of the runs that have yet to show,
    /// and those of `next`, the cues that [`Workspace::ahead`] finds, which
    /// the next GO of each list may start
    pub fn make_ready(&mut self, workspace: &Workspace, next: &[(&Cue, f64)], ahead: f64) {
        // Players made ready that no run took and no cue still wants go
        let mut ready = std::mem::take(&mut self.ready);
        self.ready = made_ready(workspace, next, ahead, &mut ready);
    }

    /// Returns how many seconds of the show clock pass before the next
    /// picture of a video cue that plays and is not paused comes due, of
    /// the pictures that have arrived ahead of their time, so that the
    /// interface can wake to show it then
    pub fn next_due(&self, workspace: &Workspace) -> Option<f64> {
        self.runs
            .iter()
            .filter_map(|(&cue, (run, player))| {
                let active = workspace.active_of(cue).filter(|active| {
                    active.run == *run && !active.paused && active.shows_picture()
                })?;
                Some(player.next_due()? - active.played())
            })
            .min_by(f64::total_cmp)
    }
}

/// Returns the player of the run `active` of a video or picture cue that
/// shows `showing`, moved on to the clock of the run: `player`, the player
/// of the run or the one made ready for it, or else one that starts now.  A
/// player that decodes the clip before a devamp cue let it go on takes the
/// clip as `shown` has it now.
fn moved_on(
    showing: Option<Showing>,
    shown: Shown,
    active: &Active,
    player: Option<Player>,
) -> Advanced {
    let player = player
        .map(|player| player.released(shown))
        .or_else(|| showing.map(|showing| Player::start(showing.path, showing.shown)))
        .ok_or_else(|| Problem::NoFile.to_string())?;
    player.advanced(active.played())
}

/// Players of the runs, each with the serial number of its run
type Runs = HashMap<CueId, (u32, Player)>;

/// Players made ready ahead for the pictures that may show soon, each
/// with what it decodes, under its cue
type Ready = HashMap<CueId, (Showing, Player)>;

/// Returns the players of the runs whose picture shows, the pictures that
/// have come due, each with its cue, and the commands that fail the files
/// whose picture cannot play.  Each run takes its player from `ended`, or
/// else from `ready` where one is made for it.  A run that has yet to show
/// has none, and its picture is made ready ahead as the others are.
fn advanced_runs(
    workspace: &Workspace,
    ended: &mut Runs,
    ready: &mut Ready,
) -> (Runs, Vec<(CueId, Picture)>, Vec<Command>) {
    let ((runs, pictures), failures): ((Runs, Vec<_>), Vec<_>) = workspace
        .active()
        .iter()
        .filter(|active| active.shows_picture())
        .filter_map(|active| {
            let shown = active.shown()?;
            let cue = workspace.cue(active.id)?;
            let showing = workspace
                .path(cue)
                .map(|path| Showing::of(cue, path, shown));
            let player = taken(ended, &cue.id, |run| *run == active.run).or_else(|| {
                taken(ready, &cue.id, |made| {
                    showing
                        .as_ref()
                        .is_some_and(|showing| made.matches(showing))
                })
            });
            Some((cue, active.run, moved_on(showing, shown, active, player)))
        })
        .partition_map(|(cue, run, advanced)| match advanced {
            Ok((player, picture)) => Either::Left((
                (cue.id, (run, player)),
                picture.map(|picture| (cue.id, picture)),
            )),
            Err(reason) => Either::Right(unplayable(workspace, cue, reason)),
        });
    (runs, pictures.into_iter().flatten().collect(), failures)
}
