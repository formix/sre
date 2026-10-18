#!/usr/bin/env python3
"""Move a freshly reset galaxy's clocks to the present (format: docs/formats/II.md).

A reset has to run under a date before 1999-12-12 (the original's Y2K bug),
so every clock it writes holds that date. Played with today's date, the game
would replay decades of hourly and daily maintenance. This replaces every
uint32 within 10 minutes of the reset time (SYSTEM.II +0x120; the reset
writes its clocks over a few seconds) in GALAXY, EMPIRE and PIRATE with the
current game time, then re-encrypts and re-signs them:
EMPIRE and PIRATE records are signed by GALAXY, GALAXY by SYSTEM.II.
SYSTEM.II's own time stamps are left alone: the game's validity check
requires them to stay before 1999-12-12.

The game's clock is the DOS local time read as US Eastern time (Borland's
default TZ), so "now" is the local wall-clock time + 5 h, minus 2 h of
margin (a couple of hourly maintenance runs at most, never a future time).
GALAXY +0x40 (last daily maintenance) and +0x44 (start date: "This game
cannot be played until ...", 5221:13bb) are compared with the game's day
value DS:bbb9, which is rounded down to midnight (RE-CHECK(logic): deduced
from a reset at 00:00:52 writing exactly 00:00 and a 4:18 pm session still
refused a 3:15 pm start); they get yesterday's midnight instead, so the
game starts at once and runs one daily maintenance.

Usage: galaxy_now.py DATA_DIR
"""
import calendar
import datetime
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ii_decode import (SIG, SYSTEM_GALAXY_SIG, EMPIRE_SIZE, PIRATE_SIZE,  # noqa: E402
                       GALAXY_EMPIRE_SIGS, GALAXY_PIRATE_SIGS,
                       crc32, checksum16, decrypt, open_sig, rol8)

SYSTEM_RESET_TIME = 0x120
GALAXY_DAY_CLOCKS = (0x40, 0x44)   # last daily maintenance, start date


def encrypt(plain, key):
    """Return (ciphertext, key state after the last byte)."""
    k = bytearray(key)
    out = bytearray(len(plain))
    c = 0
    for i, p in enumerate(plain):
        j = i & 7
        out[i] = p ^ k[j]
        k[j] = rol8(k[j], 3) ^ c ^ p
        c = (c + 7) & 0xFF
    return bytes(out), bytes(k)


def seal(plain, old_sig):
    """Encrypt plain with old_sig's initial key; return (ciphertext, new sig)."""
    key = old_sig[8:16]
    data, final = encrypt(plain, key)
    sig = struct.pack("<II", checksum16(plain), crc32(plain)) + key + final
    return data, sig


WINDOW = 600    # seconds around the reset time


def retime(plain, old, new, skip=()):
    """Replace uint32 values near `old` by `new`, outside the `skip` ranges."""
    buf = bytearray(plain)
    n = 0
    o = 0
    while o < len(buf) - 3:
        if any(a <= o < b for a, b in skip):
            o += 1
            continue
        if abs(struct.unpack_from("<I", buf, o)[0] - old) <= WINDOW:
            struct.pack_into("<I", buf, o, new)
            n += 1
            o += 4
        else:
            o += 1
    return bytes(buf), n


def path(data_dir, name):
    return os.path.join(data_dir, name)


def main(data_dir):
    system = bytearray(open(path(data_dir, "SYSTEM.II"), "rb").read())
    reset_time = struct.unpack_from("<I", system, SYSTEM_RESET_TIME)[0]
    local = datetime.datetime.now().replace(microsecond=0)
    now = calendar.timegm(local.timetuple()) + 5 * 3600 - 2 * 3600

    gsig = bytes(system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG])
    galaxy, bad = open_sig(gsig, open(path(data_dir, "GALAXY.II"), "rb").read())
    if bad:
        sys.exit("GALAXY.II does not verify (%s)" % ",".join(bad))
    galaxy = bytearray(galaxy)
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
            plain, n = retime(plain, reset_time, now)
            total += n
            enc, s = seal(plain, s)
            out += enc
            galaxy[base + SIG * i:base + SIG * (i + 1)] = s
        with open(path(data_dir, name), "wb") as f:
            f.write(out)

    # The galaxy's own clocks; its signature blocks (random keys) are skipped.
    signatures = ((GALAXY_EMPIRE_SIGS, GALAXY_EMPIRE_SIGS + SIG * 25),
                  (GALAXY_PIRATE_SIGS, GALAXY_PIRATE_SIGS + SIG * 9))
    midnight = calendar.timegm(local.replace(hour=0, minute=0, second=0)
                               .timetuple()) + 5 * 3600 - 86400
    for off in GALAXY_DAY_CLOCKS:
        struct.pack_into("<I", galaxy, off, midnight)
    galaxy, n = retime(bytes(galaxy), reset_time, now, signatures)
    n += len(GALAXY_DAY_CLOCKS)
    total += n
    enc, gsig = seal(galaxy, gsig)
    with open(path(data_dir, "GALAXY.II"), "wb") as f:
        f.write(enc)
    system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG] = gsig
    with open(path(data_dir, "SYSTEM.II"), "wb") as f:
        f.write(system)
    print("galaxy clocks moved to the present (%d values)" % total)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
