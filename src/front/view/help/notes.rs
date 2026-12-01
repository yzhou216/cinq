// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text around the table: title, first steps, links, and the notice

use std::{ffi::OsString, path::Path};

use iced::{
    Element,
    widget::{
        column, rich_text, span, text,
        text::{IntoFragment, Span},
    },
};

use super::{
    super::{SPACING, button, hinted, theme},
    texts::{counts, first_steps, operators},
};
use crate::front::{App, Message, config::Source, keymap::Keymap};

const KEY_VALUES: &str = "https://www.w3.org/TR/uievents-key/";

const LICENSES: &str = "https://www.gnu.org/licenses/";

/// Notice of the license of cinq, as the README gives it, whose last
/// paragraph goes on with a link to [`LICENSES`]
const NOTICE: [&str; 3] = [
    "cinq is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or any later version.",
    "This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more details.",
    "You should have received a copy of the GNU General Public License along with this program.  If not, see ",
];

/// Returns the title of the page, what to press first, and the link to the
/// tutorial, above the table
pub(super) fn top(keymap: &Keymap) -> Element<'_, Message> {
    let tutorial = paragraph(
        "The ",
        link("tutorial", ()),
        " shows step by step how to run a show and how to make one.",
        |()| Message::OpenTutorial,
    );
    column![
        text(format!("Keys of the {} keymap", keymap.name())).size(24),
        text(first_steps(keymap)),
        tutorial,
    ]
    .spacing(SPACING)
    .into()
}

/// Returns the notes below the table, from the counts to the notice of the
/// license and the button that closes the page
pub(super) fn bottom(app: &App) -> Element<'_, Message> {
    let keymap = &app.config.keymap;
    let key_values = paragraph(
        "The manual page cinq(5) describes config.toml, where keys go by their W3C UI Events key values, listed at ",
        link(KEY_VALUES, OsString::from(KEY_VALUES)),
        ", apart from the space bar, which is Space.",
        Message::OpenLink,
    );
    column![text(counts(keymap))]
        .extend(operators(keymap).map(|operators| Element::from(text(operators))))
        .push(text("Actions that this keymap binds to no key are left out of the table, and cinq(5) lists them all."))
        .extend(keymap.has_sequences().then(|| text("The keys of a sequence are typed one after another with no Space between them, since Space is GO.").into()))
        .push(text("The keys of GO and Panic act at once, even halfway through another command."))
        .push(source(&app.config.source))
        .push(key_values)
        .extend(notice())
        .push(button("Close").on_press(Message::CloseHelp))
        .spacing(SPACING)
        .into()
}

/// Returns the words before and after the link to the configuration file, and
/// the file, or none where there is no file to link
pub(super) fn source_words(source: &Source) -> Option<(&'static str, &Path, &'static str)> {
    match source {
        Source::File(file) => Some(("These keys come from ", file, ", and change as it does.")),
        Source::Missing(file) => Some((
            "These are the default keys, which a file at ",
            file,
            " can change.  Following the link creates it.",
        )),
        Source::NoDirectory => None,
    }
}

fn source(source: &Source) -> Element<'_, Message> {
    let Some((before, file, after)) = source_words(source) else {
        return text("These are the default keys.").into();
    };
    paragraph(
        before,
        link(file.display().to_string(), file.to_path_buf()),
        after,
        Message::EditConfig,
    )
}

fn notice<'a>() -> [Element<'a, Message>; 3] {
    let [free, warranty, copy] = NOTICE;
    let licenses = link(LICENSES, OsString::from(LICENSES));
    [
        text(free).into(),
        text(warranty).into(),
        paragraph(copy, licenses, ".", Message::OpenLink),
    ]
}

fn paragraph<'a, Link: Clone + 'static>(
    before: &'a str,
    link: Span<'a, Link>,
    after: &'a str,
    open: impl Fn(Link) -> Message + 'a,
) -> Element<'a, Message> {
    let hint = link.link.clone().map(&open);
    let text = rich_text([span(before), link, span(after)]).on_link_click(open);
    match hint {
        Some(message) => hinted(text, message),
        None => text.into(),
    }
}

fn link<'a, Link>(label: impl IntoFragment<'a>, target: Link) -> Span<'a, Link> {
    span(label).link(target).color(theme::LINK).underline(true)
}
