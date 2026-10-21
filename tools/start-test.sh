#!/bin/sh
# Run a whole re-check test (see TESTING.md):
#   1. takes the "before" snapshot (and keeps recording every game save:
#      the game writes its files when the player quits it),
#   2. opens DOSBox with the game started as the last empire played, or
#      asks for the empire name the first time
#      (to play another empire: quit the game, type PLAY and its name),
#   3. when DOSBox is closed, takes the "after" snapshot and makes the zip,
#   4. opens the issue page and the folder holding the zip, ready to attach.
set -e
[ $# -eq 1 ] || { echo "usage: $0 ISSUE" >&2; exit 1; }
issue=$1
root=$(cd "$(dirname "$0")/.." && pwd)
"$root/re/dosbox/prepare.sh"
SNAPSHOT_FROM_START_TEST=1 "$root/tools/snapshot.sh" "$issue" before
echo "DOSBox is opening. When the test is over, quit the game and type 'exit'"
echo "(or close the DOSBox window)."
# DOORFILE.SR (written by SRDOOR, not committed) holds the player's own name:
# without it, PLAY asks for the name first.
start=SRE
if [ ! -f "$root/re/dosbox/game/DOORFILE.SR" ]; then start=PLAY; fi
"$root/re/dosbox/run.sh" -c "$start" > /dev/null 2>&1 || true
"$root/tools/snapshot.sh" "$issue" after

# Open the issue and the zip's folder when a desktop is available.
if [ -n "$DISPLAY$WAYLAND_DISPLAY" ] && command -v xdg-open > /dev/null; then
    case $issue in
    *[!0-9]*) ;;    # not an issue number (e.g. a trial run)
    *) xdg-open "https://github.com/formix/sre-re/issues/$issue" > /dev/null 2>&1 & ;;
    esac
    xdg-open "$root/re/samples" > /dev/null 2>&1 &
fi
