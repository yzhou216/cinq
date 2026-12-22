// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Messages that the update applies: the operator's intent, which the view
//! and the keys send, and the reports of the clock, of the configuration
//! file's watch, and of the work done on threads of its own

mod direction;
mod field;
mod line;
pub(super) mod reasons;
mod report;
mod rows;
mod scrolling;
mod side;
mod site;
mod spot;
mod tab;
mod variants;

pub use direction::Direction;
pub use field::{Caret, Focus, Setting};
pub use line::LineKey;
pub use report::Report;
pub use scrolling::{Fold, Height, Page};
pub use side::Side;
pub use site::{Act, Site};
pub use spot::Spot;
pub use tab::Tab;
pub use variants::Message;
