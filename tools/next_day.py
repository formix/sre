#!/usr/bin/env python3
"""Make the next game session start on a new day (format: docs/formats/II.md).

The game gives each empire a day's turns at its daily maintenance, which
runs once a real day has passed (docs/game/maintenance.md). To play more
turns without waiting, this moves every clock of the galaxy back by DAYS
days (default 1), which for the game is the same as DAYS days passing:
the next session runs the daily maintenance (fresh turns, one more day of
protection used up) and the hourly maintenance for the hours skipped.

Every uint32 between the galaxy's start date (GALAXY +0x44) and two days
after the current game time is taken as a clock, in GALAXY, every EMPIRE
and PIRATE record, and PLAYER.II; the galaxy's signature blocks are
skipped. GALAXY, EMPIRE and PIRATE are then re-encrypted and re-signed
(as tools/galaxy_now.py does). SYSTEM.II's own time stamps stay before
1999 (Y2K check) and are left alone. The other .II files (messages, trades,
events, reports) are not changed (RE-CHECK(field): their formats are not
read yet; a time stamp there would only look a day newer).

Run it with DOSBox closed. Usage: next_day.py [DAYS] [DATA_DIR]
(DATA_DIR defaults to re/dosbox/game/DATA).
"""
import calendar
import datetime
import os
import struct
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from galaxy_now import path, seal                                   # noqa: E402
from ii_decode import (SIG, SYSTEM_GALAXY_SIG, EMPIRE_SIZE, PIRATE_SIZE,  # noqa: E402
                       GALAXY_EMPIRE_SIGS, GALAXY_PIRATE_SIGS, open_sig)

GALAXY_START_DATE = 0x44


def shift(plain, low, high, delta, skip=()):
    """Add delta to every uint32 in [low, high], outside the skip ranges."""
    buf = bytearray(plain)
    n = 0
    o = 0
    while o < len(buf) - 3:
        if any(a <= o < b for a, b in skip):
            o += 1
            continue
        v = struct.unpack_from("<I", buf, o)[0]
        if low <= v <= high:
            struct.pack_into("<I", buf, o, v + delta)
            n += 1
            o += 4
        else:
            o += 1
    return bytes(buf), n


def main(days, data_dir):
    if subprocess.run(["pgrep", "-x", "dosbox"], stdout=subprocess.DEVNULL).returncode == 0:
        sys.exit("DOSBox is running: quit the game and close DOSBox first")
    delta = -days * 86400
    system = bytearray(open(path(data_dir, "SYSTEM.II"), "rb").read())
    gsig = bytes(system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG])
    galaxy, bad = open_sig(gsig, open(path(data_dir, "GALAXY.II"), "rb").read())
    if bad:
        sys.exit("GALAXY.II does not verify (%s)" % ",".join(bad))
    galaxy = bytearray(galaxy)

    # The game's clock is the local time read as US Eastern (galaxy_now.py).
    local = datetime.datetime.now().replace(microsecond=0)
    now = calendar.timegm(local.timetuple()) + 5 * 3600
    low = struct.unpack_from("<I", galaxy, GALAXY_START_DATE)[0]
    high = now + 2 * 86400
    if not now - 400 * 86400 < low <= now:
        sys.exit("unexpected galaxy start date %d (game time now %d)" % (low, now))
    total = 0

    for name, size, base in (("EMPIRE.II", EMPIRE_SIZE, GALAXY_EMPIRE_SIGS),
                             ("PIRATE.II", PIRATE_SIZE, GALAXY_PIRATE_SIGS)):
        data = open(path(data_dir, name), "rb").read()
        out = bytearray()
        for i in range(len(data) // size):
            s = bytes(galaxy[base + SIG * i:base + SIG * (i + 1)])
            plain, bad = open_sig(s, data[i * size:(i + 1) * size])
            if bad:
                sys.exit("%s #%d does not verify (%s)" % (name, i, ",".join(bad)))
            plain, n = shift(plain, low, high, delta)
            total += n
            enc, s = seal(plain, s)
            out += enc
            galaxy[base + SIG * i:base + SIG * (i + 1)] = s
        with open(path(data_dir, name), "wb") as f:
            f.write(out)

    player = path(data_dir, "PLAYER.II")
    if os.path.exists(player):
        plain, n = shift(open(player, "rb").read(), low, high, delta)
        total += n
        with open(player, "wb") as f:
            f.write(plain)

    signatures = ((GALAXY_EMPIRE_SIGS, GALAXY_EMPIRE_SIGS + SIG * 25),
                  (GALAXY_PIRATE_SIGS, GALAXY_PIRATE_SIGS + SIG * 9))
    galaxy, n = shift(bytes(galaxy), low, high, delta, signatures)
    total += n
    enc, gsig = seal(galaxy, gsig)
    with open(path(data_dir, "GALAXY.II"), "wb") as f:
        f.write(enc)
    system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG] = gsig
    with open(path(data_dir, "SYSTEM.II"), "wb") as f:
        f.write(system)
    print("galaxy clocks moved back %d day(s) (%d values): the next session "
          "starts a new day" % (days, total))


if __name__ == "__main__":
    args = sys.argv[1:]
    if len(args) > 2 or (args and not args[0].isdigit()) or (args and int(args[0]) < 1):
        sys.exit(__doc__)
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    main(int(args[0]) if args else 1,
         args[1] if len(args) > 1 else os.path.join(root, "re", "dosbox", "game", "DATA"))
