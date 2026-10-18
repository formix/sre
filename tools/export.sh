#!/usr/bin/env bash
# Export the saved Ghidra project (re/ghidra) to re/decomp.
#
# Slow (full decompile, ~15 min): run only after the Ghidra analysis changed.
# The new export is written to re/decomp.tmp and swapped in only on success;
# the previous one is kept as re/decomp.prev. Cheap annotation passes then run
# over the result and can be re-run alone at any time:
#     python3 -I tools/annotate_strings.py re/decomp re/flat/SRE_FLAT.EXE 1d55
#     python3 -I tools/annotate_calls.py re/decomp re/flat/SRE_FLAT.EXE \
#         re/flat2/SRE_FLAT.EXE re/flat2/overlay_map.json
# annotate_calls.py is only needed while the project is built from re/flat
# (the image with wrong overlay fixups); drop it after a re-import of re/flat2.
#
# Needs Ghidra: set GHIDRA_INSTALL_DIR to its install directory (the one that
# contains support/analyzeHeadless); ~/tools/ghidra is only a fallback.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
GHIDRA=${GHIDRA_INSTALL_DIR:-$HOME/tools/ghidra}
[ -x "$GHIDRA/support/analyzeHeadless" ] || {
    echo "Ghidra not found in $GHIDRA; set GHIDRA_INSTALL_DIR" >&2; exit 1; }
DGROUP=1d55
OUT=$ROOT/re/decomp
TMP=$OUT.tmp

rm -rf "$TMP"
mkdir -p "$TMP"
"$GHIDRA/support/analyzeHeadless" "$ROOT/re/ghidra" SRE \
    -process SRE_FLAT.EXE -noanalysis -readOnly \
    -scriptPath "$ROOT/tools/ghidra_scripts" \
    -postScript ExportListing.java "$TMP" \
    -postScript ExportDecomp.java "$TMP" \
    > "$TMP/headless.log" 2>&1

for script in ExportListing ExportDecomp; do
    if ! grep -q "$script.java> done" "$TMP/headless.log"; then
        echo "export failed ($script did not finish); previous export left in place." >&2
        echo "see $TMP/headless.log" >&2
        exit 1
    fi
done
grep -h "java> done" "$TMP/headless.log" | sed 's/^INFO  //; s/ (GhidraScript).*//'

rm -rf "$OUT.prev"
if [ -d "$OUT" ]; then
    mv "$OUT" "$OUT.prev"
fi
mv "$TMP" "$OUT"

python3 -I "$ROOT/tools/annotate_strings.py" "$OUT" "$ROOT/re/flat/SRE_FLAT.EXE" "$DGROUP"
python3 -I "$ROOT/tools/annotate_calls.py" "$OUT" "$ROOT/re/flat/SRE_FLAT.EXE" \
    "$ROOT/re/flat2/SRE_FLAT.EXE" "$ROOT/re/flat2/overlay_map.json"
