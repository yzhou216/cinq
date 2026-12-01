// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which sound of which run a thread opens

use crate::back::{CueId, audio::patch::Key};

/// Sound of a run on a device, which a thread opens
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Slot {
    cue: CueId,
    run: u32,
    device: Key,
}

impl Slot {
    pub(super) fn new(cue: CueId, run: u32, device: &Key) -> Self {
        Self {
            cue,
            run,
            device: device.clone(),
        }
    }
}
