// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Labels that hint mode has given out, and the letters typed of them

#[cfg(test)]
mod testing;

use iced::Rectangle;

use crate::front::message::Site;

/// Labels that hint mode has given out, each with its place, and the letters
/// typed so far
#[derive(Debug, Default, Clone)]
pub(in crate::front) struct Hints {
    places: Vec<(String, Site)>,
    typed: String,
}

impl Hints {
    /// Returns the hints that give each place of `places` the label beside
    /// it, with no letter typed
    pub(in crate::front) fn of(places: Vec<(String, Site)>) -> Self {
        Self {
            places,
            typed: String::new(),
        }
    }

    /// Returns the hints with `typed` as the letters typed so far
    pub(in crate::front) fn with_typed(self, typed: String) -> Self {
        Self { typed, ..self }
    }

    /// Returns the letters typed so far, which the status bar shows
    pub(in crate::front) fn typed(&self) -> &str {
        &self.typed
    }

    /// Returns the place whose whole label is `label`
    pub(in crate::front) fn place(&self, label: &str) -> Option<&Site> {
        self.places
            .iter()
            .find(|(given, _)| given == label)
            .map(|(_, place)| place)
    }

    /// Returns whether any label begins with `typed`
    pub(in crate::front) fn begun(&self, typed: &str) -> bool {
        self.places
            .iter()
            .any(|(label, _)| label.starts_with(typed))
    }

    /// Returns the letters still to type of each label that begins with
    /// those typed, with the part of the window that its place shows in
    pub(in crate::front) fn shown(&self) -> impl Iterator<Item = (&str, Rectangle)> {
        self.places.iter().filter_map(|(label, place)| {
            Some((label.strip_prefix(self.typed.as_str())?, place.shown))
        })
    }
}
