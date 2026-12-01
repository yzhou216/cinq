#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

# Takes the screenshots of the tutorial in a headless sway session of its
# own, with two 4:3 outputs: the main window fills the first, the stage
# window the second, and neither has a border, so that each shot holds one
# whole window and nothing of the platform around it.  Sound goes to a
# PulseAudio null sink, which plays it in real time, so that cues run at
# their real pace.
#
# Usage: shots.sh CINQ SHOW OUT, with sway, swaymsg, grim, wtype,
# pulseaudio, and pactl on PATH, ALSA_PLUGIN_DIR naming the directory of
# the pulse plugin of ALSA, CINQ the program, SHOW the directory of
# storm.cinq.toml and its files, and OUT the directory for the shots and
# the logs of the session.
set -euo pipefail

cinq=$(readlink -f "$1")
show=$(readlink -f "$2")
out=$(mkdir -p "$3" && readlink -f "$3")
size=1280x960 scale=2
work=$(mktemp -d)
pid='' sway=''

export HOME=$work/home XDG_RUNTIME_DIR=$work/run
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
export ICED_BACKEND=tiny-skia
unset WAYLAND_DISPLAY DISPLAY SWAYSOCK DBUS_SESSION_BUS_ADDRESS PULSE_SERVER
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME
mkdir -p "$HOME"
mkdir -m 700 "$XDG_RUNTIME_DIR"

here=$(dirname "$(readlink -f "$0")")

. "$here/shots/session.sh"
. "$here/shots/helpers.sh"

# Show as it opens, with cue 1 on standby and selected, then the first GO,
# after which the preshow music plays and the selection follows standby to
# cue 3
launch storm.cinq.toml
shot window
keys -k space
sleep 2
shot playing

# Trimmed sound on the Time & Loops tab, and a fade on the Levels tab
keys jjjj
change gt
sleep 1
shot time
keys k
change gt
sleep 1
shot levels
change 1gt

# Sequence of the fade cue on standby, five seconds after its GO
keys gg
keys jj
sleep 1
keys -k space
sleep 5
shot running

# Box of the keys that can follow g, then the help page
keys g
sleep 1
shot keys
keys g
keys '?'
sleep 1
shot help
keys q
keys -k Escape
sleep 1
keys -k Escape
sleep 2

# Title card on the stage, and the main window while it shows
keys l
sleep 1
keys -k space
sleep 3
shot stage HEADLESS-2
shot showing
quit

# New show of the reader's own, with one audio cue added, which has no file
# yet
launch
keys o
sleep 1
shot added

# Same show once the cue plays the rain and the show has an output for each
# speaker, then the rain sent to the left one alone.  S and Tab select the
# text of a field, so that typing replaces it.
keys S
keys rain
keys -k Tab
keys sounds/rain.flac
keys -k Return
sleep 1
keys l
# Adds an output below the selected one, named $1, on the channels $2
output() {
  sleep 1
  keys o
  keys S
  keys "$1"
  keys -k Tab
  keys -k Tab
  keys "$2"
  keys -k Return
}
output Left 1
output Right 2
sleep 1
shot outputs
keys h
change gt
change gt
# Tab goes first to the fields of the inspector, which on this tab are the
# level, the send to Main, and the send to Left
for _ in 1 2 3; do keys -k Tab; done
keys 0
keys -M shift -k Tab -m shift
keys -k BackSpace
keys -k Return
sleep 1
shot sends
quit

# Light show once cues 1 and 2 have run and the fade of cue 2 is over:
# the Levels tab of cue 2, the patch, and the Basics tab of the network cue
launch lights.cinq.toml
keys -k space
sleep 1
keys -k space
sleep 4
keys k
change gt
change gt
sleep 1
shot light
change gt
sleep 1
shot patch
change 1gt
keys jjjj
sleep 1
shot network
quit
