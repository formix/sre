# SRE for Linux — design decisions

Goal: a C++ reimplementation of Solar Realms Elite 0.994b (Amit Patel, 1995)
that builds on Linux, runs standalone (no BBS), uses the Linux login as the
player name, and stays multiplayer through shared game data.

## Original program (reverse-engineering facts)

- `SRE.EXE`: Borland C++ 3.0, large memory model, 16-bit real mode.
- Borland VROOMM overlays: 45 overlay modules (~237 KB code, 435 entry points)
  in an `FBOV` block appended at file offset `0x2DF60`.
  `tools/deoverlay.py` flattens them into one MZ image for static analysis.
- Text resources load at runtime from `TEXT/`, `SCREENS/`, `DATA/` and
  `RESOURCE.DAT`; many more strings are hard-coded in the executable.
- The original was single-player-at-a-time (lock file `INUSE.SR`), with up to
  25 empires per galaxy and a daily maintenance run.

## Decisions

| Topic | Decision |
|---|---|
| Language / build | C++20, CMake (presets `dev`, `tidy`, `release`; Ninja), system SQLite3. Code follows [`cpp20-coding-rules.md`](../cpp20-coding-rules.md). |
| Tests | Catch2 v3, fetched by CMake at a pinned version (v3.8.1, checksum). Game-rule tests replay numbers recorded from the original game (`docs/game/verification.md`). `ctest` also runs the integer-type check. |
| Tooling | `.clang-format` (the rules' layout: Allman braces, 4 spaces, 100 columns) with `format` / `format-check` targets; `.clang-tidy` enforcing what it can of the rules, warnings as errors (preset `tidy`). |
| CI | GitHub Actions in an `ubuntu:26.04` container (same GCC 15 / clang 21 as development): format check, clang-tidy build, tests, on every push. |
| Naming | Types `PascalCase`; functions, variables, members, namespaces and enumerators `snake_case`; files `.hpp` / `.cpp`; namespaces `sre::core`, `sre::store`, `sre::app`. |
| Errors | `std::optional` when the reason does not matter, else `std::error_code` or `core::Result<T>` (value or `std::error_code`; `std::expected` needs C++23), with one error category per module. |
| Player identity | Current Linux login name |
| Shared data | `/var/games/sre`, group `games`, mode 2775; binary installed setgid `games`. Path overridable by config/env for development. |
| Galaxies | Multi-galaxy: `sre [galaxy]`. One SQLite file per galaxy, `/var/games/sre/galaxies/<slug>.db` (slug = lowercased name, other characters → `-`; display name kept as typed). Each galaxy has its own lock, RNG state, maintenance clock and settings. A user may own one empire per galaxy. Without a name, `sre` plays the only galaxy, or lists them and asks (a default galaxy in a system config can come later). An empire name is unique in its galaxy, ignoring case (the database refuses a duplicate; the original also refused "similar" names, rule not transcribed). |
| Galaxy names | `sre reset` without a name picks an unused name from `data/galaxy-names.txt` (100 names: real galaxies, no `M###` catalogue numbers, plus invented ones). |
| Concurrency | Per galaxy: exclusive lock (`flock` on `<slug>.lock`), like `INUSE.SR`; the lock file records who holds it and since when. A second player is told ("X is playing G since 21:40") and may wait (blocking, Ctrl+C gives up); no strict order among waiters. Different galaxies can be played at the same time. The game is saved after every turn step (and every food trade), each in one transaction; a turn broken off resumes at the next session where it stopped ("Continuing previously interrupted turn..."), as in the original (`turn.md`; decision of 2026-10-21). |
| Storage | SQLite. Original binary layouts are recovered for field semantics only; a DOS→SQLite importer may exist as a test tool. |
| Terminal UI | Direct ANSI output + termios raw input; CP437→UTF-8 conversion so original `.ANS`/`.TXT` screens display unchanged. |
| Maintenance | Lazy catch-up of missed intervals on launch (inside the lock), plus `sre maint` for cron. |
| Dates (Y2K fix) | All times are 64-bit (`std::chrono`, `i64` seconds). The original rejected any galaxy reset after 1999-12-12 (`6c37:02c9`, `docs/original-bugs.md`); the remake has no date window and must work past 2038. A unit test resets a galaxy with a clock set after 2038 and plays a turn. |
| Randomness | PCG32 (`core::Rng`; state = two `u64`, stored bit for bit in SQLite): a modern, seedable, deterministic PRNG (no true-random sources such as `std::random_device`). One RNG object is passed explicitly to game logic, never global. Range mapping is implemented in-house rather than with `std::*_distribution`, so a given seed gives identical results across compilers and standard libraries. Unit tests always seed explicitly and assert exact outcomes. In play, the RNG state is persisted in the galaxy's SQLite database: it is seeded once, at galaxy creation (`sre reset`, from the clock or from `--seed`), is never re-seeded afterwards, and every session resumes from the saved state and writes it back. A copy of the database plus the same keystrokes therefore replays a session exactly. Not a replica of Borland `rand()`, so no replay against the original. |
| Registration | Everything unlocked; no nag screens or key code. |
| Text | gettext with stable keys (`gettext("food.people_require")`), domain `sre`. Two text sets, each a directory of catalogs `data/locale/<set>/<language>.po`: `original` (Amit Patel's wording, including strings hard-coded in `SRE.EXE`) and `rewritten` (our own). The set is chosen at compile time (CMake `SRE_TEXT_SET`); the language follows the user's locale. Because gettext returns the key in the C locale or for a missing language, the chosen set's `en.po` is also compiled into the program as the fallback. Texts use `{0}`, `{1}` placeholders; plurals use `ngettext`. A test checks that the code and every catalog use the same keys. The original files are committed (decision of 2026-10-17); the `original` set stays separable from `rewritten`. Context: the author's documentation page says "If I had the source code, I'd give it out for free, but I don't have it anymore" (SRE-Documentation.html). |
| Flavors and settings | Original `RESOURCE.DAT` / `TRANSLAT.DAT` formats and alternate screens supported. Global defaults in the system config; per-galaxy overrides (flavor, game options) chosen at creation and stored in the galaxy DB. |
| Admin | `sre reset [galaxy] [--seed N]` (create or wipe, asking the original reset questions with their limits and defaults), later `sre sysop <galaxy>` and `sre maint [galaxy]`. Only root may reset galaxies in the shared directory (decision of 2026-10-21); in a private directory chosen with `SRE_DATA_DIR` (development, tests) its owner may. Sysop editor keeps the original menu UI. |

## Future idea: simultaneous play (not planned yet)

Noted on 2026-10-21; the current decision stays the exclusive lock above.
If several players of one galaxy should play at the same time later:

- **SQLite allows it** on one machine: many readers, one writer at a time,
  WAL mode (`PRAGMA journal_mode=WAL`, `busy_timeout`). Not over a network
  filesystem (NFS/SMB). Players need write access to the database file and
  its directory (`-wal`, `-shm` files).
- **Save changes, not states.** Saving a whole in-memory state, per session
  (as the original does) or per turn, erases what other players changed
  meanwhile (e.g. losses from an attack). Each game action is one short
  transaction applying a change (`soldiers = soldiers - n`); a rule that
  reads before writing does both inside one `BEGIN IMMEDIATE ... COMMIT`;
  the player's own empire is reloaded before each turn step; no transaction
  stays open while waiting for input.
- **Delivery model from the original:** actions between empires (trades,
  messages, reports) are queued and seen at the partner's next turn; the
  original even writes `TRADING.II` as soon as a deal is sent (issue #7).
  That model fits simultaneous play.
- **Open game-design questions:** an attack on an empire whose player is
  mid-turn (losses apply at once, shown at the next screen?), the shared
  food market, who runs the daily maintenance (first process to see it
  due, in one transaction). The deterministic RNG replay (Randomness above)
  would no longer hold across interleaved sessions.

## Integer types

All C++ code follows the project's coding standard,
[`cpp20-coding-rules.md`](../cpp20-coding-rules.md); this section adds what
porting the original requires. Integers use the standard's aliases of the
`<cstdint>` fixed-width types (`i8`..`i64`, `u8`..`u64`), with the same width
as in the original Borland C++ 3.0 16-bit build:

| Borland C++ 3.0 | Port |
|---|---|
| `char` (signed by default) used as a number | `i8` |
| `unsigned char` | `u8` |
| `int`, `short` | `i16` |
| `unsigned int`, `unsigned short` | `u16` |
| `long` | `i32` |
| `unsigned long` | `u32` |

Rules:

- Plain `int`, `short`, `long`, `long long`, `unsigned` are not used in game
  code. A check script run by CTest rejects them in `src/` (outside
  library-interop shims).
- Widths come from the decompiled code (Ghidra reports exact operand sizes), not
  from guesses about the value range.
- C++ promotes 16-bit operands to 32-bit `int`, while the original computed in 16
  bits. Where that changes a result (an intermediate that overflows before being
  widened, compared or divided, or `i16`/`u16` mixed so that Borland's
  usual arithmetic conversions picked unsigned), the code reproduces the
  original explicitly with helpers such as `wrap16()` / `as_u16()`, with a
  comment naming the original function address.
- Built with `-Wall -Wextra -Wconversion -Wsign-conversion -Wsign-compare`
  and `-Werror` (warnings are errors), so implicit narrowing and sign mixing
  cannot slip through.
- Exceptions, kept at the boundary: `char` for text only (binary data is
  `u8` or `std::byte`), `bool`, `size_t` for container sizes and indices, and
  whatever types SQLite and POSIX APIs require.
- Floating point (`f32`, `f64`): Borland used x87 80-bit intermediates; any
  `f64` formula whose result is rounded or truncated gets a unit test at its
  boundary values.

## Marking reverse-engineering guesses

The C++ port is written by hand from the decompiled output, and some readings
are uncertain (for example which string a 16-bit offset refers to, a field's
type, or a function's argument list). Every such guess carries a tagged comment
at the exact spot:

```cpp
// RE-CHECK(<kind>): <what was guessed and why> [orig <seg:off>]
```

- `<kind>`: `string`, `type`, `width`, `signature`, `formula`, `flow`, `field`, ...
- `[orig seg:off]`: address in the Ghidra project of the flattened `SRE.EXE`, so
  the original instructions can be inspected.
- `grep -rn RE-CHECK src/` lists everything still to verify. Remove the tag once
  the behaviour is confirmed by testing.

Testing and fixing happen on the readable C++ code, not on the intermediate
decompiled C.

## Repository layout

- `src/` — the C++ port: `core/` (game rules only: no input/output, no
  SQLite, no terminal, so every rule is unit-tested with a seeded `Rng`),
  `store/` (SQLite: RAII `Database` / `Statement` / `Transaction`, schema
  migrations, load/save of the core types), `ui/` (terminal, to come),
  `app/` (`sre`: login, galaxy lock, subcommands). Dependencies go one way:
  `app` → `ui`, `store` → `core`.
- `tests/` — Catch2 unit tests per module and `check_integer_types.py`
- `tools/` — reverse-engineering scripts (`deoverlay.py`, Ghidra scripts)
- `docs/` — recovered specifications and design notes
- `data/` — original-free game data (e.g. `galaxy-names.txt`)
- `README.md`, `LICENSE` (MIT, for this repository's own tools and docs)
- `sre0994b/`, `re/` — original distribution and analysis outputs (committed)
