#!/bin/sh
# Opens the tab of home in the ph that it is run in: an agent at the left and home at the right. If it is there already, goes to it.
# HOME_COMMAND is the agent's command (else the shell of ph), PH_BIN the ph and E2D_BIN the engine.
here=$(cd "$(dirname "$0")" && pwd)
ph=${PH_BIN:-ph}
e2d=${E2D_BIN:-$here/../../tmp/target/release/e2d}
[ -x "$e2d" ] || e2d=$(command -v e2d) || { echo "open.sh: no e2d: build it with make, or name it in E2D_BIN" >&2; exit 1; }
panes=$("$ph" ls --json) || exit 1
has() { printf %s "$panes" | grep -Eq "\"pane\": ?\"$1\""; }

if ! has home; then
  # Who closed only the agent gets a new one beside what is still there.
  has home-view && beside="--right home-view"
  if [ -n "$HOME_COMMAND" ]; then "$ph" new -n home $beside -- sh -c "$HOME_COMMAND"; else "$ph" new -n home $beside; fi >/dev/null || exit 1
  # It came at the right of home, and the agent stands at the left.
  [ -z "$beside" ] || "$ph" swap-pane home --back >/dev/null
fi
has home-view || "$ph" new -n home-view --right home -- "$e2d" "$here/home.js" >/dev/null || exit 1
"$ph" focus home >/dev/null
