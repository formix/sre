#!/bin/sh
# Start DOSBox on the game with re/dosbox/dosbox.conf, from any directory.
# Extra arguments are passed to dosbox. To reset the galaxy (Y2K bug, see
# docs/original-bugs.md) run: faketime '1999-01-14' re/dosbox/run.sh
# Personal overrides (window size, ...) go in dosbox.local.conf, not committed.
cd "$(dirname "$0")" || exit 1
./prepare.sh
if [ -f dosbox.local.conf ]; then
    exec dosbox -conf dosbox.conf -conf dosbox.local.conf "$@"
fi
exec dosbox -conf dosbox.conf "$@"
