// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::buffer::{Buffer, CAP};

fn written(buffer: Buffer) -> String {
    String::from_utf8_lossy(&buffer.written()).into_owned()
}

/// Returns the line that tells how many bytes were dropped
fn notice(dropped: usize) -> String {
    let (bytes, were) = if dropped == 1 {
        ("byte", "was")
    } else {
        ("bytes", "were")
    };
    format!("cinq: {dropped} {bytes} of output written while the problems showed {were} dropped")
}

/// Returns the notice line of a buffer that dropped bytes, and what it kept
fn noticed(buffer: Buffer) -> (String, String) {
    let out = written(buffer);
    let (notice, kept) = out.split_once('\n').expect("a notice line comes first");
    (notice.to_owned(), kept.to_owned())
}

#[test]
fn bytes_come_out_in_the_order_they_were_held_and_nothing_held_as_nothing() {
    let buffer = Buffer::new()
        .pushed(b"first\n")
        .pushed(b"")
        .pushed(b"second\n");
    assert_eq!(written(buffer), "first\nsecond\n");
    assert_eq!(written(Buffer::new()), "");
}

#[test]
fn buffer_keeps_the_newest_bytes_and_counts_the_dropped() {
    let old = vec![b'a'; CAP - 2];
    let (line, kept) = noticed(Buffer::new().pushed(&old).pushed(b"bcdef"));
    assert_eq!(line, notice(3));
    assert_eq!(kept.len(), CAP);
    assert!(
        kept.starts_with('a') && kept.ends_with("abcdef"),
        "{kept:?}"
    );
}

#[test]
fn a_single_dropped_byte_is_told_in_the_singular() {
    let (line, _) = noticed(Buffer::new().pushed(&vec![b'a'; CAP + 1]));
    assert_eq!(
        line,
        "cinq: 1 byte of output written while the problems showed was dropped"
    );
}

#[test]
fn buffer_filled_to_its_cap_drops_nothing() {
    let buffer = Buffer::new().pushed(&vec![b'a'; CAP]);
    assert_eq!(written(buffer).len(), CAP);
}

#[test]
fn bytes_that_alone_exceed_the_cap_keep_their_end() {
    let big = [vec![b'a'; 10], vec![b'b'; CAP]].concat();
    let (line, kept) = noticed(Buffer::new().pushed(b"older").pushed(&big));
    assert_eq!(line, notice(5 + 10));
    assert_eq!(kept, "b".repeat(CAP));
}

#[test]
fn dropped_bytes_add_up_over_many_pushes() {
    let buffer = (0..4).fold(Buffer::new(), |buffer, _| {
        buffer.pushed(&vec![b'x'; CAP / 2])
    });
    assert_eq!(written(buffer).lines().next(), Some(notice(CAP).as_str()));
}

/// Tests that run in a process of their own, since they point the
/// descriptors of standard output and error at a pipe
#[cfg(unix)]
mod redirect;

/// Tests of the thread that writes to standard error, with a sink of their
/// own in its place
mod writing;

/// Tests that run in a process of their own, since they end the program
mod ending;
