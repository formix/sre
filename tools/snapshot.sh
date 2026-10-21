#!/bin/sh
# Record a re-check test (see TESTING.md). The tester only runs:
#
#   tools/snapshot.sh ISSUE before   before starting: saves the game data, then
#                                    keeps watching it in the background and
#                                    saves a copy each time the game writes it
#                                    (EMPIRE, GALAXY, PIRATE and SYSTEM.II are
#                                    only written when the player quits the
#                                    game: docs/game/turn.md)
#   tools/snapshot.sh ISSUE after    when the test is over (the game may still
#                                    be open): stops watching, saves the final
#                                    data and the DOSBox screenshots taken
#                                    since "before", and makes the zip
#
# Result: re/samples/issue<ISSUE>/ with before/, save-01/, save-02/, ...
# (one per game save, each with a TIME file), after/ and screenshots/
# (modification times kept), zipped into re/samples/issue<ISSUE>.zip, the one
# file to attach to the issue. Running "before" again restarts the test;
# running "after" again redoes the final snapshot.
#
# Consistency: the game's writes are buffered (Borland runtime, then DOSBox's
# stdio), so a file is only complete on disk once it is closed. A copy is
# therefore taken only when DOSBox has no game data file open (checked in
# /proc). Each copy is then verified with tools/ii_decode.py (signature
# chain SYSTEM -> GALAXY -> EMPIRE/PIRATE) and gets a CHECK file: "ok" or
# "FAIL" (an inconsistent copy, to be ignored in the analysis).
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
pidfile=$dir/.watcher.pid
data_real=$(cd "$game/DATA" && pwd -P)

save_data() {
    mkdir -p "$1"
    cp -p "$game"/DATA/*.II "$1"/
    if [ -d "$game/NEWS" ]; then cp -rp "$game/NEWS" "$1"/; fi
    date '+%Y-%m-%d %H:%M:%S' > "$1/TIME"
}

# True when a running DOSBox has one of the game data files open.
data_open() {
    for p in $(pgrep -x dosbox 2>/dev/null); do
        if ls -l "/proc/$p/fd" 2>/dev/null | grep -qiF "$data_real/"; then
            return 0
        fi
    done
    return 1
}

# Verify a copy's signature chain; writes CHECK (ok / FAIL / unchecked).
check_copy() {
    if command -v python3 > /dev/null; then
        tmp=$(mktemp -d)
        if python3 -I "$root/tools/ii_decode.py" "$1" "$tmp" > "$1/CHECK.log" 2>&1
        then echo ok > "$1/CHECK"; else echo FAIL > "$1/CHECK"; fi
        rm -rf "$tmp"
    else
        echo unchecked > "$1/CHECK"
    fi
}

# Fingerprint of the game data: changes whenever the game writes a file.
data_sig() {
    ls -l --time-style=+%s.%N "$game"/DATA/*.II 2>/dev/null | cksum
}

stop_watcher() {
    if [ -f "$pidfile" ]; then
        kill "$(cat "$pidfile")" 2>/dev/null || true
        rm -f "$pidfile"
    fi
}

watch_saves() {
    last=$(data_sig); n=0; end=$(( $(date +%s) + 6 * 3600 ))   # gives up after 6 h
    while [ "$(date +%s)" -lt "$end" ]; do
        sleep 2
        sig=$(data_sig)
        [ "$sig" != "$last" ] || continue
        # wait until the game has finished writing: no change for 3 s and
        # no data file left open by DOSBox (so its buffers are flushed)
        while sleep 3; do
            now=$(data_sig)
            if [ "$now" = "$sig" ] && ! data_open; then break; fi
            sig=$now
        done
        n=$((n + 1))
        save_data "$dir/$(printf 'save-%02d' "$n")"
        last=$sig
    done
}

case $stage in
before)
    stop_watcher
    rm -rf "$dir" "$dir.zip"
    save_data "$dir/before"
    watch_saves > /dev/null 2>&1 &
    echo $! > "$pidfile"
    echo "test $issue started (Ctrl+F5 on every screen with messages)"
    if [ -z "$SNAPSHOT_FROM_START_TEST" ]; then
        echo "when the test is over, run: tools/snapshot.sh $issue after"
    fi
    ;;
after)
    [ -d "$dir/before" ] || { echo "run '$0 $issue before' first" >&2; exit 1; }
    stop_watcher
    rm -rf "$dir/after" "$dir/screenshots"
    if data_open; then
        echo "the game still has its data files open; waiting up to 30 s..."
        i=0
        while data_open && [ $i -lt 10 ]; do sleep 3; i=$((i + 1)); done
    fi
    still_open=no
    if data_open; then still_open=yes; fi
    save_data "$dir/after"
    shots=0
    if [ -d "$capture" ]; then
        for f in $(find "$capture" -maxdepth 1 -type f -newer "$dir/before/TIME" | sort); do
            mkdir -p "$dir/screenshots"
            cp -p "$f" "$dir/screenshots/"
            shots=$((shots + 1))
        done
    fi
    bad=0
    for d in "$dir"/before "$dir"/save-* "$dir"/after; do
        [ -d "$d" ] || continue
        [ -f "$d/CHECK" ] || check_copy "$d"
        if [ "$(cat "$d/CHECK")" = FAIL ]; then bad=$((bad + 1)); fi
    done
    saves=$(find "$dir" -maxdepth 1 -name 'save-*' | wc -l)
    (cd "$root/re/samples" && rm -f "issue$issue.zip" &&
        zip -qr "issue$issue.zip" "issue$issue" -x "issue$issue/.*")
    echo "test $issue recorded: $saves game save(s), $shots screenshot(s)"
    if [ "$still_open" = yes ] || [ "$(cat "$dir/after/CHECK")" = FAIL ]; then
        echo "WARNING: the final snapshot may be incomplete (the game still had"
        echo "its files open). Leave SRE to the DOS prompt, then run again:"
        echo "    tools/snapshot.sh $issue after"
    fi
    if [ "$bad" -gt 0 ]; then
        echo "note: $bad copy/copies failed the consistency check (marked FAIL);"
        echo "nothing to do, they are ignored in the analysis."
    fi
    echo "attach re/samples/issue$issue.zip to the issue"
    ;;
*)
    echo "usage: $0 ISSUE before|after" >&2; exit 1 ;;
esac
