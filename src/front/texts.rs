// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fixed texts of the status bar, which the update words its notices with as
//! well as the view

pub const NO_MATCH: &str = "No cue matches";

const NO_OUTPUT_MATCH: &str = "No output matches";

/// Returns what the search line and the status bar tell when no row matches,
/// for the rows that show
pub fn no_match(outputs: bool) -> &'static str {
    if outputs { NO_OUTPUT_MATCH } else { NO_MATCH }
}

/// Line between the parts of the status bar, and between a message and the
/// hint of the key that answers it
pub const LINE: &str = " | ";
