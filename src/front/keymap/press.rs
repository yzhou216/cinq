// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Key presses, named as the W3C UI Events specification names keys
//!
//! A key is written as its value in the specification's list of key values,
//! <https://www.w3.org/TR/uievents-key/>: a key that types a character as
//! that character, as in `j`, `G`, or `?`, and any other key by name, as in
//! `Enter`, `Escape`, or `ArrowDown`.  The space bar, whose key value is the
//! space it types, is written `Space`, as the specification's code values
//! name it.  Control, Alt, and Shift go before a key, joined to it by `+`,
//! as in `Control+d` or `Shift+Tab`, and Shift on a letter makes the
//! capital that it types.

mod notation;

use iced::keyboard::{self, Key, Modifiers};
use itertools::Itertools;
use keyboard_types::NamedKey;

pub use notation::{sequence, shown, written};

/// Keys that the specification lists as modifier keys, which change the
/// keys pressed with them rather than act alone.  Hyper and Super are
/// among them, although the specification keeps them only as legacy
/// names, since iced still reports Hyper and a file may name either.
#[expect(deprecated)]
const MODIFIERS: [NamedKey; 14] = [
    NamedKey::Alt,
    NamedKey::AltGraph,
    NamedKey::CapsLock,
    NamedKey::Control,
    NamedKey::Fn,
    NamedKey::FnLock,
    NamedKey::Meta,
    NamedKey::NumLock,
    NamedKey::ScrollLock,
    NamedKey::Shift,
    NamedKey::Symbol,
    NamedKey::SymbolLock,
    NamedKey::Hyper,
    NamedKey::Super,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Press {
    key: Name,
    ctrl: bool,
    alt: bool,
    /// Shift, which only named keys and the space bar record, since for a
    /// key that types any other character it has already chosen the
    /// character
    shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Name {
    Char(char),
    Named(NamedKey),
}

impl Press {
    /// Reads a key press as iced reports it, with Shift applied to the
    /// key.  Keys held with the logo key belong to the system, and
    /// modifier keys pressed alone, like keys that the specification does
    /// not name, are left alone.
    pub fn from_key(key: &Key, modifiers: Modifiers) -> Option<Self> {
        if modifiers.logo() {
            return None;
        }
        let (key, shift) = match key {
            Key::Character(text) => (
                Name::Char(chord_letter(text.chars().exactly_one().ok()?, modifiers)),
                false,
            ),
            // iced names its keys after the specification, and the space bar
            // as the configuration file does, so the name of each variant is
            // the name of its key.  Its `Super` is the legacy name of Meta,
            // which `MODIFIERS` holds as well.
            Key::Named(named) => match Name::read(&format!("{named:?}"))? {
                Name::Named(named) if MODIFIERS.contains(&named) => return None,
                key => (key, modifiers.shift()),
            },
            Key::Unidentified => return None,
        };
        Some(Self {
            key,
            ctrl: modifiers.control(),
            alt: modifiers.alt(),
            shift,
        })
    }

    /// Returns whether Control or Alt is held, with which a character key
    /// types nothing
    pub(super) fn holds_control_or_alt(self) -> bool {
        self.ctrl || self.alt
    }

    /// Returns the character that the key types, held with no modifier, which
    /// the labels of hint mode are typed with
    pub fn letter(self) -> Option<char> {
        match self.key {
            Name::Char(c) if self.is_bare() => Some(c),
            _ => None,
        }
    }

    pub fn is_bare(self) -> bool {
        self == self.bare()
    }

    /// Returns whether a text field takes the key for typing: a character or
    /// the space bar, unless Control or Alt is held
    pub(super) fn types_in_text(self) -> bool {
        matches!(self.key, Name::Char(_)) && !self.holds_control_or_alt()
    }

    /// Returns whether the key types a character other than the space
    fn types_character(self) -> bool {
        matches!(self, Self { key: Name::Char(c), ctrl: false, alt: false, shift: false } if c != ' ')
    }

    pub(super) fn bare(self) -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            ..self
        }
    }

    /// Returns the value of a digit pressed alone, which counts the keys
    /// after it
    pub(super) fn digit(self) -> Option<usize> {
        match self.key {
            Name::Char(c) if !self.ctrl && !self.alt => c.to_digit(10).map(|digit| digit as usize),
            _ => None,
        }
    }
}

/// Returns the character of a key, with the case of a letter held with
/// Control or Alt left to Shift alone, since Caps Lock makes the capital that
/// the system reports for `Control+s`, which would read as `Control+S`
fn chord_letter(c: char, modifiers: Modifiers) -> char {
    let held = modifiers.control() || modifiers.alt();
    match (held, modifiers.shift()) {
        (true, true) => c.to_ascii_uppercase(),
        (true, false) => c.to_ascii_lowercase(),
        (false, _) => c,
    }
}

/// Key pressed, with the [`Press`] that the key bindings know it by
pub struct KeyPress<'a> {
    pub key: &'a Key,
    pub press: Option<Press>,
    pub repeat: bool,
}

impl<'a> KeyPress<'a> {
    /// Unpacks a key press from a keyboard event, with Shift applied to
    /// the key, and returns nothing for any other keyboard event
    pub fn of(event: &'a keyboard::Event) -> Option<Self> {
        let keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            repeat,
            ..
        } = event
        else {
            return None;
        };
        // Alt makes another character of a letter on Darwin, where Option+j
        // types `∆`, which no binding names, so that the key itself stands.
        // Control with Alt is left alone, since Windows reports AltGr so,
        // which is how a layout types its own letters.
        let named = match (key, modified_key) {
            (Key::Character(plain), Key::Character(typed))
                if modifiers.alt()
                    && !modifiers.control()
                    && plain.is_ascii()
                    && !typed.is_ascii() =>
            {
                key
            }
            _ => modified_key,
        };
        Some(Self {
            key,
            press: Press::from_key(named, *modifiers),
            repeat: *repeat,
        })
    }
}
