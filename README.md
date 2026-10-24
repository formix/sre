# sre-re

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

Analysis done; the C++ remake is under way (see Building).

- **Data files:** the `.II` save format is decoded and verified on real
  files (signatures, encryption, record chain), with field layouts for
  the Empire, Galaxy, System, Player and Pirate records.
- **Game logic:** fully transcribed in `docs/game/`: the turn order,
  production, expenses, population, food and starvation, civil war, the
  bank and bonds, buying and selling, attacks, covert operations,
  diplomacy and trading, random events and the daily maintenance. Many
  rules are verified against the original (`docs/game/verification.md`,
  re-check issues; [TESTING.md](TESTING.md)).
- **C++ remake:** playable economy turn: `sre reset` (original reset
  questions), empire creation, the galaxy lock, production, expenses, the
  food market and feeding, Government Spending (buying, selling,
  colonizing and releasing planets, the command ship), population, score,
  civil war and army effectiveness, the Coordinator's allowance and the
  daily maintenance. Rules are tested with numbers recorded from the
  original game. Next: diplomacy, trade and attacks.

Recovered values that are guesses are marked as such; in the C++ code they
carry `// RE-CHECK(<kind>): <why> [orig seg:off]` tags.

## Building

Needs CMake 3.28+, Ninja, a C++20 compiler (GCC 15 is used), the SQLite 3
development files, Python 3, and for the checks clang-format and clang-tidy
(Ubuntu: `sudo apt install cmake ninja-build g++ libsqlite3-dev python3
clang-format clang-tidy`). Catch2 is downloaded by CMake.

```
cmake --preset dev && cmake --build --preset dev   # build (warnings are errors)
ctest --preset dev                                  # unit tests + integer-type check
cmake --build --preset dev --target format          # reformat (format-check: verify)
cmake --preset tidy && cmake --build --preset tidy  # build with clang-tidy
```

To play from the build tree, keep the galaxies in a folder of your own:

```
export SRE_DATA_DIR=~/sre-data           # default /var/games/sre
build/dev/src/sre reset                  # create a galaxy (Enter keeps each default)
build/dev/src/sre                        # play: create an empire, Galaxy Menu, [4] to play
```

All C++ follows [cpp20-coding-rules.md](cpp20-coding-rules.md); GitHub
Actions checks the formatting, builds with clang-tidy and runs the tests on
every push.

## Layout

- `src/`: the C++ remake: `core/` (game rules, no input/output), `ui/` (terminal, texts), `store/`
  (SQLite), `app/` (the `sre` program); `tests/` holds its unit tests.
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
- `re/dosbox/`: a playable copy of the game for DOSBox. Start it with
  `re/dosbox/run.sh` (from any directory). The first start installs a
  fresh galaxy from `re/dosbox/galaxy/`; the game data you then create
  (`re/dosbox/game/DATA`, `NEWS`, `BACKUP`) stays local and is not
  committed. Personal settings such as the window size go in
  `re/dosbox/dosbox.local.conf`, also not committed.
- `re/samples/`: game data snapshots used for verification.

Solar Realms Elite is Amit Patel's work; the files above are his.

## Helping with tests

The documented rules still need checks in the original game. See
[TESTING.md](TESTING.md) for the setup, how to run a test and how to
report the result, and the issues labelled
[`re-check`](https://github.com/formix/sre-re/labels/re-check).

## License

The tools and documentation in this repository are released under the
[MIT License](LICENSE). This does not cover Solar Realms Elite itself
(`sre0994b/` and the original material under `re/`).
