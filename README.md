# sre

Reverse engineering of **Solar Realms Elite 0.994b** (Amit Patel, 1995), a
DOS BBS door game, toward a Rust remake that builds and runs on Linux:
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

Analysis done; the Rust remake is playable for the economy turn and the bank (`crates/`).

- **Data files:** the `.II` save format is decoded and verified on real
  files (signatures, encryption, record chain), with field layouts for
  the Empire, Galaxy, System, Player and Pirate records.
- **Game logic:** fully transcribed in `docs/game/`: the turn order,
  production, expenses, population, food and starvation, civil war, the
  bank and bonds, buying and selling, attacks, covert operations,
  diplomacy and trading, random events and the daily maintenance. Many
  rules are verified against the original (`docs/game/verification.md`,
  re-check issues; [TESTING.md](TESTING.md)).
- **Remake:** in Rust, under way, and playable: `sre reset` creates a
  galaxy, `sre` plays it. A turn has the status screen, production, the
  bill, the food market and feeding, Government Spending, population,
  score, the Coordinator, civil war and riots, and the army; the daily
  maintenance refills the turns, erases dead or inactive empires, draws
  the Super Daily Lottery, chooses the day's Masters, moves the interest
  rate and backs the galaxy up (`sre maint` runs it from cron). The Solar
  Bank takes deposits and gives loans, and sells Galactic Treasury Bonds
  and the bonds players offer. Empires sign, answer and break treaties,
  and trade soldiers, ships, agents, food and credits. They invade each
  other (allies send troops under defense pacts), ambush with guerillas,
  and use nuclear, chemical and psionic weapons, and send covert agents
  to spy, stir up insurgents, bomb food, frame, spread dissension,
  demoralize or take hostages. Nine pirate teams grow every hour, steal
  from empires and take in their revolting planets; empires raid them
  and spy on them. Each turn brings random events, research
  breakthroughs and weapon traders selling nuclear bombs, chemicals and
  psionic bombs.
  Empires write to each other, privately or in public posts, anonymously
  if they wish, and planted spies intercept their mail. At the end of each
  turn they choose to attack, trade or write.
  Agents can be bribed, and become double agents an empire may hunt.
  A daily newspaper reports the galaxy's events, ten days back.
  Not yet: packaging. An earlier, stopped C++ attempt is kept on the
  branch `wip/relations`.

Recovered values that are guesses are marked as such; in the remake's code
they carry `// RE-CHECK(<kind>): <why> [orig seg:off]` tags.

## Playing

Build with Rust 1.89 or newer and the SQLite development files
(`sudo apt install libsqlite3-dev` on Debian/Ubuntu), then create a galaxy
in a directory of your own and play it:

```
cargo build --release
export SRE_DATA_DIR=~/sre-data
target/release/sre reset          # answers the reset questions; Enter = default
target/release/sre                # plays as your Linux login
```

