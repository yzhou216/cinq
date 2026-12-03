// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod adding;
mod chain_waits;
mod collapsed_editing;
mod collapsed_model;
mod collapsed_saved;
mod collapsing;
mod controls;
mod cues;
mod cut_targets;
mod devamp_cues;
mod devamping;
mod edges;
mod editing;
mod effects;
mod fades;
mod files;
mod fixtures;
mod going;
mod group_control;
mod grouping;
mod groups_adding;
mod groups_deleting;
mod groups_moving;
mod groups_pasting;
mod groups_playing;
mod groups_timing;
mod history;
mod holding;
mod invariants;
mod levels;
mod light;
mod loop_progress;
mod network;
mod output_pasting;
mod outputs;
mod pasting;
mod picture;
mod playback;
mod reached_cost;
mod reached_equivalence;
mod regrouping;
mod releases;
mod remote;
mod revision;
mod roundtrip;
mod sequences;
mod show;
mod show_files;
mod show_keys;
mod starting;
mod stopping;
mod sweeps;
mod video;

use std::path::Path;

pub(in crate::back) use crate::testing::{GO, start_cue};
pub(in crate::back) use controls::devamp_cue;
use controls::{fade_under, goto_cue, pause_cue, stop_cue};
pub(in crate::back) use cues::*;
pub(in crate::back) use fixtures::*;

use super::{Workspace, running::active::effect::PANIC_FADE};
use crate::{
    back::{
        Advance, Command, Cue, CueId, CueList, Edit, Identity, Kind, Media, Phase, Place, Problem,
        SILENCE,
    },
    testing::{
        audio, control, fade_out, fresh, group, ids, loaded, memo, silent, sound, targets, video,
    },
};
