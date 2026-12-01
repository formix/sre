# SRE for Linux — design decisions

Goal: a Rust reimplementation of Solar Realms Elite 0.994b (Amit Patel, 1995)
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
| Language / build | Rust (decision of 2026-10-23; an earlier, stopped attempt is kept on the branch `wip/relations`), system SQLite3. Cargo workspace (decision of 2026-10-23): `crates/sre-core` holds the game rules with no I/O (no files, terminal or clock; the caller passes the time, the RNG and the other empires), so every rule is unit-tested; `crates/sre-ui` the texts, the terminal (raw mode through `rustix`) and the console prompts; `crates/sre-store` holds the galaxy databases (`rusqlite` on the system SQLite; schema and migrations in `db.rs`, version in `PRAGMA user_version`), the data paths and the lock (`std::fs::File::lock`, i.e. `flock`); `crates/sre` is the program (command line, session, screens), tested end to end through a scripted terminal. Checks: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (CI: `.github/workflows/ci.yml`). Unit tests sit next to the code; values decoded from the original's samples are fixtures in `sre-core/src/samples.rs`. |
| Player identity | Current Linux login name |
| Shared data | `/var/games/sre`, group `games`, mode 2775; binary installed setgid `games`. Path overridable by config/env for development. |
| Releases | Release name in the original's style, the patch number as a letter: Cargo `0.994.3` = release `0.994c` = git tag `v0.994c` (decision of 2026-12-01), printed by `sre --version`. A tag push builds static musl programs with SQLite compiled in (feature `bundled-sqlite`) for x86_64 and aarch64, packed as a `.tar.gz` with `install.sh` and as a `.deb` (`/usr/games/sre` setgid `games`, `/var/games/sre`, hourly `sre maint` in `/etc/cron.d/sre`), and publishes them as a GitHub Release (`packaging/`, `.github/workflows/release.yml`). |
| Galaxies | Multi-galaxy: `sre [galaxy]`. One SQLite file per galaxy, `/var/games/sre/galaxies/<slug>.db` (slug = lowercased name, each run of other characters → one `-`, none at the ends; display name kept as typed). Each galaxy has its own lock, RNG state, maintenance clock and settings. A user may own one empire per galaxy. Without a name, `sre` plays the only galaxy, or lists them and asks (a default galaxy in a system config can come later). An empire name is unique in its galaxy, ignoring case (the database refuses a duplicate; the original also refused "similar" names, rule not transcribed). |
| Galaxy names | `sre reset` without a name picks an unused name from `data/galaxy-names.txt` (100 names: real galaxies, no `M###` catalogue numbers, plus invented ones). |
| Concurrency | Per galaxy: exclusive lock (`flock` on `<slug>.lock`), like `INUSE.SR`; the lock file records who holds it and since when. A second player is told ("X is playing G since 21:40") and may wait (blocking, Ctrl+C gives up); no strict order among waiters. Different galaxies can be played at the same time. The game is saved after every turn step (and every food trade), each in one transaction; a turn broken off resumes at the next session where it stopped ("Continuing previously interrupted turn..."), as in the original (`turn.md`; decision of 2026-10-21). |
| Storage | SQLite. Original binary layouts are recovered for field semantics only; a DOS→SQLite importer may exist as a test tool. |
| Terminal UI | Direct ANSI output + termios raw input; CP437→UTF-8 conversion so original `.ANS`/`.TXT` screens display unchanged. |
| Maintenance | Lazy catch-up of missed intervals on launch (inside the lock), plus `sre maint [galaxy]` for cron (skips a galaxy in play). The daily run backs the galaxy up to `backup/<slug>.db` first; what the original put in the daily news is printed until the remake has a newspaper (`maintenance.md`, "In the remake"). |
| Dates (Y2K fix) | All times are 64-bit (seconds since the epoch). The original rejected any galaxy reset after 1999-12-12 (`6c37:02c9`, `docs/original-bugs.md`); the remake has no date window and must work past 2038. A unit test resets a galaxy with a clock set after 2038 and plays a turn. |
| Randomness | PCG32 (state = two 64-bit unsigned numbers, stored bit for bit in SQLite): a modern, seedable, deterministic PRNG (no true-random sources). One RNG object is passed explicitly to game logic, never global. Range mapping is implemented in-house rather than with a library's distributions, so a given seed gives identical results everywhere; when one rule draws several numbers, they are drawn in a fixed order. Unit tests always seed explicitly and assert exact outcomes. In play, the RNG state is persisted in the galaxy's SQLite database: it is seeded once, at galaxy creation (`sre reset`, from the clock or from `--seed`), is never re-seeded afterwards, and every session resumes from the saved state and writes it back. A copy of the database plus the same keystrokes therefore replays a session exactly. Not a replica of Borland `rand()`, so no replay against the original. |
| Registration | Everything unlocked; no nag screens or key code. |
| Text | Project Fluent (decision of 2026-10-23: chosen by the maintainer over gettext, because the game looks its texts up by stable message ids, which is Fluent's model, while gettext expects the English text as the id and does not translate in the C locale). Catalogs `data/locale/<set>/<language>/sre.ftl` are embedded in the program by `i18n-embed` (`crates/sre-ui/src/i18n.rs`); code gets a text with `t!("production-taxes", credits = n)`, which checks at compile time (`i18n-embed-fl`) that the message exists in the English catalog and takes those arguments. Plurals use Fluent selectors with the CLDR rules (`{ $count -> [one] ... *[other] ... }`). The language follows `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG` (`fr_CA` falls back to `fr`); English fills any message a translation lacks. Numbers in texts are highlighted and grouped from 10,000 up by one formatter; names are highlighted by the caller. Two text sets: `original` (Amit Patel's wording, including strings hard-coded in `SRE.EXE`; the default) and `rewritten` (our own, the `sre-ui` feature `rewritten-text`); the set is chosen at build time and a test checks that both have the same messages and that no catalog uses an unknown message or variable. How to add a language: `TRANSLATING.md`. The original files are committed (decision of 2026-10-17); the `original` set stays separable from `rewritten`. Context: the author's documentation page says "If I had the source code, I'd give it out for free, but I don't have it anymore" (SRE-Documentation.html). |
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

