#!/bin/sh
# Save the SRE game state for a test: tools/snapshot.sh ISSUE before|after [GAME_DIR]
# Writes re/samples/issue<ISSUE>-<before|after>/ and a .zip of it to attach to the issue.
set -e
[ $# -ge 2 ] || { echo "usage: $0 ISSUE before|after [GAME_DIR]" >&2; exit 1; }
issue=$1; stage=$2
root=$(cd "$(dirname "$0")/.." && pwd)
game=${3:-$root/re/dosbox/game}
out=$root/re/samples/issue$issue-$stage
rm -rf "$out"; mkdir -p "$out"
cp "$game"/DATA/*.II "$out"/
[ -d "$game/NEWS" ] && cp -r "$game/NEWS" "$out"/
(cd "$root/re/samples" && rm -f "issue$issue-$stage.zip" && zip -qr "issue$issue-$stage.zip" "issue$issue-$stage")
echo "saved $out and $out.zip"
