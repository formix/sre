# sre

A Linux remake, in Rust, of **Solar Realms Elite 0.994b**
([Amit Patel](https://github.com/amitp), 1995), the DOS BBS door game of
galactic empires. It plays standalone (no BBS needed) in a terminal: your Linux login is your player name, several
players share galaxies through a common data directory, and one
installation can hold several galaxies.

The original source code is lost; its author writes on his
[documentation page](http://www-cs-students.stanford.edu/~amitp/Articles/SRE-Documentation.html)
that he would give it out for free if he still had it. The game's data
formats and rules were therefore recovered from the executable, and the
remake is built on them (see [Reverse engineering](#reverse-engineering)
below).

## Installing and playing

Releases are on the [Releases page](https://github.com/formix/sre/releases):
one static program for Linux on x86_64 or aarch64 (ARM), with SQLite and
the texts built in, so nothing else needs to be installed. The current
release is **0.994c**, the remake's first, named after the original's
0.994b.

Every installation below except "for yourself only" is a **shared
installation**: each user of the machine plays with their own login, the
galaxies live in `/var/games/sre`, the program is setgid `games` so that
players can write the galaxies without owning them, and only root may
create or reset a galaxy (`docs/DESIGN.md`, "Shared data").

### From the .deb package (Debian, Ubuntu and derivatives)

Download `sre_0.994c_amd64.deb` (most PCs) or `sre_0.994c_arm64.deb` (ARM)
from the release, then:

```
sudo apt install ./sre_0.994c_amd64.deb
sudo sre reset                    # as root: create a galaxy
sre                               # any user: play it
```

If apt prints "Notice: Download is performed unsandboxed as root as file
... couldn't be accessed by user '_apt'", the package still installed
fine: apt only means it could not read the file as its own `_apt` user
(your home folder is private). To avoid the notice, install from `/tmp`
(`cp sre_0.994c_amd64.deb /tmp/ && sudo apt install /tmp/sre_0.994c_amd64.deb`)
or use `sudo dpkg -i sre_0.994c_amd64.deb`.

The package installs `/usr/bin/sre`, creates `/var/games/sre` and adds
the hourly maintenance in `/etc/cron.d/sre`. `sudo apt remove sre`
removes the program; the galaxies stay in `/var/games/sre`.

### From the archive (any Linux)

Download `sre-0.994c-x86_64-linux.tar.gz` (or `-aarch64-`) from the
release, then:

```
tar xzf sre-0.994c-x86_64-linux.tar.gz
cd sre-0.994c-x86_64-linux
sudo ./install.sh                 # shared installation, in /usr/local/bin
sudo sre reset                    # as root: create a galaxy
sre                               # any user: play it
```

`install.sh` creates the `games` group if the system lacks it, sets up
`/var/games/sre` and the hourly maintenance in `/etc/cron.d/sre`
(`--no-cron` leaves it out). `sudo ./install.sh --uninstall` removes the
program and keeps the galaxies.

**For yourself only**, without root: `./install.sh --user` copies the
program to `~/.local/bin`, and your galaxies go in a directory of your own:

```
export SRE_DATA_DIR=~/sre-data    # e.g. in ~/.profile
sre reset                         # create a galaxy
sre                               # play it
```

Friends with an account on the same machine can play your galaxies if
they can write that directory.

The release's `SHA256SUMS` checks the downloads:
`sha256sum -c SHA256SUMS --ignore-missing`.

### From source

You need Rust 1.89 or newer ([rustup](https://rustup.rs/)) and the SQLite
development files (`sudo apt install libsqlite3-dev` on Debian/Ubuntu,
`sudo dnf install sqlite-devel` on Fedora):

```
git clone https://github.com/formix/sre
cd sre
cargo build --release
```

The program is `target/release/sre`. Play it for yourself with
`SRE_DATA_DIR` as above, or install it for every user like the archive
does:

```
sudo install -o root -g games -m 2755 target/release/sre /usr/local/bin/sre
sudo chmod 2755 /usr/local/bin/sre    # install may drop the setgid bit
sudo install -d -o root -g games -m 2775 /var/games/sre
```

(`sudo groupadd --system games` first if your system has no `games`
group.) To build the release files yourself, a static program with SQLite
compiled in, the archive and the `.deb`: install `musl-tools` and the
Rust target (`rustup target add x86_64-unknown-linux-musl`), then run
`packaging/package.sh`; the files land in `dist/`.

### Playing

`sre` plays the only galaxy, or asks which one; `sre NAME` plays a galaxy
by name and `sudo sre reset NAME` creates one, so an installation can hold
several. `sre --help` lists the commands. The first session in a galaxy
creates your empire, named as you choose and tied to your login.

One player at a time plays a given galaxy, as in the original: a second
player is told who is playing since when, and may wait for the galaxy to
be free. Different galaxies can be played at the same time.

The game has been played on Linux by the maintainer, but not yet in real
multiplayer games, with several players sharing a galaxy on one machine.
If you can organize one, see
[Testing a multi-user installation](#testing-a-multi-user-installation).

### Environment variables

| Variable | Default | Effect |
| --- | --- | --- |
| `SRE_DATA_DIR` | `/var/games/sre` | The directory that holds the galaxies (`galaxies/`, `backup/`). |
| `SRE_MODEM_SPEED` | `0` (full speed) | Slows the output down to a modem's speed, in bits per second. |

`SRE_MODEM_SPEED` brings back the feel of a BBS reached by modem. It takes
any speed (300, 1200, 2400, 9600, 14400, 28800, 56000…); each character
counts 10 bits (a start bit, 8 data bits and a stop bit), so 2400 bit/s
prints 240 characters per second. Unset or `0`, the game prints at full
speed; a value that is not a number is reported and ignored.

```
SRE_MODEM_SPEED=2400 sre          # 240 characters per second
export SRE_MODEM_SPEED=9600       # e.g. in ~/.profile: 960 characters per second
```

As on a real modem, Ctrl+C is read once a screen has been sent.

### Maintenance

Each session first runs the maintenance that is due: the day's new turns,
the Super Daily Lottery, the day's Masters, the interest rate, the pirates
and a daily backup of the galaxy (in `backup/` beside `galaxies/`). The
`.deb` and `install.sh` also run it every hour from cron, so that the
clock keeps moving in a galaxy nobody plays for a while; `sre maint`
skips a galaxy that is being played. For your own galaxies, add it to
your crontab:

```
17 * * * * SRE_DATA_DIR=$HOME/sre-data $HOME/.local/bin/sre maint
```

### Texts and languages

The default build uses Amit Patel's original wording. A build with our own
rewritten texts: `cargo build --release --features rewritten-text`. The
texts are Project Fluent catalogs and the game follows `LANG`; adding a
language needs no Rust ([TRANSLATING.md](TRANSLATING.md)).

## What the remake plays

The whole game: a turn has the status screen, production, the bill, the
food market and feeding, Government Spending, population, score, the
Coordinator, civil war and riots, and the army. The Solar Bank takes
deposits, gives loans and sells Galactic Treasury Bonds and the bonds
players offer. Empires sign, answer and break treaties, trade soldiers,
ships, agents, food and credits, invade each other (allies send troops
under defense pacts), ambush with guerillas, and use nuclear, chemical and
psionic weapons. Covert agents spy, stir up insurgents, bomb food, frame,
spread dissension, demoralize and take hostages; they can be bribed and
become double agents. Nine pirate teams grow every hour, steal from
empires and take in their revolting planets. Each turn brings random
events, research breakthroughs and weapon traders. Empires write to each
other, privately or publicly, anonymously if they wish, and planted spies
intercept their mail. A daily newspaper reports the galaxy's events, ten
days back. Everything is unlocked: no registration, no nag screens.

The remake fixes the original's bugs instead of copying them
(`docs/original-bugs.md`), among them the Y2K bug that refuses any galaxy
reset after 12 December 1999; all times are 64-bit and work past 2038.

### Not done yet

- **Real multiplayer games:** the game has been played on Linux by the
  maintainer, but several players have yet to share a galaxy on one
  machine over days.
- **Packages for other systems:** there is a `.deb` and an archive with an
  install script, but no `.rpm` and no distribution repository.
- **The instant "Pick-5 Lottery"** offered at the start of a session in
  the original is not in the remake (the Super Daily Lottery is).
- **Unconfirmed values:** about 65 recovered values that are best readings
  of the code rather than checked facts are tagged in the source as
  `// RE-CHECK(<kind>): <why> [orig seg:off]`. Some rule files in
  `docs/game/` say they were not yet checked against data saved by the
  original. None of these has an open issue; they are candidates for
  [testing against the original](#testing-the-rules-against-the-original).

## Reverse engineering

### Status

The reverse engineering is complete: the data formats and the game logic
are recovered, and the remake implements them.

- **Data files:** the original's `.II` save format is decoded and verified
  on real files (signatures, encryption, record chain), with field layouts
  for the Empire, Galaxy, System, Player and Pirate records
  (`docs/formats/`).
- **Game logic:** fully transcribed in `docs/game/`, starting at
  `turn.md`: the turn order, production, expenses, population, food and
  starvation, civil war, the bank and bonds, buying and selling, attacks,
  covert operations, diplomacy and trading, random events, messages, the
  news and the daily maintenance. Many rules were verified by playing the
  original in DOSBox and comparing its saved data with the formulas
  (`docs/game/verification.md`); all eleven
  [`re-check`](https://github.com/formix/sre/issues?q=label%3Are-check)
  issues opened so far are closed.

### History

1. **Analysis.** The work was done with [Claude](https://claude.com/claude-code)
   (Anthropic's Claude Code agent) and
   [morluto/rea](https://github.com/morluto/rea) ("Reverse engineer
   anything with agents, from app behavior down to native binaries"). REA
   ran the first analysis of `SRE.EXE` through its Ghidra provider; the
   full export then ran [Ghidra](https://ghidra-sre.org/) headless
   directly (`tools/export.sh`). The small tools in `tools/` were written
   along the way: overlay flattening, string and call annotation,
   disassembly and `.II` decoding.
2. **Formats and rules.** The save files were decoded first, then each
   part of the game was read from the disassembly and written down in
   `docs/game/`, with guesses marked as such.
3. **Verification.** Rules were checked against the real game: a test is
   played in DOSBox, the data saved before and after is decoded and
   compared with the documented formula, and the documentation is fixed
   or the difference accepted ([TESTING.md](TESTING.md)).
4. **A C++ remake** was started, then stopped in favour of Rust; it is
   kept on the branch `wip/relations`.
5. **The Rust remake** was then written in fifteen steps, from the
   economy turn to the bank, trading and diplomacy, attacks, covert
   operations, pirates and events, messages, double agents and the news.

### Tools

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

### Original files and analysis data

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

## Contributing by testing

### Testing a multi-user installation

This is the most useful help right now: real multiplayer games, with
several people playing the same galaxy, each with their own account. You
need a Linux machine where you can use `sudo` and at least two user
accounts (a virtual machine or a container is fine for a first check, but
real players over several days are best).

1. Install the latest release, from the
   [.deb](#from-the-deb-package-debian-ubuntu-and-derivatives) or the
   [archive](#from-the-archive-any-linux) with `sudo ./install.sh`, and
   create a galaxy with `sudo sre reset`.
2. Check, and note what happens:
   - Each user can start `sre`, create an empire under their own login and
     play turns. Nobody needs to be in the `games` group.
   - The files under `/var/games/sre` (`galaxies/`, the `.lock` files,
     `backup/`) stay group `games` and group-writable, whoever created
     them, and a user cannot write them outside the game.
   - While one user plays, a second one running `sre` is told who is
     playing since when; waiting works, and Ctrl+C gives up cleanly.
   - Two users playing two different galaxies at the same time both work.
   - A non-root user cannot run `sre reset` on the shared directory.
   - Interactions between players: treaties, trades, attacks, covert
     operations and messages sent by one user are seen by the other on
     their next session.
   - The hourly `sre maint` from `/etc/cron.d/sre` runs while nobody
     plays (new turns appear), skips a galaxy in play, and leaves the
     files usable by everyone.
   - A session broken off (closed terminal, Ctrl+C, `kill`) leaves the
     galaxy unlocked and resumes the interrupted turn next time.
3. Report what you found in a
   [new issue](https://github.com/formix/sre/issues/new): your
   distribution, the release (`sre --version`) and how you installed it, what worked, and for anything that
   failed the exact commands, messages and `ls -l` of the files involved.

Bugs found while simply playing are welcome the same way.

### Testing the rules against the original

The recovered rules can still be checked by playing the original game in
DOSBox (a copy is in `re/dosbox/`) and comparing its saved data with the
documented formulas. [TESTING.md](TESTING.md) explains the setup, how to
run a test with `tools/start-test.sh` and how to report it; checks are
filed as issues labelled
[`re-check`](https://github.com/formix/sre/labels/re-check).

### Translating

See [TRANSLATING.md](TRANSLATING.md).

## For developers

### Layout

- `crates/`: the Rust remake (`sre`: the program; `sre-core`: the game
  rules, no I/O; `sre-store`: the galaxy databases, data paths and lock;
  `sre-ui`: the text catalogs, the terminal and the console prompts).
- `docs/DESIGN.md`: decisions for the Linux remake.
- `docs/formats/`: data file formats (`II.md`) and record layouts.
- `docs/game/`: game rules recovered from the code, starting at `turn.md`.
- `docs/original-bugs.md`: bugs in the original that the remake must not
  copy.
- `tools/`: the analysis toolchain (Python and Ghidra scripts).
- `packaging/`: the release files: `package.sh` builds the archive and the
  `.deb`, `install.sh` goes in the archive.
- `data/`: data for the remake: galaxy names, and the text catalogs
  (`data/locale/<set>/<language>/sre.ftl`, Project Fluent).

The checks CI runs: `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test --workspace` (`.github/workflows/ci.yml`).

### Making a release

The Cargo version is semver; the release name puts the patch number as a
letter, in the original's style: Cargo `0.994.3` is release `0.994c`,
which `sre --version` prints. To publish one, set `version` in
`Cargo.toml`, commit, and push the matching tag:

```
git tag v0.994c
git push origin v0.994c
```

`.github/workflows/release.yml` then runs the tests, builds the programs,
archives and `.deb` packages for x86_64 and aarch64
(`packaging/package.sh`), checks that the tag matches `sre --version`, and
publishes them as a GitHub Release with `packaging/release-notes.md`.

### Galaxy database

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

## Credits

Solar Realms Elite was written by Amit Patel in the 1990s. He is on
GitHub as [amitp](https://github.com/amitp), and today writes about game
programming at [Red Blob Games](https://www.redblobgames.com/). His
[documentation page](http://www-cs-students.stanford.edu/~amitp/Articles/SRE-Documentation.html)
tells the game's story. This remake would not exist without his game; it is an unofficial fan
project, not endorsed by him.

## License

The remake, the tools and the documentation in this repository are
released under the [MIT License](LICENSE). This does not cover Solar
Realms Elite itself (`sre0994b/` and the original material under `re/`),
which is Amit Patel's work.
