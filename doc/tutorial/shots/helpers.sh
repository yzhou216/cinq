# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

# Keys go one wtype call each, which waits before typing, since sway drops
# keys sent right after wtype uploads its keymap.  Each character of the
# argument is one key, as wtype joins several arguments with spaces, and a
# space is GO.
keys() { wtype -s 300 "$@"; }
main() { swaymsg -q "[title=\"^$1 - cinq\$\"] focus"; }
shot() { grim -o "${2:-HEADLESS-1}" "$out/$1.png"; }
# cinq's configuration directory goes by the path that the help page shows,
# named as the examples of cinq(5) name the user.  It need not exist, since
# cinq then runs without a config.toml.  Once the window is up, the files of
# the show have a few seconds to load.  Without a show, cinq opens a new one,
# which goes by untitled.
launch() {
  (cd "$show" && XDG_CONFIG_HOME=/home/alice/.config exec "$cinq" "$@" >> "$out/cinq.log" 2>&1) &
  pid=$!
  for _ in $(seq 300); do
    main "${1:-untitled}" 2> /dev/null && break
    sleep 0.1
  done
  sleep 4
  main "${1:-untitled}"
  # Settle first, so that the redraw of an earlier batch is not a change
  sleep 1
}
quit() {
  kill "$pid"
  wait "$pid" 2> /dev/null || true
  pid=''
  # Settle first, so that the redraw of an earlier batch is not a change
  sleep 1
}
# Sends a batch that must change the inspector, which fills the lower part
# of the window and holds no timer, since sway or wtype sometimes drops a
# whole batch.  The image is first given time to settle after earlier keys.
# The batch goes again once if the region has not changed within five
# seconds, and the build fails if it still has not.
region="0,690 1280x200"
look() { grim -t ppm -g "$region" - | cksum; }
change() {
  before=$(look)
  for _ in $(seq 20); do
    sleep 0.25
    now=$(look)
    [ "$now" = "$before" ] && break
    before=$now
  done
  for _ in 1 2; do
    keys "$@"
    for _ in $(seq 20); do
      sleep 0.25
      [ "$(look)" != "$before" ] && return 0
    done
    echo "shots.sh: keys $* changed nothing, sending again" >&2
  done
  echo "shots.sh: keys $* changed nothing twice" >&2
  exit 1
}
