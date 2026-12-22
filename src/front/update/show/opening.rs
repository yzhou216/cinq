// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening a show, which puts it on screen along with the unsaved changes
//! kept for it

use std::path::{Path, PathBuf};

use iced::Task;

use super::{Keeping, Read, Show, chooser, named, open};
use crate::{
    back::{Command, Workspace},
    front::{App, History, Message, Notices, Problems, keymap::Action, notice::Notice},
};

impl App {
    /// Takes in what the keeper tells of keeping, if it does: why it failed,
    /// which replaces an older reason, or that it works again, which takes
    /// the reason back.  A failure also takes back the note that changes
    /// were kept, which it contradicts.
    pub(in crate::front::update) fn with_keep_problem(self, news: Option<Keeping>) -> Self {
        Self {
            notices: Notices {
                told: self
                    .notices
                    .told
                    .filter(|_| !matches!(news, Some(Keeping::Failed(_)))),
                ..self.notices
            },
            problems: Problems {
                keep: match news {
                    Some(Keeping::Failed(why)) => Some(why),
                    Some(Keeping::Mended) => None,
                    None => self.problems.keep,
                },
                ..self.problems
            },
            ..self
        }
    }

    pub(in crate::front::update) fn choose_show(&self) -> Task<Message> {
        let chooser = chooser(self.show.directory()).set_title("Open show");
        let reader = self.reader.clone();
        Task::future(chooser.pick_file())
            .and_then(move |chosen| open(Some(chosen.path().to_owned()), reader.clone()))
    }

    /// The show that was on screen keeps its own unsaved changes, which the
    /// keeper keeps as they happen.  A show opened again while it is on
    /// screen with unsaved changes brings back the changes on screen, since
    /// its kept file may still wait for the newest of them.  Show mode stays
    /// as it was, and locks the show opened once its kept changes are back.
    pub(in crate::front::update) fn opened(self, read: Read) -> Self {
        let name = read
            .file
            .as_deref()
            .map_or_else(|| "a new show".to_owned(), |file| named(file).into_owned());
        match workspace_of(read.text, &read.directory) {
            Ok(workspace) => {
                let saved = workspace.show(read.file.as_deref().and_then(Path::parent));
                let again = read.file == self.show.file;
                let kept = self.kept_changes(read.kept, &read.directory, again);
                // Show that goes keeps its unsaved changes, which opening it
                // again brings back, as starting cinq without a show does
                // for a new show
                let told = (self.show.unsaved() && !again).then(|| self.kept_note());
                let locked = self.workspace.show_mode();
                self.replaced_by(workspace, read.file)
                    .with_kept(kept, &name, &saved)
                    .send(Command::ShowMode(locked))
                    .starting(told)
            }
            Err(problem) => Self {
                problems: Problems {
                    file: Some(format!("Cannot open {name}: {problem}")),
                    open_failed: true,
                    ..self.problems
                },
                ..self
            },
        }
    }

    /// Returns the changes to bring back: those on screen when the show on
    /// screen is `again` opened with unsaved changes, and otherwise the
    /// `kept` text read from its kept file, if it reads as a show whose cue
    /// files go from `directory`
    fn kept_changes(
        &self,
        kept: Result<Option<String>, String>,
        directory: &Path,
        again: bool,
    ) -> Result<Option<Workspace>, String> {
        if self.show.unsaved() && again {
            Workspace::from_show(&self.workspace.show(self.show.directory()), directory).map(Some)
        } else {
            kept.and_then(|kept| {
                kept.map(|text| Workspace::from_show(&text, directory))
                    .transpose()
            })
        }
    }

    /// Puts `workspace`, read from `file`, on screen as a show of its own,
    /// with the problems of the files of the show that goes cleared
    fn replaced_by(self, workspace: Workspace, file: Option<PathBuf>) -> Self {
        let revision = workspace.revision();
        Self {
            workspace,
            show: Show {
                id: self.show.id.next(),
                file,
                saved: revision,
                revision,
                version: self.show.version + 1,
                written: 0,
            },
            problems: self.problems.without_files(),
            // Labels stand for the places of the show that goes
            typing: self.typing.with_hints(None),
            // Reading for the show that goes may never end, and holds back
            // the files of this one while it is out
            loading: false,
            rechecking: false,
            ..self
        }
    }

    /// Returns the note for the show that goes with unsaved changes: that
    /// they were kept, or the failure to keep them, which the sidebar drops
    /// with the opening and a note of keeping would deny
    fn kept_note(&self) -> Notice {
        self.problems.keep.as_deref().map_or_else(
            || {
                let kept = format!("Kept the unsaved changes to {}", self.show.name());
                let open = self
                    .config
                    .keymap
                    .hint(Action::Open, Action::Open.name())
                    .filter(|_| self.show.file.is_some());
                Notice::on_one_line(&kept).answered(open)
            },
            Notice::on_one_line,
        )
    }

    /// Brings back the kept changes only when they differ from the `saved`
    /// text of the show, or notes why they cannot be read
    fn with_kept(self, kept: Result<Option<Workspace>, String>, name: &str, saved: &str) -> Self {
        match kept {
            Ok(Some(kept)) if kept.show(self.show.directory()) != saved => {
                self.send(Command::Restore(
                    kept.lists().to_vec(),
                    kept.outputs().to_vec(),
                    kept.patch().to_vec(),
                ))
            }
            Ok(_) => self,
            Err(problem) => Self {
                problems: Problems {
                    file: Some(format!(
                        "Cannot bring back the unsaved changes to {name}: {problem}"
                    )),
                    ..self.problems
                },
                ..self
            },
        }
    }

    /// Shows the first cue of the show just opened, with `told` as the
    /// message
    fn starting(self, told: Option<Notice>) -> Self {
        let opened = Self {
            notices: self.notices.with_told(told),
            // Cue and output identities restart from one in each show
            history: History::default(),
            navigation: self.navigation.with_scroll(None).with_output(None),
            ..self
        }
        .switched_to(0)
        .without_search();
        // Outputs that stay in view select the first of the new show
        if opened.navigation.outputs_shown() {
            opened.showing_outputs()
        } else {
            opened
        }
    }
}

/// Reads the workspace of a show from its text, or an empty one when the
/// file does not exist yet
fn workspace_of(
    text: Result<Option<String>, String>,
    directory: &Path,
) -> Result<Workspace, String> {
    text.and_then(|text| match text {
        Some(text) => Workspace::from_show(&text, directory),
        None => Ok(Workspace::default().directory(directory)),
    })
}
