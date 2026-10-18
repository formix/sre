# Testing the reverse-engineered rules in the original game

The game rules in `docs/game/` were read from the disassembly of SRE.EXE.
Many are tagged `RE-CHECK`: they still need to be confirmed by playing the
original game. Each such check is a GitHub issue with the
[`re-check`](https://github.com/formix/sre-re/labels/re-check)
label. This page explains how to set up the game, run a test and report the
result so that it can be compared with the documented formulas.

## 1. Setup

1. **Get the repository** and install DOSBox 0.74 (`sudo apt install dosbox`
   on Debian/Ubuntu). The game itself is already in `re/dosbox/game/`.
2. **Start DOSBox** with `re/dosbox/run.sh` (it works from any directory
   and uses `re/dosbox/dosbox.conf`, which mounts the game with a relative
   path). If the window is too small or too large, create
   `re/dosbox/dosbox.local.conf` (not committed) with your size, keeping a
   4:3 ratio:

   ```
   [sdl]
   windowresolution=1200x900
   ```

   Alt+Enter toggles full screen.
3. **Start the game.** DOSBox opens on drive `C:` (the game directory). Type
   `SRDOOR LOCAL`, then enter a name. That name is your empire.
   - **A second empire** (for treaty, trade and attack tests): quit, run
     `SRDOOR LOCAL` again and enter a different name.
   - New empires are **protected** for their first turns: they cannot trade,
     attack or be attacked until protection ends.
4. **Resetting the galaxy** (only if the test asks for a fresh galaxy): the
   original has a Y2K bug, so the reset must run with a date before
   12 December 1999: `faketime '1999-01-14' re/dosbox/run.sh`, then
   `SRE RESET`.
   Playing afterwards works with the real date (`docs/original-bugs.md`).
5. **Unregistered limits:** the bank (loans, bonds) and the lottery are
   disabled in this copy. Tests that need them say so.

## 2. Running a test

1. Open the issue and read **Test**. The **Prediction** is there for
   reference only: you do not need to judge whether the result matches it,
   just report what the game did.
2. **Quit SRE** (the data files are written at the end of each turn), then
   start the test:

   ```
   tools/snapshot.sh <issue#> before
   ```

   This saves the game data and forgets any earlier run of the same issue.
3. Start the game (`re/dosbox/run.sh`) and play **only what the test
   describes**, usually one turn. **Press Ctrl+F5 on every screen that shows
   messages or numbers**, before pressing a key to continue; when a screen
   fills up and scrolls, take one screenshot per page. There is no need to
   copy any text by hand or to rename anything.
4. Quit SRE and save the result:

   ```
   tools/snapshot.sh <issue#> after
   ```

   It saves the game data and picks up, by date, the screenshots taken
   since the previous snapshot (older ones in `re/dosbox/capture/` are
   ignored).
5. **Tests with several steps** (several turns or empires): repeat steps
   3 and 4, running `tools/snapshot.sh <issue#> after` once after each
   step. The steps are numbered automatically (`after-1`, `after-2`, ...).

Everything ends up in **one file, `re/samples/issue<#>.zip`**, ready to
attach. Without the script (e.g. on Windows), zip the game's `DATA` and
`NEWS` folders before and after the test and attach those zips and the
screenshots instead.

## 3. Reporting the result

Post **one comment on the issue** with the template below and attach
`re/samples/issue<#>.zip` (drag it into the comment box). It holds the game
data before and after each step and the screenshots, so nothing else needs
to be attached or described.

````markdown
### Result

- **Empire name(s):** ...
- **Game turn / day:** ... (from the status screen)
- **What I did:** (the exact choices and amounts, e.g. "fed people 900 of
  1000 megatons, army 50 of 50; answered No to reconsider")

**Attachment:** issue<#>.zip

**Anything unexpected:** ...
````

If you cannot attach the zip, screenshots alone are still valuable;
include one of the status screen before and one after the turn.

## 4. What happens next

The maintainer runs the analysis with Claude Code on the attached zip:
the screenshots are read for the messages and numbers, and the snapshots
are decoded (`tools/ii_decode.py`, `tools/check_turn.py`)
and compared with the documented formulas and the prediction. Then, for
each difference, the maintainer decides either to **fix** the
documentation (the reverse-engineered rule was wrong) or to **accept** it
as an intended difference of the C++ port. The decision and its reasons
are posted as a comment on the issue, the documentation and the
`RE-CHECK` tags are updated (`docs/game/verification.md` records what was
verified), and the issue is closed.
