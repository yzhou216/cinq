// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use toml::Table;

use super::formatted;

/// Texts that an operator may save, which formatting may reshape but must
/// not change the meaning of
const TEXTS: [&str; 19] = [
    "\u{feff}keymap=\"vi\"\n",
    "\u{feff}# c\r\nkeymap=\"vi\"\r\n",
    "a = 1\n\u{feff}b = 2\n",
    "[keys]\ngo = { a = \"Space\", b = \"F5\", c = \"Enter\", d = \"Escape\", e = \"Tab\", f = \"x\" }\n",
    "[keys]\ngo = [\n  # Space bar\n  \"Space\", # main\n  \"F5\",\n  # last\n]\n",
    "note = \"\"\"\nline  \n\tindented\n\"\"\"\nraw = '''\nkept   \n'''\n",
    "# Zażółć gęślą jaźń\nkeymap = \"vi\" # 日本語 comment\naudio_device = \"alsa:x\" # \u{1f3a7}\n",
    "[ keymaps . booth ]\nfrom = \"vi\"\n[keymaps.\"odd key\"]\nfrom   =   \"vi\"\n",
    "keymaps.booth.from = \"vi\"\nkeymaps.booth.go = [\"Space\",\"F5\"]\n",
    "a = 1\r\nb = \"\"\"\nx\ny\"\"\"\nc = 3\n",
    "a = 0xDEAD_BEEF\nb = 1e3\nc = +inf\nd = 1979-05-27T07:32:00Z\ne = 1_000\n",
    "[[cues]]\nname = \"a\"\n\n\n\n\n[[cues]]\nname = \"b\"\n",
    "x = { a = 1,\n  b = 2, }\ny = [ ]\nz = { }\n",
    "ключ = \"значение\"\n\"quoted key\" = 1\n'literal key' = 2\n",
    "# only a comment",
    "",
    "keys = { go = [\"Space\", \"F5\"], next = [\"j\", \"ArrowDown\"], prev = [\"k\", \"ArrowUp\"], cut = [] }\n",
    "next = [\"Control+n\",\"Control+j\",\"ArrowDown\",\"j\",\"PageDown\",\"Control+f\",\"Control+d\",\"End\"]\n",
    "a = \"tab\\there\"\t# trailing tab\nb=\t2\n",
];

#[test]
fn formatting_keeps_what_the_file_says_and_settles_in_one_pass() {
    let table = |text: &str| toml::from_str::<Table>(text).ok();
    let faults: Vec<String> = TEXTS
        .iter()
        .filter_map(|text| {
            let before = table(text)?;
            let after = formatted(text)?;
            let said = if table(&after).as_ref() != Some(&before) {
                Some("changes what the file says")
            } else if formatted(&after).is_some() {
                Some("is not settled by one pass, so each save would rewrite the file")
            } else {
                None
            };
            said.map(|said| format!("{text:?} -> {after:?} {said}"))
        })
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
}
