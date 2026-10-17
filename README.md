# reverse-engineer-sre

Reverse engineering of **Solar Realms Elite 0.994b** (Amit Patel, 1995), a
DOS BBS door game, toward a C++ remake that builds and runs on Linux:
standalone (no BBS), the Linux login as the player name, multiplayer
through a shared data directory, and several galaxies per installation.

The original source code is lost; its author writes on his
[documentation page](http://www-cs-students.stanford.edu/~amitp/Articles/SRE-Documentation.html)
that he would give it out for free if he still had it. This project
recovers the game's data formats and rules from the executable instead.

## Status

Analysis stage; the C++ remake has not started yet.

- **Data files:** the `.II` save format is decoded and verified on real
  files (signatures, encryption, record chain), with field layouts for
  the Empire, Galaxy, System, Player and Pirate records.
- **Game logic:** the order of a turn is mapped, and production, expenses
  and bill payment, population, civil war and the food market are
  transcribed, with the unit and planet prices, bank interest and the
  daily maintenance (Masters, lottery, interest rate).
  The net worth formula is verified against the original.
- **Not yet:** checking the turn formulas against turn-by-turn samples;
  the rest of the bank, covert operations, attacks and random events.

Recovered values that are guesses are marked as such; in the future C++
code they will carry `// RE-CHECK(<kind>): <why> [orig seg:off]` tags.

## Layout

- `docs/DESIGN.md`: decisions for the Linux remake.
- `docs/formats/`: data file formats (`II.md`) and record layouts.
- `docs/game/`: game rules recovered from the code, starting at `turn.md`.
- `docs/original-bugs.md`: bugs in the original that the remake must not
  copy.
- `tools/`: the analysis toolchain (Python and Ghidra scripts).
- `data/`: original-free data for the remake.

## Tools

The pipeline needs the original `SRE.EXE` (not included), Python 3,
GNU objdump and [Ghidra](https://ghidra-sre.org/):

1. `tools/deoverlay.py` flattens the Borland VROOMM overlays into one MZ
   image that Ghidra can analyse.
2. The Ghidra scripts in `tools/ghidra_scripts/` set up the project, apply
   the Borland C++ 3.0 runtime names (`tools/rtl_names.tsv`) and export
   the listing and the decompiled C (`tools/export.sh`).
3. `tools/annotate_strings.py` and `tools/annotate_calls.py` annotate the
   export with string references and the true overlay call targets.
4. `tools/disasm.py` and `tools/fieldlabels.py` help read individual
   functions; `tools/ii_decode.py` decodes and verifies a game's `Data/`
   directory.

## Not included

No file from the original distribution (executable, text, screens,
documentation) and no decompiled code is in this repository. Amit Patel
holds the rights to the game; the original text will only be added once
licensing is settled with him.

## License

The tools and documentation in this repository are released under the
[MIT License](LICENSE). This does not cover Solar Realms Elite itself.
