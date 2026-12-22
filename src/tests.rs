// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{self, Write};

use super::{listed, words};
use crate::back::ListedDevice;

/// Output that fails with `kind` at every write
struct Failing(io::ErrorKind);

impl Write for Failing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(self.0.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn device(id: &str, name: &str) -> ListedDevice {
    ListedDevice {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}

fn devices() -> Result<Vec<ListedDevice>, String> {
    Ok(vec![device("alsa:a", "Card A")])
}

#[test]
fn iced_errors_are_told_in_words_of_cinq_with_their_reasons() {
    let executor = iced::Error::ExecutorCreationFailed(io::Error::other("no threads"));
    let window = iced::Error::WindowCreationFailed("no display".into());
    let graphics =
        iced::Error::GraphicsCreationFailed(iced::advanced::graphics::Error::VersionNotSupported);
    assert_eq!(words(executor), "cannot start the executor: no threads");
    assert_eq!(words(window), "cannot create the window: no display");
    assert_eq!(
        words(graphics),
        "cannot create the graphics context: the requested backend version is not supported"
    );
}

#[test]
fn devices_are_listed_one_to_a_line_with_a_tab_between_id_and_name() {
    let mut output = Vec::new();
    assert_eq!(listed(devices(), &mut output), Ok(()));
    assert_eq!(output, b"alsa:a\tCard A\n");
}

#[test]
fn reader_that_closes_the_pipe_early_is_no_failure() {
    let mut output = Failing(io::ErrorKind::BrokenPipe);
    assert_eq!(listed(devices(), &mut output), Ok(()));
}

#[test]
fn other_write_failures_and_listing_failures_are_reported() {
    let mut full = Failing(io::ErrorKind::StorageFull);
    assert_eq!(
        listed(devices(), &mut full),
        Err(io::Error::from(io::ErrorKind::StorageFull).to_string())
    );
    let mut output = Vec::new();
    assert_eq!(
        listed(Err("no host".into()), &mut output),
        Err("no host".to_string())
    );
    assert!(output.is_empty());
}

#[test]
fn devices_with_odd_names_stay_one_line_of_two_fields() {
    let odd = Ok(vec![
        device("alsa:a", "Card A\nSecond line"),
        device("alsa:b", "Card\tB"),
    ]);
    let mut output = Vec::new();
    assert_eq!(listed(odd, &mut output), Ok(()));
    let output = String::from_utf8(output).expect("text");
    let broken: Vec<&str> = output
        .lines()
        .filter(|line| line.matches('\t').count() != 1)
        .collect();
    assert!(broken.is_empty(), "{broken:?} in {output:?}");
}

#[test]
fn odd_characters_of_a_device_name_print_as_escapes() {
    let mut output = Vec::new();
    let odd = Ok(vec![device("alsa:a", "A\tB\nC\r\\")]);
    assert_eq!(listed(odd, &mut output), Ok(()));
    assert_eq!(output, b"alsa:a\tA\\tB\\nC\\r\\\\\n");
}
