#!/usr/bin/env python3
"""Annotate a Ghidra export with recovered string references.

The decompiler cannot pair the 16-bit offset of a far pointer with its
separately pushed segment, so references are recovered from listing.tsv: any
MOV/PUSH immediate equal to a string start in DGROUP is a candidate, rated
"ds" when DS or the DGROUP paragraph is pushed or loaded within a few
instructions, "?" otherwise.

Reads  EXPORT/listing.tsv, EXPORT/functions.c, the flattened EXE
Writes EXPORT/string_refs.tsv, EXPORT/functions.annotated.c (functions.c is
       left untouched, so the pass can be re-run at will)

Usage: annotate_strings.py EXPORT_DIR SRE_FLAT.EXE DGROUP_PARA_HEX
"""
import csv
import os
import re
import struct
import sys
from collections import defaultdict

GHIDRA_BASE = 0x1000     # Ghidra's MZ loader maps the image at paragraph 0x1000
MIN_STRING = 2
# DGROUP starts with Borland RTL strings ("Borland C++ - Copyright 1991" at 4,
# "Divide error" at 0x2F); only startup code uses them, while small constants
# such as 4 match them constantly, so offsets below this are never references.
MIN_OFFSET = 0x40
PAIR_BEHIND = 2
PAIR_AHEAD = 4


def is_text(c):
    return c in (9, 10, 13, 0x1B) or (c >= 0x20 and c != 0x7F)


def escape(s):
    return (s.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n")
            .replace("\r", "\\r").replace("\x1b", "\\e").replace('"', '\\"'))


def dgroup_strings(exe, dgroup):
    """Map offset -> text for every NUL-terminated printable run in DGROUP
    starting at offset 0 or right after a NUL."""
    d = open(exe, "rb").read()
    hdr = struct.unpack_from("<H", d, 8)[0] * 16
    seg = d[hdr + dgroup * 16:hdr + dgroup * 16 + 0x10000]
    out, i = {}, 0
    while i < len(seg):
        j = i
        while j < len(seg) and is_text(seg[j]):
            j += 1
        if j < len(seg) and seg[j] == 0 and j - i >= MIN_STRING and i >= MIN_OFFSET:
            out[i] = escape(seg[i:j].decode("cp437"))
        i = j + 1
    return out


def parse_objects(field):
    """'R:AX;S:686' -> [[('R','AX')], [('S',0x686)]]"""
    ops = []
    for op in field.split(";") if field else []:
        toks = []
        for t in op.split(",") if op else []:
            kind, _, val = t.partition(":")
            toks.append((kind, int(val, 16) if kind == "S" else val))
        ops.append(toks)
    return ops


def loads_dgroup_segment(insn, dgroup_ghidra):
    mnem, ops = insn
    # PUSH DS, or MOV reg,DS: the segment half taken from DS itself.
    ds_op = {"PUSH": 0, "MOV": 1}.get(mnem)
    if ds_op is not None and len(ops) > ds_op and ops[ds_op] == [("R", "DS")]:
        return True
    # The relocated DGROUP paragraph as an immediate.
    return any(k == "S" and (v & 0xFFFF) == dgroup_ghidra for op in ops for k, v in op)


def main(export, exe, dgroup_hex):
    dgroup = int(dgroup_hex, 16)
    strings = dgroup_strings(exe, dgroup)

    by_func = defaultdict(list)
    with open(os.path.join(export, "listing.tsv"), encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            by_func[r["function"]].append(
                (r["address"], r["mnemonic"], parse_objects(r["objects"])))

    refs = defaultdict(list)
    for func, insns in by_func.items():
        for k, (addr, mnem, ops) in enumerate(insns):
            if mnem not in ("MOV", "PUSH"):
                continue
            for op in ops:
                for kind, v in op:
                    if kind != "S" or (v & 0xFFFF) not in strings:
                        continue
                    v &= 0xFFFF
                    window = insns[max(0, k - PAIR_BEHIND):k] + insns[k + 1:k + 1 + PAIR_AHEAD]
                    paired = any(loads_dgroup_segment((m, o), GHIDRA_BASE + dgroup)
                                 for _, m, o in window)
                    refs[func].append((addr, v, "ds" if paired else "?", strings[v]))

    tmp = os.path.join(export, "string_refs.tsv.tmp")
    with open(tmp, "w", encoding="utf-8") as f:
        f.write("function\tinstruction\toffset\tconfidence\tvalue\n")
        for func in sorted(refs):
            for addr, v, conf, text in refs[func]:
                f.write("%s\t%s\t%04x\t%s\t%s\n" % (func, addr, v, conf, text))
    os.replace(tmp, os.path.join(export, "string_refs.tsv"))

    header = re.compile(r"^// ===== .* @ (\S+) =====$")
    tmp = os.path.join(export, "functions.annotated.c.tmp")
    with open(os.path.join(export, "functions.c"), encoding="utf-8") as src, \
            open(tmp, "w", encoding="utf-8") as dst:
        for line in src:
            dst.write(line)
            m = header.match(line.rstrip("\n"))
            if m:
                for addr, v, conf, text in refs.get(m.group(1), ()):
                    dst.write('// STRING-REF %s 0x%04x [%s] "%s"\n' % (addr, v, conf, text))
    os.replace(tmp, os.path.join(export, "functions.annotated.c"))

    total = sum(len(v) for v in refs.values())
    sure = sum(1 for v in refs.values() for r in v if r[2] == "ds")
    used = len({r[1] for v in refs.values() for r in v})
    print("%d string refs (%d paired with DS, %d unpaired) in %d functions; "
          "%d of %d DGROUP strings referenced"
          % (total, sure, total - sure, len(refs), used, len(strings)))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(*sys.argv[1:])