Integers keep the widths of the original Borland 16-bit build:

| Borland | Remake |
|---|---|
| `char` (signed by default) used as a number | 8-bit signed |
| `unsigned char` | 8-bit unsigned |
| `int`, `short` | 16-bit signed |
| `unsigned int`, `unsigned short` | 16-bit unsigned |
| `long` | 32-bit signed |
| `unsigned long` | 32-bit unsigned |

- Widths come from the decompiled code (Ghidra reports exact operand sizes), not
  from guesses about the value range.
- Where the original's 16-bit arithmetic wraps around (an intermediate that
  overflows before being widened, compared or divided, or signed and unsigned
  16-bit values mixed so that Borland's conversions picked unsigned), the
  remake reproduces it explicitly, with a comment naming the original
  function address.
- Plain `+ - * /` is used where the original computed plainly: debug builds
  (and the tests) stop on an overflow, release builds wrap like the
  original's 32-bit arithmetic. Sums the original guards go through its
  money class (`docs/game/money.md`).
- Floating point: Borland used x87 80-bit intermediates; any formula whose
  result is rounded or truncated gets a unit test at its boundary values.

## Marking reverse-engineering guesses

The remake is written by hand from the decompiled output, and some readings
are uncertain (for example which string a 16-bit offset refers to, a field's
type, or a function's argument list). Every such guess carries a tagged comment
at the exact spot:

```
// RE-CHECK(<kind>): <what was guessed and why> [orig <seg:off>]
```

- `<kind>`: `string`, `type`, `width`, `signature`, `formula`, `flow`, `field`, ...
- `[orig seg:off]`: address in the Ghidra project of the flattened `SRE.EXE`, so
  the original instructions can be inspected.
- Searching the sources for `RE-CHECK` lists everything still to verify. Remove the tag once
  the behaviour is confirmed by testing.

Testing and fixing happen on the remake's readable code, not on the
intermediate decompiled C.

## Repository layout

- `crates/` — the Rust remake (`sre-core`: the game rules; `sre-store`: databases, paths, lock; `sre-ui`: texts, terminal, console)
- `tools/` — reverse-engineering scripts (`deoverlay.py`, Ghidra scripts)
- `docs/` — recovered specifications and design notes
- `data/` — original-free game data (e.g. `galaxy-names.txt`)
- `README.md`, `LICENSE` (MIT, for this repository's own tools and docs)
- `sre0994b/`, `re/` — original distribution and analysis outputs (committed)
