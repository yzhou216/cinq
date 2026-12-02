// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;

use iced::widget::text;

use super::{
    super::columns::states::{Look, lines, state},
    show, told, yellow,
};
use crate::{
    back::{
        Command, Cue, CueId, Edit, InstrumentId, Kind, OutputId, PatchEdit, Sends, Workspace, fresh,
    },
    front::view::{cue_table::layout::Layout, theme},
};

fn shown(workspace: &Workspace) -> (String, bool) {
    let list = &workspace.lists()[0];
    let cue = &list.cues[0];
    let (state, style) = state(workspace, cue, None, false);
    (state, yellow(style))
}

#[test]
fn a_cue_that_sends_to_no_output_left_reads_in_yellow_but_one_that_sends_somewhere_does_not() {
    let sends = [(OutputId(2), 0.0)].into();
    assert_eq!(shown(&show(Some(sends))), ("NO OUTPUT".to_owned(), true));
    // Somewhere, or with no sends named, reads as any other cue
    let both: Sends = [(OutputId(1), 0.0), (OutputId(2), 0.0)].into();
    assert_eq!(shown(&show(Some(both))).0, "");
    assert_eq!(shown(&show(None)).0, "");
}

/// Returns the lines of the State column of the only cue, which is standby
fn standby_lines(workspace: &Workspace) -> Vec<String> {
    let cue = &workspace.lists()[0].cues[0];
    told(lines(workspace, cue, Look::default().with_next(true)))
}

#[test]
fn a_standby_cue_reads_next_and_then_its_problem_if_it_has_one() {
    let workspace = show(None);
    let cue = &workspace.lists()[0].cues[0];
    assert_eq!(standby_lines(&workspace), ["NEXT"]);
    assert!(lines(&workspace, cue, Look::default()).is_empty());
    let stranded = show(Some([(OutputId(2), 0.0)].into()));
    assert_eq!(standby_lines(&stranded), ["NEXT", "NO OUTPUT"]);
    let unloaded = fresh(vec![Cue::new(CueId(1), "1", Kind::Audio, "Rain").build()]);
    assert_eq!(standby_lines(&unloaded), ["NEXT", "NO FILE"]);
}

#[test]
fn a_cue_that_a_panic_is_fading_reads_fading_in_the_color_of_a_running_cue() {
    let read = |workspace: &Workspace| state(workspace, &workspace.lists()[0].cues[0], None, false);
    let running = show(None)
        .apply(Command::Go { list: 0 })
        .apply(Command::Tick(1.0));
    assert!(read(&running).0.ends_with("left"));
    let panicked = running.apply(Command::Panic).apply(Command::Tick(0.1));
    let (text_of, style) = read(&panicked);
    let theme = theme::modus_vivendi();
    assert_eq!(text_of, "fading");
    assert_eq!(style(&theme).color, text::success(&theme).color);
}

#[test]
fn a_light_cue_that_sets_no_instrument_or_names_one_the_patch_lacks_reads_it_in_yellow() {
    let light = |levels: &[(u32, f32)]| {
        let lights = levels
            .iter()
            .map(|&(id, level)| (InstrumentId(id), level))
            .collect();
        let cue = Cue::new(CueId(1), "1", Kind::Light, "Light")
            .lights(lights)
            .build();
        fresh(vec![cue])
    };
    assert_eq!(shown(&light(&[])), ("NO LEVELS".to_owned(), true));
    assert_eq!(shown(&light(&[(99, 50.0)])), ("UNPATCHED".to_owned(), true));
}

#[test]
fn a_standby_cue_that_runs_keeps_next_above_its_state() {
    let running = show(None)
        .apply(Command::Go { list: 0 })
        .apply(Command::Tick(1.0));
    let lines = standby_lines(&running);
    assert_eq!((lines.len(), lines[0].as_str()), (2, "NEXT"));
    assert!(lines[1].ends_with("left"), "{lines:?}");
}

#[test]
fn a_view_checks_its_light_cues_against_the_patch_as_the_show_does() {
    let cues = (1..=5)
        .map(|id| Cue::new(CueId(id), id.to_string(), Kind::Light, "Light").build())
        .collect();
    // Seven instruments are added to an empty patch, and 2, 4, 5, and 6 removed
    let added = (0..7).fold(fresh(cues), |workspace, _| {
        workspace.apply(Command::Patch(PatchEdit::Add))
    });
    let patched = [2, 4, 5, 6].into_iter().fold(added, |workspace, id| {
        workspace.apply(Command::Patch(PatchEdit::Remove(InstrumentId(id))))
    });
    // Cue 2 sets no level, and the others name instruments both inside and outside the gaps
    let levels = [(1, 1), (3, 3), (3, 4), (4, 2), (4, 7), (5, 5)];
    let workspace = levels
        .into_iter()
        .fold(patched, |workspace, (cue, instrument)| {
            let edit = Edit::Light(InstrumentId(instrument), Some(50.0));
            workspace.apply(Command::Edit(CueId(cue), edit))
        });
    let list = &workspace.lists()[0];
    let layout = Layout::of(&workspace, list);
    assert_eq!(
        &layout.known().patched,
        &HashSet::from([InstrumentId(1), InstrumentId(3), InstrumentId(7)])
    );
    let in_view: Vec<String> = list
        .cues
        .iter()
        .map(|cue| {
            let look = Look::default().with_patched(&layout.known().patched);
            told(lines(&workspace, cue, look)).join(" ")
        })
        .collect();
    let in_show: Vec<String> = list
        .cues
        .iter()
        .map(|cue| told(lines(&workspace, cue, Look::default())).join(" "))
        .collect();
    assert_eq!(in_view, in_show);
    assert_eq!(
        in_view,
        ["", "NO LEVELS", "UNPATCHED", "UNPATCHED", "UNPATCHED"]
    );
    list.cues.iter().for_each(|cue| {
        assert_eq!(
            workspace.unlit(cue),
            workspace.unlit_with(cue, &layout.known().patched)
        );
    });
}
