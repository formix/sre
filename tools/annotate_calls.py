#!/usr/bin/env python3
"""Annotate an export with the true targets of far calls in overlay code.

The Ghidra project was built from a flattened image whose overlay fixups were
applied wrongly (tools/deoverlay.py before commit 57f0e6d), so every far call
from overlay code shows a wrong callee. Rather than re-importing, this pass
reads the corrected image and, for each far call whose target changed, adds

    // CALL-FIX <site> <name Ghidra shows> -> <real target> <its name>

under the function header in functions.annotated.c. Calls through an overlay
stub are followed to the overlay function. Existing CALL-FIX lines are
replaced, so the pass can be re-run (after annotate_strings.py, which
rewrites the file from functions.c).

Reads  EXPORT/functions.tsv, EXPORT/listing.tsv, EXPORT/functions.annotated.c
Writes EXPORT/functions.annotated.c, EXPORT/call_fixes.tsv

Usage: annotate_calls.py EXPORT_DIR OLD_FLAT.EXE NEW_FLAT.EXE NEW_MAP.json
"""
import bisect
import csv
import json
import os
import re
import struct
import sys
from collections import defaultdict

GHIDRA_BASE = 0x1000
CALL_FAR = 0x9A
JMP_FAR = 0xEA


def load_image(path):
    d = open(path, "rb").read()
    hdr = struct.unpack_from("<H", d, 8)[0] * 16
    n = struct.unpack_from("<H", d, 6)[0]
    table = struct.unpack_from("<H", d, 0x18)[0]
    relocs = set()
    for i in range(n):
        off, seg = struct.unpack_from("<HH", d, table + 4 * i)
        relocs.add(seg * 16 + off)
    return d[hdr:], relocs


def linear(addr):
    seg, off = addr.split(":")
    return (int(seg, 16) - GHIDRA_BASE) * 16 + int(off, 16)


class Segments:
    """Name image-relative linear addresses as real seg:off (Ghidra numbering)."""

    def __init__(self, ovmap):
        self.code = sorted(
            [(s["seg"], s["seg"] * 16 + s["size"]) for s in ovmap["resident_segments"]
             if s["flags"] == 1]
            + [(o["new_seg"], o["new_seg"] * 16 + o["code_size"]) for o in ovmap["overlays"]]
            + [(o["stub_seg"], o["stub_seg"] * 16 + 0x20 + 5 * len(o["entries"]))
               for o in ovmap["overlays"]])
        self.overlay = [(o["new_seg"] * 16, o["new_seg"] * 16 + o["code_size"])
                        for o in ovmap["overlays"]]
        self.starts = [s for s, _ in self.code]

    def fmt(self, lin):
        i = bisect.bisect_right(self.starts, lin // 16) - 1
        seg = self.starts[i] if i >= 0 else 0
        return "%04x:%04x" % (seg + GHIDRA_BASE, lin - seg * 16)

    def in_overlay(self, lin):
        return any(a <= lin < b for a, b in self.overlay)


def main(export, old_exe, new_exe, map_json):
    old, _ = load_image(old_exe)
    new, relocs = load_image(new_exe)
    segs = Segments(json.load(open(map_json)))

    names = {}
    with open(os.path.join(export, "functions.tsv"), encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            names[linear(r["address"])] = (r["address"], r["name"])
    owner = {}
    with open(os.path.join(export, "listing.tsv"), encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            owner[linear(r["address"])] = r["function"]

    def shown(lin):
        return names[lin][1] if lin in names else "func_0x%08x" % (GHIDRA_BASE * 16 + lin)

    fixes = defaultdict(list)
    for p in sorted(relocs):
        site = p - 3
        if site < 0 or new[site] != CALL_FAR or not segs.in_overlay(p) or site not in owner:
            continue
        off = struct.unpack_from("<H", new, site + 1)[0]
        was = struct.unpack_from("<H", old, p)[0] * 16 + off
        tgt = struct.unpack_from("<H", new, p)[0] * 16 + off
        if was == tgt:
            continue
        via = ""
        if new[tgt] == JMP_FAR and tgt + 3 in relocs:
            stub = tgt
            tgt = struct.unpack_from("<H", new, tgt + 3)[0] * 16 + \
                struct.unpack_from("<H", new, tgt + 1)[0]
            via = " (via stub %s)" % segs.fmt(stub)
        real = names[tgt][1] if tgt in names else "?"
        fixes[owner[site]].append((segs.fmt(site), shown(was), segs.fmt(tgt), real, via))

    with open(os.path.join(export, "call_fixes.tsv.tmp"), "w", encoding="utf-8") as f:
        f.write("function\tsite\tshown\ttarget\ttarget_name\n")
        for func in sorted(fixes):
            for site, was, tgt, real, _ in fixes[func]:
                f.write("%s\t%s\t%s\t%s\t%s\n" % (func, site, was, tgt, real))
    os.replace(os.path.join(export, "call_fixes.tsv.tmp"),
               os.path.join(export, "call_fixes.tsv"))

    header = re.compile(r"^// ===== .* @ (\S+) =====$")
    path = os.path.join(export, "functions.annotated.c")
    with open(path, encoding="utf-8") as src, \
            open(path + ".tmp", "w", encoding="utf-8") as dst:
        for line in src:
            if line.startswith("// CALL-FIX "):
                continue
            dst.write(line)
            m = header.match(line.rstrip("\n"))
            if m:
                for site, was, tgt, real, via in fixes.get(m.group(1), ()):
                    dst.write("// CALL-FIX %s %s -> %s %s%s\n" % (site, was, tgt, real, via))
    os.replace(path + ".tmp", path)

    total = sum(len(v) for v in fixes.values())
    unnamed = sum(1 for v in fixes.values() for x in v if x[3] == "?")
    print("%d overlay far calls corrected in %d functions (%d targets not a known "
          "function entry)" % (total, len(fixes), unnamed))


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(*sys.argv[1:])
