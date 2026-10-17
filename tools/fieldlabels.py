#!/usr/bin/env python3
"""Show string labels and object-field accesses of functions, in code order.

Display code prints a label string and then a field, so reading the two
interleaved maps record offsets to names. For each address it disassembles
the function (tools/disasm.py, with the corrected image) and prints:
  - every `mov ax,IMM` whose IMM starts a DGROUP string, with the text;
  - every instruction with a `[bx+N]` operand (es:/ss:/ds:).

Usage: fieldlabels.py SEG:OFF[+LEN] [...]
"""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from annotate_strings import dgroup_strings  # noqa: E402

IMAGE = os.path.join(ROOT, "re/flat2/SRE_FLAT.EXE")
MAP = os.path.join(ROOT, "re/flat2/overlay_map.json")
EXPORT = os.path.join(ROOT, "re/decomp")
DGROUP = 0x1D55

STRING_IMM = re.compile(r"mov    ax,0x([0-9a-f]{4})$")
FIELD = re.compile(r"\[bx\+0x[0-9a-f]+\]")


def main(addrs):
    strings = dgroup_strings(IMAGE, DGROUP)
    for addr in addrs:
        out = subprocess.run(
            [sys.executable, os.path.join(ROOT, "tools/disasm.py"), EXPORT, IMAGE, MAP, addr],
            capture_output=True, text=True, check=True).stdout
        for line in out.splitlines():
            if line.startswith("==="):
                print(line)
                continue
            where, _, insn = line.strip().partition("  ")
            m = STRING_IMM.search(line)
            if m and int(m.group(1), 16) in strings:
                print("  %s  \"%s\"" % (where, strings[int(m.group(1), 16)][:70]))
            elif FIELD.search(insn) and "bp" not in insn:
                print("  %s      %s" % (where, insn.strip()))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1:])
