// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures that may show soon, which the video output makes ready within
//! the seconds that `ready_ahead` sets, as the sound output does

use itertools::Itertools;

use super::{Player, Ready, Showing};
use crate::back::{Cue, Shown, Workspace, cue::widen, items::taken};

/// Most pictures made ready ahead at a time, apart from those that start at
/// the instant of GO, which all are.  The pictures of the runs that GO has
/// fired come first, since they show whatever the operator does next.
/// Eight keep ready every picture that a slide show of a slide every 1.5
/// seconds or slower starts within the default 10 seconds of `ready_ahead`,
/// and leave a faster one 8 pictures decoding ahead, 2 seconds of them at 4
/// slides a second.  They hold at most 63 MiB as pictures of 1920x1080, or
/// 380 MiB as video cues of that size, each of which holds up to six
/// pictures, four times as much at 3840x2160, and up to 16 decoder threads.
pub(super) const READY_PICTURES: usize = 8;

/// Returns the players of the pictures that may show within `ahead` seconds,
/// as [`soon`] tells, `ready` as far as they still decode what the cues now
/// show, and new ones for the rest
pub(super) fn made_ready(
    workspace: &Workspace,
    next: &[(&Cue, f64)],
    ahead: f64,
    ready: &mut Ready,
) -> Ready {
    soon(workspace, next, ahead)
        .into_iter()
        .filter_map(|(cue, shown)| {
            let showing = Showing::of(cue, workspace.path(cue)?, shown);
            let player = taken(ready, &cue.id, |made| made.matches(&showing))
                .unwrap_or_else(|| Player::start(showing.path.clone(), showing.shown));
            Some((cue.id, (showing, player)))
        })
        .collect()
}

/// Returns the pictures that may show within `ahead` seconds, each with its
/// cue, soonest first: those of the runs that GO has fired and that have yet
/// to show, and those of `next`, the cues that [`Workspace::ahead`] finds,
/// each counted from its delay and its pre-wait, as the sounds are.  A cue
/// that both offer counts once, at the sooner.  At most [`READY_PICTURES`]
/// are kept, those of the fired runs first, apart from those that start at
/// the instant of GO, which all are, so that a GO that is ready shows every
/// picture it starts at once, and the pictures that the next GO starts at
/// once keep none of the fired runs from being made ready.
fn soon<'a>(
    workspace: &'a Workspace,
    next: &[(&'a Cue, f64)],
    ahead: f64,
) -> Vec<(&'a Cue, Shown)> {
    let fired = workspace.active().iter().filter_map(|active| {
        let starts = active.starts_in();
        let shown = active
            .shown()
            .filter(|_| !active.shows_picture() && starts <= ahead)?;
        Some((workspace.cue(active.id)?, shown, starts, true))
    });
    let next = next.iter().filter_map(|&(cue, delay)| {
        let starts = delay + widen(cue.pre_wait.value());
        let shown = cue.shown().filter(|_| starts <= ahead)?;
        Some((cue, shown, starts, false))
    });
    fired
        .chain(next)
        .sorted_by(|(_, _, sooner, _), (_, _, later, _)| sooner.total_cmp(later))
        .unique_by(|(cue, _, _, _)| cue.id)
        // Stable, so that each kind stays soonest first
        .sorted_by_key(|&(_, _, _, fired)| !fired)
        .enumerate()
        .filter(|&(index, (_, _, starts, _))| index < READY_PICTURES || starts <= 0.0)
        .map(|(_, (cue, shown, _, _))| (cue, shown))
        .collect()
}
