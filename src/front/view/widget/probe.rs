// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rig that hands events to a widget as iced does, for the tests of the widgets
//! that decide which keys act
//!
//! It draws on a renderer without a window and keeps the tree of the widget
//! between events, so that a widget keeps its state from one event to the
//! next.  A [`Probe`] stands for a field that the tests set the behavior of.

mod field;
mod rig;

pub(super) use field::{Probe, key_press};
pub(in crate::front::view) use rig::{Rig, Run, renderer};
