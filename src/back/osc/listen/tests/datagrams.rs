// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    super::{Heard, MESSAGES, Remote, commands},
    LOOPBACK,
};
use crate::back::osc::{self, tests::bundle};

#[test]
fn commands_of_a_datagram_come_in_order_without_releases_and_unknown_addresses() {
    let from = LOOPBACK.into();
    let message = |text: &str| osc::packet(text).unwrap();
    let go = message("/go");
    assert_eq!(commands(&go, from), [Heard::Command(from, Remote::Go)]);
    assert_eq!(commands(&message("/go 0"), from), []);
    assert_eq!(
        commands(&message("/lights/on"), from),
        [Heard::Ignored(format!(
            "OSC from {from}: unknown address \"/lights/on\""
        ))]
    );
    assert_eq!(
        commands(b"not OSC", from),
        [Heard::Ignored(format!(
            "OSC from {from}: not an OSC packet"
        ))]
    );
    assert_eq!(
        commands(&bundle(&[&go, &message("/panic")]), from),
        [
            Heard::Command(from, Remote::Go),
            Heard::Command(from, Remote::Panic)
        ]
    );
}

#[test]
fn bundle_gives_the_commands_of_its_first_messages_only() {
    let go = osc::packet("/go").unwrap();
    let bundle = bundle(&vec![go.as_slice(); MESSAGES + 10]);
    let heard = vec![Heard::Command(LOOPBACK.into(), Remote::Go); MESSAGES]
        .into_iter()
        .chain([Heard::Ignored(format!(
            "OSC from {LOOPBACK}: more than {MESSAGES} messages, the rest dropped"
        ))])
        .collect::<Vec<_>>();
    assert_eq!(commands(&bundle, LOOPBACK.into()), heard);
}

#[test]
fn release_of_a_button_that_sends_a_wide_zero_gives_no_command() {
    let from = LOOPBACK.into();
    let wide = |tags: &[u8; 4], number: [u8; 8]| [&b"/go\0"[..], tags, &number].concat();
    assert_eq!(commands(&wide(b",h\0\0", 0_i64.to_be_bytes()), from), []);
    assert_eq!(commands(&wide(b",d\0\0", 0_f64.to_be_bytes()), from), []);
    let pressed = commands(&wide(b",d\0\0", 1_f64.to_be_bytes()), from);
    assert_eq!(pressed, [Heard::Command(from, Remote::Go)]);
}

#[test]
fn unknown_address_is_cut_at_sixty_four_characters_and_escaped_in_its_note() {
    let from = LOOPBACK.into();
    let note = |datagram: &[u8]| match commands(datagram, from).as_slice() {
        [Heard::Ignored(line)] => line.clone(),
        other => panic!("one note, not {other:?}"),
    };
    let long = format!("/{}", "a".repeat(100));
    assert_eq!(
        note(&osc::packet(&long).unwrap()),
        format!("OSC from {from}: unknown address {:?}", &long[..64])
    );
    // Escape that would recolor or clear a terminal reads as text
    let escape = [b"/\x1b[2J\0\0\0".as_slice(), b",\0\0\0"].concat();
    assert_eq!(
        note(&escape),
        format!("OSC from {from}: unknown address {:?}", "/\u{1b}[2J")
    );
}

#[test]
fn datagram_that_panics_is_heard_as_nothing_and_the_next_is_heard() {
    assert!(super::super::heard(|| panic!("odd datagram")).is_empty());
    assert_eq!(super::super::heard(|| vec![Heard::Listening]).len(), 1);
}

#[test]
fn bundle_with_an_unreadable_element_still_gives_the_commands_beside_it() {
    let from = LOOPBACK.into();
    let go = osc::packet("/go").unwrap();
    // Type tag that cinq does not know, whose argument cannot be sized
    let odd = b"/x\0\0,Z\0\0".as_slice();
    assert!(matches!(
        commands(&bundle(&[&go, odd]), from).first(),
        Some(Heard::Command(_, Remote::Go))
    ));
}

#[test]
fn unreadable_element_is_noted_as_that_part_and_not_as_the_packet() {
    let from = LOOPBACK.into();
    let go = osc::packet("/go").unwrap();
    let odd = b"/x\0\0,Z\0\0".as_slice();
    assert_eq!(
        commands(&bundle(&[odd, &go]), from),
        [
            Heard::Ignored(format!(
                "OSC from {from}: part of the packet that is not OSC, ignored"
            )),
            Heard::Command(from, Remote::Go)
        ]
    );
}
