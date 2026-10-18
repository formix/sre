# reverse-engineer-sre

Reverse engineering of **Solar Realms Elite 0.994b** (Amit Patel, 1995), a
DOS BBS door game, toward a C++ remake that builds and runs on Linux:
standalone (no BBS), the Linux login as the player name, multiplayer
through a shared data directory, and several galaxies per installation.

The original source code is lost; its author writes on his
[documentation page](http://www-cs-students.stanford.edu/~amitp/Articles/SRE-Documentation.html)
that he would give it out for free if he still had it. This project
recovers the game's data formats and rules from the executable instead.

## How it was made

The reverse engineering was done with [Claude](https://claude.com/claude-code)
(Anthropic's Claude Code agent, running the Claude Opus 5.5 model) and [morluto/rea](https://github.com/morluto/rea)
("Reverse engineer anything with agents, from app behavior down to native
binaries"). REA ran the first analysis of `SRE.EXE` through its Ghidra
provider; the full export then runs [Ghidra](https://ghidra-sre.org/)
headless directly (`tools/export.sh`). The small tools in `tools/` were
written along the way (overlay flattening, string and call annotation,
disassembly, `.II` decoding).

## Status

Analysis stage; the C++ remake has not started yet.

- **Data files:** the `.II` save format is decoded and verified on real
  files (signatures, encryption, record chain), with field layouts for
  the Empire, Galaxy, System, Player and Pirate records.
- **Game logic:** fully transcribed in `docs/game/`: the turn order,
  production, expenses, population, food and starvation, civil war, the
  bank and bonds, buying and selling, attacks, covert operations,
  diplomacy and trading, random events and the daily maintenance. The
  net worth, score and production formulas are verified against the
  original.
- **Next:** checking the remaining formulas in the original game (see
  [TESTING.md](TESTING.md)), then the C++ remake.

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

The pipeline needs the original `SRE.EXE` (in `sre0994b/`), Python 3,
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

## Original files and analysis data

The repository also keeps the original distribution and the analysis
data, so the work can be resumed on any machine:

- `sre0994b/`: the original SRE 0.994b distribution.
- `re/unpacked/`: its unpacked contents (docs, text, screens, flavors)
  and a saved copy of the author's documentation page.
- `re/flat/`, `re/flat2/`: flattened executables (`re/flat2` has the
  correct overlay fixups) and their overlay maps.
- `re/ghidra/`: the Ghidra project (built from `re/flat`).
- `re/decomp/`: the exported listing, decompiled C and annotations.
- `re/dosbox/`: a playable copy of the game for DOSBox. `SRE RESET`
  must run under a date before 1999-12-12 (e.g. with `faketime`); playing
  afterwards works with the real date (`docs/original-bugs.md`).
  `re/dosbox/dosbox.conf` is used when DOSBox is started from `re/dosbox`;
  `re/dosbox/home/dosbox-0.74-3.conf` is the same config with an absolute
  game path, to copy to `~/.dosbox/` so `dosbox` works from anywhere
  (adjust the path and `windowresolution` to the machine).
- `re/samples/`: game data snapshots used for verification.

Solar Realms Elite is Amit Patel's work; the files above are his.

## Helping with tests

The documented rules still need checks in the original game. See
[TESTING.md](TESTING.md) for the setup, how to run a test and how to
report the result, and the issues labelled
[`re-check`](https://github.com/formix/reverse-engineer-sre/labels/re-check).

## License

The tools and documentation in this repository are released under the
[MIT License](LICENSE). This does not cover Solar Realms Elite itself
(`sre0994b/` and the original material under `re/`).
