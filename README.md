<!--
SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# cinq (CINQ Is Not QLab)

Minimal cue-based show controller, the
[free](https://www.fsf.org/about/what-is-free-software) alternative to QLab

## Features

- **Built not to stall.**  The sounds of the next GO are opened and decoded
  ahead of time, and loading, saving, and keeping unsaved changes all run in
  the background, so a slow disk does not hold up GO or Panic.
- **Your work survives.**  Unsaved changes are kept as you make them, through
  closing the window, a signal, or a crash, and come back as one change that
  undo takes back.  Undo covers every edit, and nothing ever asks before
  acting.
- **Keyboard first.**  The vi keymap, and keymaps of your own, rebindable in a
  file that reloads as you save it (see [cinq(5)](man/cinq.5.scd)), and a hint
  mode on `f` that labels each place to click with a few letters.  GO and
  Panic act from anywhere, even halfway through another key sequence, apart
  from Space while a text field has the keyboard.
- **Audio cues** in WAV, FLAC, Ogg Vorbis, MP3, or AAC in M4A, with start and
  end times, seamless loops of the whole clip or a section of it, and levels
  that change while they play.
- **Video cues** in H.264, in MP4, M4V, or QuickTime files, with their sound,
  which cinq plays itself, decoding the picture with rust_h264, rather than
  handing the file to another player, and **picture cues** in PNG or JPEG, which
  hold until something stops them.
  Both show on a stage window that each GO of one makes fullscreen.
  A fade that stops a picture or a video, and Panic, fade it out along with
  its sound, to black or to the picture that shows on under it.
- **Light cues** that fade dimmers over Art-Net and sACN, each instrument
  keeping its level until a later light cue names it.
- **Network cues** that send OSC over TCP or UDP, such as to fire the cues
  of a lighting console, and a listener for OSC over UDP, with the addresses
  of QLab, so that a tablet or a console can fire cues.
- **Fade, start, stop, pause, devamp, GoTo, group, wait, and memo cues**,
  chained by auto-continue and auto-follow, with pre-waits and post-waits.  A
  devamp cue lets a looping sound or video leave its loop and play on to its
  end, and a group cue fires the cues that it holds all at once.
- **Panic** fades everything out in a second, and a second Panic stops at
  once.
- **Show mode** locks editing during a performance.
- **Several cue lists**, **outputs** that name the channels of audio devices,
  including ASIO and JACK devices, and a warnings list that says why any cue
  or output cannot play.
- **Clipboard and search.**  Cut, copy, and paste cues and outputs, between
  shows as well, and search the rows of the list as in Vim.  cinq(5) lists the
  keys.
- **Readable show files** in TOML, which `cinq SHOW` opens, easy to diff and
  keep under version control.

## Building

### Requirements

#### General

- Cargo with Rust 1.92 or later
- [scdoc](https://git.sr.ht/~sircmpwn/scdoc), for the manual pages that a
  build lays out, as below

#### GNU/Linux and the BSDs

- pkg-config
- ALSA
- JACK, on GNU/Linux alone, for a build with its default features
- Wayland
- libxkbcommon
- D-Bus
- XDG desktop portal with a file chooser

#### Windows, with the feature `asio`

- libclang, for bindgen
- The ASIO SDK of Steinberg, which `CPAL_ASIO_DIR` names, under the GPL
  version 3, one of its two licenses

### Installing

`cargo install cinq` builds cinq from crates.io and installs its program
alone, in the `bin` directory of Cargo, which needs no scdoc.

A build lays out what cinq installs besides its program in the directory
that `CINQ_SHARE_DIR` names, which is `target/share` in the repository, as
the share directory of a prefix holds it: the manual pages, completions for
bash, zsh, fish, and Nushell, and the desktop entry with its icon and the
type of show files, which GNU/Linux and the BSDs use.  The Nix package
installs it all.  Elsewhere, after `cargo build --release`, copy
`target/release/cinq` into the `bin` directory of the prefix, which is often
`/usr`, and what `target/share` holds into its `share` directory, then run
`update-mime-database` with its `share/mime` directory.

Builds for Darwin also lay out the app bundle, `cinq.app`, in
`target/Applications`, with its `Contents/MacOS` left empty for the program.

Each Nix package of cinq goes by the name of the system that it runs on,
which names the native build too, as `.#x86_64-linux` does on x86_64
GNU/Linux.  On GNU/Linux, `nix build` cross-builds it for the other systems
as well: `.#x86_64-linux`, `.#aarch64-linux`, and `.#riscv64-linux` for
GNU/Linux, `.#x86_64-freebsd` and `.#aarch64-freebsd` for FreeBSD,
`.#aarch64-darwin` for Apple silicon, and `.#x86_64-windows` and
`.#aarch64-windows`, which build `cinq.exe`, for Windows.  There `.#deb`,
`.#rpm`, and `.#archlinux` build packages for other distributions, with the
tutorial and its demo.  They need a glibc as new as that of Nixpkgs.

On GNU/Linux and on Apple silicon, `.#darwin-pkg` builds an installer
package for Darwin on Apple silicon.  It puts `cinq.app` in `/Applications`
and the `cinq` command, the manual pages, the completions, and the tutorial
with its demo in `/usr/local`.  The package is unsigned, so Darwin opens a
copy that a browser downloaded only after Open Anyway in the Privacy &
Security settings, while `sudo installer -pkg` installs it from a terminal.

The tutorial that these packages hold takes its screenshots in sway, which
runs on GNU/Linux alone, so other systems build it on a GNU/Linux builder,
such as the virtual machine of `nix.linux-builder` in nix-darwin.

## Development

`nix develop`, or direnv through `.envrc`, gives a shell with what a build
needs, scdoc among it, and clippy, rust-analyzer, reuse, and a rustfmt that
applies the unstable settings of `rustfmt.toml`.  `nix flake check` runs what
the Native builds workflow checks: the package build with its tests, clippy
and rustdoc with warnings denied, REUSE, the formatting of every file, and, on
GNU/Linux, the tutorial.  `nix fmt` formats the files as that check expects.

`CINQ_SHARE_DIR= cargo build` builds cinq without the share directory, and so
without scdoc.

The `cargo fmt` of rustup's stable toolchain ignores `imports_granularity` in
`rustfmt.toml`, an unstable setting, with a warning, so imports that it leaves
alone can still fail the formatting check.  The `cargo fmt` of the dev shell
and `nix fmt` apply it.

## Configuration

See [cinq(5)](man/cinq.5.scd).

## Show files

See [cinq-show(5)](man/cinq-show.5.scd).

## License

cinq is free software: you can redistribute it and/or modify it under the terms
of the GNU General Public License as published by the Free Software Foundation,
either version 3 of the License, or any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>.
