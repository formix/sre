#!/usr/bin/env python3
"""Compare empire slot 0 between two decoded snapshots, one turn apart,
against the transcribed production formulas (docs/game/production.md).

Fields fully determined by the formulas are checked exactly ("OK" /
"MISMATCH"); the others are shown for manual comparison. Purchases made
during the turn change some fields (planets, units), so check those turns
with care.

Usage: check_turn.py BEFORE_DIR AFTER_DIR   (output dirs of ii_decode.py)
"""
import struct
import sys

if len(sys.argv) != 3:
    sys.exit(__doc__)
BEFORE, AFTER = sys.argv[1], sys.argv[2]
A = open(BEFORE + "/EMPIRE.bin","rb").read()[:764]
B = open(AFTER + "/EMPIRE.bin","rb").read()[:764]
GA = open(BEFORE + "/GALAXY.bin","rb").read()
GB = open(AFTER + "/GALAXY.bin","rb").read()
L = lambda e,o: struct.unpack_from("<i",e,o)[0]
H = lambda e,o: struct.unpack_from("<h",e,o)[0]
b = lambda e,o: struct.unpack_from("<b",e,o)[0]
T = "PETFROGUSA"
n = lambda e,t: L(e,0x2c+12*T.index(t))
prod = lambda e,t: L(e,0x2c+12*T.index(t)+8)
def show(name, o, f=L, expect=None):
    a, c = f(A,o), f(B,o)
    print("%-22s %10d -> %10d  (delta %+d)%s" % (name, a, c, c-a, "" if expect is None else "   expected delta %+d %s" % (expect, "OK" if c-a==expect else "MISMATCH")))
print("planets by type t5:", [n(A,t) for t in T]); print("planets by type t6:", [n(B,t) for t in T])
print("prod/planet t5:", [prod(A,t) for t in T]); print("prod/planet t6:", [prod(B,t) for t in T])
pct = list(A[0x297:0x29d])
p = n(A,"S")*prod(A,"S")
units = dict(sold=p*pct[0]//100, fight=p*pct[1]//130, stat=p*pct[2]//170, cruis=p*pct[3]//1200, carr=p*pct[4]//950, gen=p*pct[5]//700)
print("supply output p =", p, units)
show("soldiers", 0x154, expect=units["sold"]); show("fighters", 0x158, expect=units["fight"])
show("defense stations", 0x15c, expect=units["stat"]); show("heavy cruisers", 0x160, expect=units["cruis"])
show("carriers", 0x164, expect=units["carr"]); show("generals", 0x168, expect=units["gen"])
lc = L(A,0x2f0); lcb = n(A,"R")*10//(lc//70+10) if n(A,"R") > 0 else 0
show("light cruisers", 0x2f0, expect=lcb)
pol = L(A,0x188); cleaned = min(max(n(A,"A")*prod(A,"A"),0), pol+n(A,"P"))
show("pollution", 0x188, expect=n(A,"P") - cleaned)
food = max(n(A,"F")*prod(A,"F") - pol//10, 0)
print("food grown expected", food, "; people need", L(A,0x184)*38//100, "; army need", L(A,0x154)*3//100)
show("food stock", 0x18c); show("money", 0x17c); show("population", 0x184); show("bank", 0x19c)
show("research pts", 0x293, expect=max(n(A,"R")*prod(A,"R"),0))
show("taxable (0x1bc)", 0x1bc); show("efficiency", 0x1b4); show("score", 0x174)
show("turn", 0x194, H); show("turns today", 0x196, H); show("violence", 0x190, H)
show("army eff %", 0x170, b); show("favor", 0x1b0)
print("galaxy food market", L(GA,0x388), "->", L(GB,0x388), "; planets in market", L(GA,0x392), "->", L(GB,0x392), "; treasury", L(GA,0x3ac), "->", L(GB,0x3ac), "; oil?", L(GA,0x3b6), "->", L(GB,0x3b6))
