// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::{LIMIT, read};

/// Returns the header of a moov box that declares `size` bytes, where zero
/// stands for a box that claims no bytes and runs to the end of the file
fn header(size: u32) -> Vec<u8> {
    [&size.to_be_bytes()[..], b"moov"].concat()
}

#[test]
fn a_moov_box_past_the_limit_reads_as_missing() {
    let length = LIMIT + 1024;
    // Only the header exists, so that reading the declared body would
    // return early instead of allocating, which makes a missing check
    // show as a movie and not as an exhausted machine
    let declared = header(u32::try_from(LIMIT + 9).expect("the limit fits in a box size"));
    assert!(read(&mut Cursor::new(declared), length).is_none());
}

#[test]
fn a_moov_box_that_runs_to_the_end_of_a_large_file_reads_as_missing() {
    assert!(read(&mut Cursor::new(header(0)), LIMIT + 9).is_none());
}

#[test]
fn a_small_moov_box_reads() {
    assert!(read(&mut Cursor::new(header(8)), 8).is_some());
}
