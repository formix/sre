#!/bin/sh
# Save the SRE game state for a re-check test (see TESTING.md).
#
#   tools/snapshot.sh ISSUE before   start the test: saves the game data and
#                                    forgets any earlier run of this issue
#   tools/snapshot.sh ISSUE after    after each step: saves the game data and
#                                    the DOSBox screenshots taken since the
#                                    previous snapshot; run it once per step
#
# Everything goes to re/samples/issue<ISSUE>/ (before/, after-1/, after-2/,
# ... each with its screenshots/) and is zipped into re/samples/issue<ISSUE>.zip,
# the one file to attach to the issue.
#
# GAME_DIR (default re/dosbox/game) and CAPTURE_DIR (default re/dosbox/capture,
# where Ctrl+F5 saves screenshots when DOSBox is started with re/dosbox/run.sh)
# can be overridden in the environment.
set -e
[ $# -eq 2 ] || { echo "usage: $0 ISSUE before|after" >&2; exit 1; }
issue=$1; stage=$2
root=$(cd "$(dirname "$0")/.." && pwd)
game=${GAME_DIR:-$root/re/dosbox/game}
capture=${CAPTURE_DIR:-$root/re/dosbox/capture}
dir=$root/re/samples/issue$issue
marker=$dir/.last-snapshot

save_data() {
    mkdir -p "$1"
    cp "$game"/DATA/*.II "$1"/
    if [ -d "$game/NEWS" ]; then cp -r "$game/NEWS" "$1"/; fi
}

case $stage in
before)
    rm -rf "$dir" "$dir.zip"
    save_data "$dir/before"
    ;;
after)
    [ -f "$marker" ] || { echo "run '$0 $issue before' first" >&2; exit 1; }
    n=1
    while [ -d "$dir/after-$n" ]; do n=$((n + 1)); done
    save_data "$dir/after-$n"
    shots=0
    if [ -d "$capture" ]; then
        for f in $(find "$capture" -maxdepth 1 -type f -newer "$marker" | sort); do
            mkdir -p "$dir/after-$n/screenshots"
            cp -p "$f" "$dir/after-$n/screenshots/"
            shots=$((shots + 1))
        done
    fi
    echo "step after-$n: $shots screenshot(s)"
    ;;
*)
    echo "usage: $0 ISSUE before|after" >&2; exit 1 ;;
esac

touch "$marker"
(cd "$root/re/samples" && rm -f "issue$issue.zip" &&
    zip -qr "issue$issue.zip" "issue$issue" -x "issue$issue/.last-snapshot")
echo "saved $dir; attach re/samples/issue$issue.zip to the issue"
