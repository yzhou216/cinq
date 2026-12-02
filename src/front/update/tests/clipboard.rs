// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod basic;
mod elsewhere;
mod instruments;
mod limits;
mod targets;
mod undoing;

use super::{operators::rows, *};
use crate::{
    back::{Command, Cue, InstrumentId, Kind, OutputEdit, OutputId, Sends},
    front::update::editing::Clipboard,
};
