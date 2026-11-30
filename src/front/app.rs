// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! State that the interface keeps of its own, apart from the show, and what
//! it reads of the selection and the cue list

use std::time::Instant;

use iced::window;

use super::{
    config::Config,
    update::{Clipboard, History, Measures, Reader, Show, Stage},
};
use crate::back::{CueId, CueList, Kind, Workspace};

mod devices;
mod keyboard;
mod navigation;
mod notices;
mod problems;
mod typing;

pub(super) use devices::Devices;
pub(super) use keyboard::{Held, Keyboard};
pub(super) use navigation::Navigation;
pub(super) use notices::Notices;
pub(super) use problems::Problems;
pub(super) use typing::Typing;

#[derive(Default)]
pub(super) struct App {
    pub(super) workspace: Workspace,
    /// Main window, once it has been asked for, whose closing quits cinq
    pub(super) main: Option<window::Id>,
    pub(super) stage: Stage,
    /// Windows that are minimized, which iced does not draw
    pub(super) minimized: Vec<window::Id>,
    pub(super) show: Show,
    /// What has gone wrong, which the sidebar warns of
    pub(super) problems: Problems,
    /// What the latest action told, which the status bar shows
    pub(super) notices: Notices,
    /// Way to read the unsaved changes kept for shows, if the platform has
    /// a directory to keep them in
    pub(super) reader: Option<Reader>,
    /// Audio devices, and the interval of the checks for news of them
    pub(super) devices: Devices,
    /// What the latest measures of the cue list and the help page found
    pub(super) measures: Measures,
    /// Cue list on screen, the selected cue, and the other places that the
    /// interface looks at
    pub(super) navigation: Navigation,
    /// Places that jumps have left, for going back to them
    pub(super) history: History,
    pub(super) clipboard: Clipboard,
    /// Kind of cue that Add cue creates
    pub(super) new_kind: Kind,
    /// Time of the last clock tick, or `None` while the clock is stopped
    pub(super) last_tick: Option<Instant>,
    pub(super) config: Config,
    /// What the operator has typed that no action has used yet, and the
    /// modes that take the keys
    pub(super) typing: Typing,
    /// Whether the files of audio, video, and picture cues are being loaded
    pub(super) loading: bool,
    /// Whether the files that could not be played are being read again
    pub(super) rechecking: bool,
    /// Whether a file chooser for a cue is open, so that the key repeats of a
    /// held Enter ask for no second one
    pub(super) choosing: bool,
}

impl App {
    pub(super) fn current(&self) -> &CueList {
        self.navigation.current(&self.workspace)
    }

    pub(super) fn selected_here(&self) -> Option<CueId> {
        self.navigation.selected_here(&self.workspace)
    }

    /// Returns the place of the selected cue among all the cues of the list
    pub(super) fn selected_index(&self) -> Option<usize> {
        self.navigation.selected_index(&self.workspace)
    }

    /// Returns the row that shows the selected cue, counted from zero among
    /// the rows that the table shows, which is the row of the collapsed group
    /// that holds the cue where one does
    pub(super) fn selected_row(&self) -> Option<usize> {
        self.navigation.selected_row(&self.workspace)
    }

    /// Returns the state with the navigation that `change` makes of the one
    /// it has, which a test uses to set up where the interface looks
    #[cfg(test)]
    pub(super) fn navigating(self, change: impl FnOnce(Navigation) -> Navigation) -> Self {
        Self {
            navigation: change(self.navigation),
            ..self
        }
    }

    /// Returns the state with the typing that `change` makes of the one it
    /// has, which a test uses to set up what the operator has typed
    #[cfg(test)]
    pub(super) fn typing_changed(self, change: impl FnOnce(Typing) -> Typing) -> Self {
        Self {
            typing: change(self.typing),
            ..self
        }
    }

    pub(super) fn editable(&self) -> bool {
        !self.workspace.show_mode()
    }

    pub(super) fn running(&self) -> bool {
        self.workspace.active().iter().any(|active| !active.paused)
    }

    pub(super) fn moving_pictures(&self) -> bool {
        self.workspace
            .active()
            .iter()
            .any(|active| active.shows_video() && !active.paused)
    }
}
