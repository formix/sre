#!/usr/bin/env python3
"""Decode and verify an SRE 0.994b Data directory (format: docs/formats/II.md).

The signature chain is SYSTEM.II -> GALAXY.II -> EMPIRE.II / PIRATE.II;
PLAYER.II is plain. Every signature is checked (final key, checksum16,
crc32) and the decrypted images are written next to the output prefix:

    OUT/SYSTEM.bin OUT/GALAXY.bin OUT/EMPIRE.bin OUT/PIRATE.bin OUT/PLAYER.bin

Usage: ii_decode.py DATA_DIR OUT_DIR
"""
import os
import struct
import sys

SIG = 24
SYSTEM_SIZE = 0x142     # System object (constructor 6c37:0000)
SYSTEM_GALAXY_SIG = 0x12A
PLAYER_SIZE = 0x72      # Player object (constructor 64d1:0000)
EMPIRE_SIZE = 764
PIRATE_SIZE = 262
GALAXY_EMPIRE_SIGS = 0x54   # RE-CHECK: offsets measured on one reset; slot
GALAXY_PIRATE_SIGS = 0x2AC  # counts (25, 9) may come from a Galaxy field


def crc_table():
    t = []
    for n in range(256):
        c = n
        for _ in range(8):
            c = (c >> 1) ^ 0xEDB88320 if c & 1 else c >> 1
        t.append(c)
    return t


CRC_TABLE = crc_table()


def crc32(buf):
    # No final XOR, unlike zlib.crc32.
    c = 0xFFFFFFFF
    for b in buf:
        c = (c >> 8) ^ CRC_TABLE[(c ^ b) & 0xFF]
    return c


def checksum16(buf):
    # The original's (r << 16) | s is computed in 16 bits, so only s survives.
    a = s = 0
    for b in buf:
        a = (a + b) & 0xFFFF
        s = (s + a) & 0xFFFF
    return s


def rol8(v, n):
    return ((v << n) | (v >> (8 - n))) & 0xFF


def decrypt(buf, key):
    """Return (plaintext, key state after the last byte)."""
    k = bytearray(key)
    out = bytearray(len(buf))
    c = 0
    for i, e in enumerate(buf):
        j = i & 7
        p = e ^ k[j]
        out[i] = p
        k[j] = rol8(k[j], 3) ^ c ^ p
        c = (c + 7) & 0xFF
    return bytes(out), bytes(k)


def open_sig(sig, buf):
    """Decrypt buf with a 24-byte signature; return (plaintext, failed checks)."""
    total, crc = struct.unpack_from("<II", sig, 0)
    plain, k = decrypt(buf, sig[8:16])
    bad = []
    if k != sig[16:24]:
        bad.append("key")
    if checksum16(plain) != total:
        bad.append("sum")
    if crc32(plain) != crc:
        bad.append("crc")
    return plain, bad


def read(data_dir, name):
    with open(os.path.join(data_dir, name), "rb") as f:
        return f.read()


def records(path_data, size, sigs, sig_base, label):
    """Decrypt fixed-size records, record i signed by sigs[sig_base + 24*i]."""
    if len(path_data) % size:
        print("  %s: %d bytes is not a multiple of %d" % (label, len(path_data), size))
    out, failed = bytearray(), 0
    n = len(path_data) // size
    for i in range(n):
        s = sigs[sig_base + SIG * i:sig_base + SIG * (i + 1)]
        plain, bad = open_sig(s, path_data[i * size:(i + 1) * size])
        if bad:
            failed += 1
            print("  %s #%d: FAIL %s" % (label, i, ",".join(bad)))
        out += plain
    print("  %s: %d records of %d bytes, %d failed" % (label, n, size, failed))
    return bytes(out), failed


def main(data_dir, out_dir):
    os.makedirs(out_dir, exist_ok=True)
    failed = 0

    system = read(data_dir, "SYSTEM.II")
    if len(system) != SYSTEM_SIZE:
        print("  SYSTEM.II: %d bytes, expected %d" % (len(system), SYSTEM_SIZE))
    print("  SYSTEM.II: plain, %d bytes" % len(system))

    galaxy, bad = open_sig(system[SYSTEM_GALAXY_SIG:SYSTEM_GALAXY_SIG + SIG],
                           read(data_dir, "GALAXY.II"))
    failed += bool(bad)
    print("  GALAXY.II: %d bytes, %s, name %r" % (
        len(galaxy), "FAIL " + ",".join(bad) if bad else "ok",
        galaxy.split(b"\0")[0].decode("cp437")))

    empire, n = records(read(data_dir, "EMPIRE.II"), EMPIRE_SIZE, galaxy,
                        GALAXY_EMPIRE_SIGS, "EMPIRE.II")
    failed += n
    pirate, n = records(read(data_dir, "PIRATE.II"), PIRATE_SIZE, galaxy,
                        GALAXY_PIRATE_SIGS, "PIRATE.II")
    failed += n

    # PLAYER.II only exists once the first player has joined.
    if os.path.exists(os.path.join(data_dir, "PLAYER.II")):
        player = read(data_dir, "PLAYER.II")
    else:
        player = b""
    print("  PLAYER.II: plain, %d records of %d bytes" % (len(player) // PLAYER_SIZE,
                                                         PLAYER_SIZE))

    for name, buf in (("SYSTEM", system), ("GALAXY", galaxy), ("EMPIRE", empire),
                      ("PIRATE", pirate), ("PLAYER", player)):
        with open(os.path.join(out_dir, name + ".bin"), "wb") as f:
            f.write(buf)
    print("  %d failures" % failed)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
