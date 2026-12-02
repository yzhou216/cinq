// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lines of the State column, with the colors that tell their urgency, and
//! what a collapsed group tells of the cues that it hides

mod hidden;
mod look;

use iced::{Theme, widget::text};

#[cfg(test)]
pub(in crate::front::view::cue_table) use hidden::hidden_problem;
pub(in crate::front::view::cue_table) use hidden::{counted, shown_lines};
pub(in crate::front::view::cue_table) use look::Look;

use crate::{
    back::{Active, Cue, Problem, Unlit, Workspace},
    front::view::{format, theme},
};

/// Line of the State column with the style of its color
pub(in crate::front::view::cue_table) type Line = (String, fn(&Theme) -> text::Style);

/// Returns the lines of the State column for a cue as its `look` describes
/// the row.  NEXT comes first, so that the mark stays where GO lands whatever
/// else the cue needs to say.  A cue whose outputs all are failing plays on,
/// in silence, which a last line of its own tells in yellow, so that it hides
/// neither the state of a cue that runs nor its time left.  A network cue
/// whose destination is unreached tells so in the same way, until a message
/// gets there.
pub(in crate::front::view::cue_table) fn lines(
    workspace: &Workspace,
    cue: &Cue,
    look: Look,
) -> Vec<Line> {
    let mark = look
        .next
        .then(|| ("NEXT".to_owned(), text::primary as fn(&Theme) -> _));
    let own = look.groups.map_or_else(
        || workspace.problem(cue),
        |groups| workspace.problem_in(groups, cue),
    );
    let unlit = look.patched.map_or_else(
        || workspace.unlit(cue),
        |patched| workspace.unlit_with(cue, patched),
    );
    let state = state_of(
        look.active_of(workspace, cue.id),
        workspace,
        cue,
        own,
        look.hidden,
        look.selected,
        unlit,
    );
    let sendable = own.is_none();
    let warning = |told: &str| (told.to_owned(), text::warning as fn(&Theme) -> _);
    let failed = (sendable && workspace.sends_to_failing(cue, look.failing))
        .then(|| warning("OUTPUT FAILED"));
    let unsent = (sendable && workspace.sends_to_failed(cue, look.unreached))
        .then(|| warning("SEND FAILED"));
    mark.into_iter()
        .chain((!state.0.is_empty()).then_some(state))
        .chain(failed)
        .chain(unsent)
        .collect()
}

/// Describes a cue in the State column, in the color of what it needs.  A
/// file that is still loading stops the cue from playing, but it needs
/// nothing but time.  The list of running cues tells more, such as where a
/// paused cue stopped.  A cue that a fade or Panic is fading reads fading,
/// since the time left of its phase says nothing of that.  A cue that sends
/// only to outputs that are gone, or a light cue that sets no instrument or
/// names one that the patch lacks, reads so in yellow, and GO does not skip
/// it.  Red turns lighter where the cue is `selected`, so that it stays
/// legible on the selected row.  A collapsed group reads the `hidden` problem
/// of a cue that it hides as that cue would, so that GO does not fire a broken
/// cue out of sight, but gives way to the state of the group while it runs.
/// The problem of the cue itself is `own`, which the row has worked out, and
/// the check of its light levels is `unlit`.
pub(in crate::front::view::cue_table) fn state_of(
    active: Option<&Active>,
    workspace: &Workspace,
    cue: &Cue,
    own: Option<Problem>,
    hidden: Option<Problem>,
    selected: bool,
    unlit: Option<Unlit>,
) -> Line {
    let problem = |problem: Problem| -> Line {
        let words = match problem {
            Problem::NotLoaded => return ("loading".to_owned(), text::default),
            Problem::NoFile => "NO FILE",
            Problem::NoTarget => "NO TARGET",
            Problem::WrongTarget | Problem::NotAudioOrVideo => "BAD TARGET",
            Problem::InTarget => "IN TARGET",
            Problem::NotLooping => "NO LOOP",
            Problem::NoDestination => "NO DESTINATION",
            Problem::BadPort => "BAD PORT",
            Problem::NoMessage | Problem::OpenQuote => "NO MESSAGE",
            Problem::LoadFailed(_)
            | Problem::EmptyClip
            | Problem::PastFile
            | Problem::EmptyLoop
            | Problem::ShortLoop => "BROKEN",
        };
        (words.to_owned(), theme::danger(selected))
    };
    match (own, active) {
        (Some(own), _) => problem(own),
        (None, Some(active)) if active.paused => ("paused".to_owned(), text::warning),
        // Fade leaves no room for the time left, which the fade cue tells
        (None, Some(active)) if active.fade.is_some() => ("fading".to_owned(), text::success),
        (None, Some(active)) => (format::phase(active), text::success),
        (None, None) => match hidden {
            Some(hidden) => problem(hidden),
            None if workspace.sends_nowhere(cue) => ("NO OUTPUT".to_owned(), text::warning),
            None => match unlit {
                Some(Unlit::Empty) => ("NO LEVELS".to_owned(), text::warning),
                Some(Unlit::Unpatched(_)) => ("UNPATCHED".to_owned(), text::warning),
                None => (String::new(), text::default),
            },
        },
    }
}

/// Describes a cue in the State column as [`state_of`] does, finding its own
/// problem with a scan of every cue
#[cfg(test)]
pub(in crate::front::view::cue_table) fn state(
    workspace: &Workspace,
    cue: &Cue,
    hidden: Option<Problem>,
    selected: bool,
) -> Line {
    state_of(
        workspace.active_of(cue.id),
        workspace,
        cue,
        workspace.problem(cue),
        hidden,
        selected,
        workspace.unlit(cue),
    )
}
