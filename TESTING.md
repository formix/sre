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
   save the "before" state:

   ```
   tools/snapshot.sh <issue#> before
   ```

   This copies `DATA/*.II` and `NEWS/` to `re/samples/issue<#>-before/` and
   makes `re/samples/issue<#>-before.zip`. Without the script (e.g. on
   Windows), zip the game's `DATA` and `NEWS` folders yourself and name the
   file `issue<#>-before.zip`.
3. Start the game and play **only what the test describes**, usually one
   turn. Write down every message and number the test mentions, exactly as
   shown. Take screenshots of the important screens: in DOSBox, **Ctrl+F5**
   saves a PNG in `re/dosbox/capture/`.
4. Quit SRE and save the "after" state:

   ```
   tools/snapshot.sh <issue#> after
   ```

5. If the test spans several turns or empires, take one snapshot per step
   and name them in order: `tools/snapshot.sh 5 after-A`,
   `tools/snapshot.sh 5 after-B`, ...

## 3. Reporting the result

Post **one comment on the issue** with the template below and attach the
files (drag them into the comment box; GitHub accepts `.zip` and `.png`).
Text is the most useful part: type the messages exactly as shown, numbers
included. Screenshots back the text up; the zips let the result be checked
field by field.

````markdown
### Result

- **Empire name(s):** ...
- **Game turn / day:** ... (from the status screen)
- **What I did:** (the exact choices and amounts, e.g. "fed people 900 of
  1000 megatons, army 50 of 50; answered No to reconsider")

**Messages and numbers seen** (copied exactly):
```
N million people were killed in the riots.
...
```

**Attachments:** issue<#>-before.zip, issue<#>-after.zip, screenshots
(say which screen each shows)

**Anything unexpected:** ...
````

If you cannot attach files, the text alone is still valuable: give the
values shown on the status screen before and after the turn (money, food,
population, soldiers, planets, army effectiveness, score).

## 4. What happens next

The maintainer runs the analysis with Claude Code on the attached
snapshots: they are decoded (`tools/ii_decode.py`, `tools/check_turn.py`)
and compared with the documented formulas and the prediction. Then, for
each difference, the maintainer decides either to **fix** the
documentation (the reverse-engineered rule was wrong) or to **accept** it
as an intended difference of the C++ port. The decision and its reasons
are posted as a comment on the issue, the documentation and the
`RE-CHECK` tags are updated (`docs/game/verification.md` records what was
verified), and the issue is closed.
