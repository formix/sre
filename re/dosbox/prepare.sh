#!/bin/sh
# Install the fresh galaxy template (re/dosbox/galaxy: sysop "Sysop", BBS
# "SRE Test", galaxy "Test", no empire yet) into the game folder when it has
# no galaxy, with its clocks set to today (tools/galaxy_now.py). The game folder's DATA, NEWS and BACKUP are each player's own
# and are not committed; an existing galaxy is never overwritten.
cd "$(dirname "$0")" || exit 1
if [ ! -s game/DATA/SYSTEM.II ]; then
    mkdir -p game/DATA game/NEWS game/BACKUP
    cp -p galaxy/DATA/* game/DATA/
    cp -p galaxy/NEWS/* game/NEWS/
    # The template was reset in 1999 (Y2K bug): move its clocks to today so
    # the game does not replay decades of maintenance.
    python3 -I ../../tools/galaxy_now.py game/DATA
    echo "installed a fresh galaxy in re/dosbox/game"
fi
