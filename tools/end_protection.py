#!/usr/bin/env python3
"""End the protection of every empire (format: docs/formats/empire.md).

New empires are protected while their turn number (Empire int16 +0x194)
is negative: they cannot trade, attack or be attacked. To run the treaty,
trade and attack tests without playing ~20 turns per empire, this sets
the turn number of every empire still protected to 0, then re-encrypts
and re-signs EMPIRE.II (its records are signed by GALAXY, GALAXY by
SYSTEM.II, as in tools/galaxy_now.py).

The turn number also feeds a few other rules (the Coordinator allowance
divisor and next due turn +0x19A, the planet bill with inflation): they
see an empire at turn 0, as after its last protected turn.

Run it with DOSBox closed. Usage: end_protection.py [DATA_DIR]
(DATA_DIR defaults to re/dosbox/game/DATA).
"""
import os
import struct
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from galaxy_now import path, seal                                   # noqa: E402
from ii_decode import (SIG, SYSTEM_GALAXY_SIG, EMPIRE_SIZE,         # noqa: E402
                       GALAXY_EMPIRE_SIGS, open_sig)

EMPIRE_SLOT = 0x000
EMPIRE_NAME = 0x002
EMPIRE_TURN = 0x194


def main(data_dir):
    if subprocess.run(["pgrep", "-x", "dosbox"], stdout=subprocess.DEVNULL).returncode == 0:
        sys.exit("DOSBox is running: quit the game and close DOSBox first")
    system = bytearray(open(path(data_dir, "SYSTEM.II"), "rb").read())
    gsig = bytes(system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG])
    galaxy, bad = open_sig(gsig, open(path(data_dir, "GALAXY.II"), "rb").read())
    if bad:
        sys.exit("GALAXY.II does not verify (%s)" % ",".join(bad))
    galaxy = bytearray(galaxy)

    data = open(path(data_dir, "EMPIRE.II"), "rb").read()
    out = bytearray()
    changed = []
    for i in range(len(data) // EMPIRE_SIZE):
        base = GALAXY_EMPIRE_SIGS + SIG * i
        s = bytes(galaxy[base:base + SIG])
        plain, bad = open_sig(s, data[i * EMPIRE_SIZE:(i + 1) * EMPIRE_SIZE])
        if bad:
            sys.exit("EMPIRE.II #%d does not verify (%s)" % (i, ",".join(bad)))
        plain = bytearray(plain)
        slot = struct.unpack_from("<h", plain, EMPIRE_SLOT)[0]
        name = plain[EMPIRE_NAME:EMPIRE_NAME + 32].split(b"\0")[0].decode("latin-1")
        turn = struct.unpack_from("<h", plain, EMPIRE_TURN)[0]
        if slot >= 0 and name and turn < 0:
            struct.pack_into("<h", plain, EMPIRE_TURN, 0)
            changed.append("%s (%d turns of protection left)" % (name, -turn))
        enc, s = seal(bytes(plain), s)
        out += enc
        galaxy[base:base + SIG] = s
    if not changed:
        print("no empire is under protection")
        return

    with open(path(data_dir, "EMPIRE.II"), "wb") as f:
        f.write(out)
    enc, gsig = seal(bytes(galaxy), gsig)
    with open(path(data_dir, "GALAXY.II"), "wb") as f:
        f.write(enc)
    system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG] = gsig
    with open(path(data_dir, "SYSTEM.II"), "wb") as f:
        f.write(system)
    print("protection ended for: " + ", ".join(changed))


if __name__ == "__main__":
    if len(sys.argv) > 2:
        sys.exit(__doc__)
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    main(sys.argv[1] if len(sys.argv) > 1 else
         os.path.join(root, "re", "dosbox", "game", "DATA"))
