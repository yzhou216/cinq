// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{super::command::effect::Effect, *};
use crate::back::{Identity, OutputEdit, OutputId, PatchEdit};

fn group_of(effect: Effect) -> Vec<Command> {
    let cue = CueId(1);
    let output = OutputId(1);
    match effect {
        Effect::Edit => vec![
            Command::Add {
                list: 0,
                kind: Kind::Audio,
                at: Place::End,
                count: 1,
            },
            Command::Paste {
                list: 0,
                cues: Vec::new(),
                at: Place::End,
                identity: Identity::Restored,
            },
            Command::Delete(Vec::new()),
            Command::Cut(Vec::new()),
            Command::Move { cue, by: 1 },
            Command::Indent(Vec::new()),
            Command::Outdent(Vec::new()),
            Command::Edit(cue, Edit::Name(String::new())),
            Command::Patch(PatchEdit::Add),
            Command::Restore(Vec::new(), Vec::new(), Vec::new()),
            Command::add_output(0, 1),
            Command::DeleteOutputs(Vec::new()),
            Command::CutOutputs(Vec::new()),
            Command::PasteOutputs {
                at: 0,
                outputs: Vec::new(),
                identity: Identity::Fresh,
                anchor: None,
            },
            Command::MoveOutput { output, by: 1 },
            Command::EditOutput(output, OutputEdit::Name(String::new())),
        ],
        Effect::Text => vec![
            Command::Undo,
            Command::Redo,
            Command::Collapse {
                cues: Vec::new(),
                collapsed: true,
            },
        ],
        Effect::Playback => vec![
            Command::Go { list: 0 },
            Command::Panic,
            Command::Pause(true),
            Command::Stop(cue),
            Command::Start(cue),
            Command::Hold(cue),
            Command::Resume(cue),
            Command::GoTo(cue),
            Command::Tick(0.0),
            Command::Standby { list: 0, cue: None },
            Command::ShowMode(true),
            Command::EndRun,
            Command::Heard {
                cue,
                run: 0,
                played: 0.0,
            },
            Command::Loaded {
                cue,
                file: String::new(),
                media: Media::Unloaded,
                seen: None,
            },
        ],
    }
}

#[test]
fn every_command_is_classified_by_what_it_does_to_the_show() {
    [Effect::Edit, Effect::Text, Effect::Playback]
        .into_iter()
        .for_each(|effect| {
            group_of(effect)
                .iter()
                .for_each(|command| assert_eq!(command.effect(), effect, "{command:?}"));
        });
}

#[test]
fn only_edits_are_forbidden_in_show_mode_and_only_playback_leaves_the_text() {
    let all = [Effect::Edit, Effect::Text, Effect::Playback].map(group_of);
    assert_eq!(all.iter().map(Vec::len).sum::<usize>(), 33);
    all[0].iter().for_each(|command| {
        assert!(command.edits() && command.changes_text(), "{command:?}");
    });
    all[1].iter().for_each(|command| {
        assert!(!command.edits() && command.changes_text(), "{command:?}");
    });
    all[2].iter().for_each(|command| {
        assert!(!command.edits() && !command.changes_text(), "{command:?}");
    });
}
