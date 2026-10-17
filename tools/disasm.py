#!/usr/bin/env python3
"""Disassemble functions of the flattened SRE.EXE by Ghidra address.

Function bounds come from EXPORT/functions.tsv (a function runs until the next
function's entry). Uses GNU objdump in 8086 mode.

Ghidra's MZ loader splits large segments into pseudo-segments, so its address
for a function (e.g. 1040:002e) differs from the real CS:IP (1000:042e), and
near jump/call targets only make sense relative to the real segment. Output
addresses are therefore normalized to the real segment from the TLINK segment
table and overlay map, in Ghidra numbering (paragraph + 0x1000).

Usage: disasm.py EXPORT_DIR SRE_FLAT.EXE OVERLAY_MAP.json SEG:OFF[+LEN] [...]

LEN (hex) disassembles exactly that many bytes instead of up to the next
function entry (capped at 0x400).
"""
import bisect
import csv
import json
import os
import re
import struct
import subprocess
import sys
import tempfile

GHIDRA_BASE = 0x1000


def lin(addr):
    seg, off = addr.split(":")
    return (int(seg, 16) - GHIDRA_BASE) * 16 + int(off, 16)


def real_segments(mapfile):
    """Sorted paragraph numbers of every real code segment (image-relative)."""
    m = json.load(open(mapfile))
    segs = {s["seg"] for s in m["resident_segments"] if s["flags"] == 1}
    segs |= {o["new_seg"] for o in m["overlays"]}
    return sorted(segs)


FAR_CALL = re.compile(r"call\s+0x([0-9a-f]+):0x([0-9a-f]+)$")


def stub_target(image, segs, insn):
    """' ; -> SEG:OFF' when a far call lands on an overlay stub (JMP FAR)."""
    m = FAR_CALL.search(insn.strip())
    if not m:
        return ""
    lin_target = int(m.group(1), 16) * 16 + int(m.group(2), 16)
    if lin_target + 5 > len(image) or image[lin_target] != 0xEA:
        return ""
    off, seg = struct.unpack_from("<HH", image, lin_target + 1)
    return "    ; -> %04x:%04x" % (seg + GHIDRA_BASE, off)


def main(export, exe, mapfile, *addrs):
    segs = real_segments(mapfile)
    d = open(exe, "rb").read()
    hdr = struct.unpack_from("<H", d, 8)[0] * 16
    image = d[hdr:]
    with open(os.path.join(export, "functions.tsv"), encoding="utf-8") as f:
        starts = sorted(lin(r["address"]) for r in csv.DictReader(f, delimiter="\t"))
    for a in addrs:
        a, _, length = a.partition("+")
        start = lin(a)
        if length:
            end = start + int(length, 16)
        else:
            end = next((s for s in starts if s > start), start + 0x100)
            end = min(end, start + 0x400)
        real = segs[bisect.bisect_right(segs, start // 16) - 1]
        seg, off = "%04x" % (real + GHIDRA_BASE), "%x" % (start - real * 16)
        with tempfile.NamedTemporaryFile(suffix=".bin") as t:
            t.write(image[start:end])
            t.flush()
            out = subprocess.run(
                ["objdump", "-D", "-b", "binary", "-m", "i8086", "-M", "intel",
                 "--adjust-vma=0x%x" % int(off, 16), t.name],
                capture_output=True, text=True, check=True).stdout
        body = out.split(">:\n", 1)[-1]
        print("=== %s:%s [ghidra %s] (%d bytes) ===" % (seg, off.zfill(4), a, end - start))
        for line in body.splitlines():
            parts = line.split("\t")
            if len(parts) >= 3:
                print("  %s:%s  %s%s" % (seg, parts[0].strip().rstrip(":").zfill(4), parts[2],
                                         stub_target(image, segs, parts[2])))


if __name__ == "__main__":
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    main(*sys.argv[1:])