Each session runs the maintenance that is due (new turns, the lottery,
the day's Masters, backups in `$SRE_DATA_DIR/backup/`); `sre maint` runs
it without playing, e.g. from cron: `0 * * * * SRE_DATA_DIR=... sre maint`.

Without `SRE_DATA_DIR` the game uses the shared directory `/var/games/sre`,
where only root may reset galaxies (an installation for several players;
not packaged yet). `sre --help` lists the commands; a build with our own
wording instead of the original's: `cargo build --release --features
rewritten-text`.

## Layout

- `crates/`: the Rust remake (`sre`: the program; `sre-core`: the game
  rules, no I/O;
  `sre-store`: the galaxy databases, data paths and lock; `sre-ui`: the
  text catalogs, the terminal and the console prompts).
- `docs/DESIGN.md`: decisions for the Linux remake.
- `docs/formats/`: data file formats (`II.md`) and record layouts.
- `docs/game/`: game rules recovered from the code, starting at `turn.md`.
- `docs/original-bugs.md`: bugs in the original that the remake must not
  copy.
- `tools/`: the analysis toolchain (Python and Ghidra scripts).
- `data/`: data for the remake: galaxy names, and the text catalogs
  (`data/locale/<set>/<language>/sre.ftl`, Project Fluent).

## Galaxy database

Each galaxy is one SQLite file (`galaxies/<name>.db`), its schema in
`crates/sre-store/src/db.rs` (versioned, upgraded on open). Empires are
referred to by slot (0..24, letters A..Y). Solid lines are foreign keys;
dashed lines are references by slot or number that the schema does not
enforce. The `empire` and `galaxy` tables have about 60 and 28 columns:
only the main ones are shown.

```mermaid
erDiagram
    galaxy {
        int id PK "always 1"
        text name
        int last_daily
        int last_hourly
        int interest_rate
        int solar_master "slot"
        int planet_master "slot"
        int weapons_master "slot"
        int lottery_winner "slot"
        int newspaper
        int news_day
    }
    rng {
        int id PK "always 1"
        int state
        int increment
    }
    empire {
        int slot PK "0..24"
        text name
        text owner "login"
        int money
        int population
        int turn
        int turn_step
        blob intercepts "per slot"
        int bribed "bit per slot"
        blob covert_done "per operation"
        int last_news
    }
    empire_planets {
        int slot PK, FK
        int type PK "0..9"
        int count
        int base_production
        int current_production
    }
    empire_treaty {
        int slot PK, FK
        int other PK "slot"
        int kind
        int days_left
        int pending
    }
    bond {
        int id PK
        int holder "slot"
        int issuer_kind
        int issuer "slot"
        int count
        int due_time
    }
    deal {
        int id PK
        int sender "slot"
        int receiver "slot"
        int status
        int days_left
    }
    mission {
        int id PK
        int sender "slot"
        int target "slot"
        int framed "slot"
        int operation
        int success
    }
    notice {
        int id PK
        int recipient "slot"
        int sender "slot"
        int kind
        int time
    }
    message {
        int id PK
        int sender "slot"
        text from_name
        int anonymous
        int public
        int expires
        text body
    }
    message_recipient {
        int message PK, FK
        int slot PK
        int intercepted
    }
    message_dismissed {
        int message PK, FK
        int slot PK
    }
    pirate {
        int number PK "1..9"
        int first_word
        int second_word
        int color
        int credits
        int soldiers
    }
    pirate_planets {
        int number PK, FK
        int type PK
        int count
    }
    pirate_grudge {
        int number PK, FK
        int slot PK
        int grudge
    }
    news {
        int id PK
        int day
        int time
        int kind
        text a "names"
    }

    empire ||--o{ empire_planets : owns
    empire ||--o{ empire_treaty : "signs, per other empire"
    empire_treaty }o..|| empire : other
    galaxy |o..o| empire : "masters, lottery winner"
    empire ||..o{ bond : holds
    empire |o..o{ bond : issues
    empire ||..o{ deal : sends
    empire ||..o{ deal : receives
    empire ||..o{ mission : sends
    empire ||..o{ mission : "is targeted by"
    empire ||..o{ notice : reads
    empire ||..o{ message : writes
    message ||--o{ message_recipient : "is read by"
    message_recipient }o..|| empire : reader
    message ||--o{ message_dismissed : "is hidden by"
    message_dismissed }o..|| empire : reader
    pirate ||--o{ pirate_planets : holds
    pirate ||--o{ pirate_grudge : bears
    pirate_grudge }o..|| empire : against
```

`news` names the empires as text (they may be erased since), and `rng`
holds the galaxy's random number generator.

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
[`re-check`](https://github.com/formix/sre/labels/re-check).

## Translating

The game's texts are Project Fluent catalogs; adding a language needs no
Rust. See [TRANSLATING.md](TRANSLATING.md).

## License

The tools and documentation in this repository are released under the
[MIT License](LICENSE). This does not cover Solar Realms Elite itself
(`sre0994b/` and the original material under `re/`).
