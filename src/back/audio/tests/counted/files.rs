// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use tempfile::TempDir;

use super::Decoders;

/// Directory of the files of a show, and the decoders that play them.  A
/// directory goes when it drops, so that a test holds it in a binding such
/// as `_files`, and never in `_`.
pub(in crate::back::audio::tests) struct Files {
    directory: TempDir,
    pub(in crate::back::audio::tests) decoders: Decoders,
}

impl Files {
    pub(in crate::back::audio::tests) fn new(directory: TempDir) -> Self {
        Self {
            directory,
            decoders: Decoders::default(),
        }
    }

    pub(in crate::back::audio::tests) fn path(&self) -> &Path {
        self.directory.path()
    }
}
