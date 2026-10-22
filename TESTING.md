# Testing the reverse-engineered rules in the original game

The game rules in `docs/game/` were read from the disassembly of SRE.EXE.
Many are tagged `RE-CHECK`: they still need to be confirmed by playing the
original game. Each such check is a GitHub issue with the
[`re-check`](https://github.com/formix/sre-re/labels/re-check)
label. This page explains how to set up the game, run a test and report the
result so that it can be compared with the documented formulas.

## 1. Setup

1. **Get the repository** and install DOSBox 0.74 (`sudo apt install dosbox`
   on Debian/Ubuntu). The game itself is already in `re/dosbox/game/`. The
   first time the game is started (by `re/dosbox/run.sh` or
   `tools/start-test.sh`), a fresh galaxy named "Test" is installed from
   `re/dosbox/galaxy/`; your empires and turns then stay on your machine
   (the game data is not committed).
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
3. **Playing outside a test:** `re/dosbox/run.sh` opens DOSBox on drive
   `C:` (the game directory). Type `SRE` to play as the last empire played,
   or `PLAY` to choose the empire: it asks for a name (a new name creates a
   new empire), then starts the game.
   - **A second empire** (for treaty, trade and attack tests): quit the
     game, type `PLAY` and enter a different name.
   - New empires are **protected** for their first turns: they cannot trade,
     attack or be attacked until protection ends. To end it at once
     (tests #5–#8), close DOSBox and run `tools/end_protection.py`.
4. **More turns today:** the game gives each empire a day's turns once a
   real day has passed. To start a new game day at once, close DOSBox and
   run `tools/next_day.py` (or `tools/next_day.py 3` for three days): it
   moves the galaxy's clocks back, which for the game is the same as the
   days passing (new turns, protection used up a day faster). Do not use
   `faketime` for this: the game would keep the fake date and give no
   turns until the real date catches up.
5. **Starting over with a fresh galaxy:** delete `re/dosbox/game/DATA`,
   `NEWS` and `BACKUP`; the template is installed again at the next start.
   (A real `SRE RESET` is not needed. If you ever run one, the original's
   Y2K bug requires a date before 12 December 1999:
   `faketime '1999-01-14' re/dosbox/run.sh`, then `SRE RESET`;
   `docs/original-bugs.md`.)
6. **Unregistered limits:** the bank (loans, bonds) and the lottery are
   disabled in this copy. Tests that need them say so.

## 2. Running a test

Read the issue's **Test** section (the **Prediction** is for reference
only: you do not need to judge the result). Then, from the repository
folder:

1. **Start the test:**

   ```
   tools/start-test.sh <issue#>
   ```

   DOSBox opens with the game started as the last empire you played (the
   first time, it asks for your empire name).
2. **Play all the test steps**, pressing **Ctrl+F5 on every screen that
   shows messages or numbers**, before pressing a key to continue (one
   screenshot per page when a screen scrolls). Play the whole test in one
   go, even over several turns or empires (to switch empire, quit the game,
   type `PLAY` and enter the other name).

   The game writes its files only when you quit it, not at the end of
   each turn. So when the Test section says **snapshot**, quit the game
   to the `C:\>` prompt and type `SRE` to continue: the copy is recorded
   automatically.
3. **When the test is over, quit the game and type `exit`** (or close the
   DOSBox window). The script then saves the result in one file,
   `re/samples/issue<#>.zip`, and opens the issue page and the folder
   holding the zip.
4. **Report:** drag the zip into a new comment on the issue (section 3).

That is all: the script records a copy in the background every time the
game writes its files (each time you quit it), picks up the screenshots by
date, and checks each copy. To start over, run
`tools/start-test.sh <issue#>` again.

Without the script (e.g. on Windows), zip the game's `DATA` and `NEWS`
folders before and after the test and attach those zips and the
screenshots instead.

## 3. Reporting the result

Post **one comment on the issue** with the template below and attach
`re/samples/issue<#>.zip` (drag it into the comment box). It holds the game
data before and after each step and the screenshots, so nothing else needs
to be attached or described.

````markdown
### Result

- **What I did:** (only what the screenshots cannot show, e.g. "fed
  people 900 of 1000 megatons, answered No to reconsider")
- **Anything unexpected:** ...

**Attachment:** issue<#>.zip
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
