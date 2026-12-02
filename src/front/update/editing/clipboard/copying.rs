// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Copying and cutting cues into the clipboard

use std::collections::BTreeSet;

use super::{Clipboard, Clipped, instruments::names_of};
use crate::{
    back::{Command, Cue},
    front::{App, Notices, format},
};

impl App {
    /// Copies the selected row and the rows below it, as many as `count`
    /// holds, in place of what the clipboard held, each group with the cues
    /// that it holds, as a closed fold is yanked whole.  Copying changes no
    /// show, so that show mode leaves it, as Vim yanks in a read-only buffer.
    pub(in crate::front::update) fn with_copied(self, count: usize) -> Self {
        self.clipped(count, "Copied", false)
    }

    /// Fills the clipboard as [`App::with_copied`] does, and tells what went
    /// there, by the `verb` that the status bar starts with, and whether a
    /// `cut` takes the cues out of the show
    fn clipped(self, count: usize, verb: &str, cut: bool) -> Self {
        let Some(first) = self.selected_row() else {
            return self;
        };
        let list = self.current();
        let groups = list.groups();
        // A group takes the cues that it holds along, once even where the
        // count reaches them as well
        let rows: BTreeSet<usize> = self
            .shown_cues_from(first, count)
            .into_iter()
            .flat_map(|row| groups.extent(row))
            .collect();
        let cues: Vec<Cue> = rows
            .into_iter()
            .map(|row| self.workspace.copied(&list.cues[row]))
            .collect();
        let clipped = Clipped {
            told: format::clipped(verb, &cues),
            cut,
            silent: false,
        };
        Self {
            clipboard: Clipboard {
                show: self.show.id(),
                cues,
                output_names: self
                    .workspace
                    .outputs()
                    .iter()
                    .map(|output| (output.id, output.name.clone()))
                    .collect(),
                instrument_names: names_of(self.workspace.patch()),
                ..self.clipboard
            },
            notices: self.notices.with_clipped(Some(clipped)),
            ..self
        }
    }

    /// Cuts as [`App::with_copied`] copies, and deletes the cues copied.
    /// Show mode locks it as it does editing, so that it copies nothing
    /// either.
    pub(in crate::front::update) fn cut(self, count: usize) -> Self {
        if !self.editable() {
            return self;
        }
        let app = self
            .clipped(count, "Cut", true)
            .taking_away(count, Command::Cut);
        Self {
            notices: Notices {
                clipped: app.notices.clipped.map(|clipped| Clipped {
                    told: format::stopping(
                        clipped.told,
                        app.clipboard.cues.len(),
                        app.notices.stopped.len(),
                    ),
                    ..clipped
                }),
                ..app.notices
            },
            ..app
        }
    }
}
