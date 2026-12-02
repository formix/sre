# One turn (SRE 0.994b)

The turn driver is `1e7b:0731` (resident code, so its decompilation is
reliable; the steps it calls live in overlays and are reached through
stubs, resolved by `tools/disasm.py`). It runs these steps in order for the
current empire; field names refer to `docs/formats/empire.md`.

Most steps are followed by a call to `48cb:2454`, which adjusts the turn
counters (`+0x194`, `+0x196`) and `+0x1BA` (reset to 21); probably the
rollback when the player aborts the turn (`RE-CHECK(logic)`).

| # | Call site | Step | Function | Evidence |
|---|---|---|---|---|
| 1 | `079c` | empire status screen | `48cb:11be` | "Empire Status" |
| 2 | `07c8` | command ship builds itself: +5 while < 90 %, +3 while < 95 %, then +1, up to 100 (`buysell.md`) | `48cb:2488` | `+0x171` |
| 3 | `07d5` | **bank interest** (`bank.md`) | `48cb:2598` | uses `+0x19C` and Galaxy `+0x3BE` |
| 4 | `07eb` | trade deals and diplomacy messages (`diplomacy.md`) | `6e3e:1f14` | "from the trading file" |
| 5 | `07f3` | investments (`bank.md`) and delayed covert effects (`attacks.md`) | `4c47:32f1` | "You have no investments." |
| 6 | `0811` | reports / operations menu | `69d6:0777` | "ReportOut", "Operations Menu" |
| 7 | `0832` | status bar refresh (UI helper; the desertion messages belong to step 26) | `43df:0f44` | |
| 8 | `084c` | **production** (`production.md`) | `4629:0b58` | "megatons of food grown", "credits in taxes", "trade taxes on urban planets", "light cruisers were produced by your research planets" |
| 9 | `0870` | pirate event, research, overpopulation, weapon traders (`events.md`) | `6571:2459` | "Your research planets develop a Mothership carrier ..." |
| 10 | `0893` | short status summary (score, turns left, food) | `48cb:240a` → `48cb:14ec` | |
| 11 | `08bc` | **expenses** (`expenses.md`) | `5e47:0b9f` | "Your empire requires ... credits", "Pay everything automatically" |
| 12 | `08e6` | food market and feeding (`food.md`) | `512e:018b` | "your food planets do not produce enough", "Current quantity available" |
| 13 | `08fb`..`091d` | zero three per-turn counters (Empire int32 `+0x23B`, `+0x23F`, `+0x247`; also cleared daily) | `14f6:0267` | |
| 14 | `0940` | covert operations menu (`attacks.md`), only while the empire has agents (`+0x22B` > 0) | `409b:0a6d` | "Covert Operations", "Send spy", "Insurgent aid" |
| 15 | `0971` | Solar Bank (`bank.md`) | `3e40:0000` | "Welcome to <bank>" |
| 16 | `099b` | buy/sell (`buysell.md`) | `1af6:07dd` | "Soldiers", "Fighters", "Generals" |
| 17 | `09b2` | double agents (`attacks.md`): bribers lose the hold that exceeds the agents; with double agents, 1 time in 3 the "ALERT!  Double Agents" menu | `432e:006f` | "ALERT! Double Agents" |
| 18..20 | `09c1`..`0dc7` | **end-of-turn menu**: "Do you wish to [A]ttack, [T]rade, send a [M]essage, or [N]one?" until None: Trade (`6e3e:2429`, out of protection, resource `DS:aa0a`), send a Message (`58b5:1ce9`, `messages.md`), Attack (`508f:0121`; keys 1..9 go straight to an attack type). After an attack (the menu returns 1) Attack is no longer offered; with one choice left, "Do you wish to send an attack / trade / send a message". 0.993b: "the game asks the user whether they want to do attacks, trading, or messages at the end of each turn." | `1e7b:09c1` | |
| 21 | `0ddf` | end of turn: last-turn notice, income | `5f37:07ae` | "This is your last turn today."; reads money, `+0x1BC` |
| 22 | `0dfc` | **population** (`population.md`) | `5f37:0000` | "A net population change of"; uses population, state, urban planets |
| 23 | `0e0d` | **score**: `score -= score / 19; score += planets / 6 + population / (tax + 10)` (verified, `verification.md`) | `48cb:26b0` | |
| 24 | `0e1a` | Coordinator favor update (`civil-war.md`) | `48cb:2731` | `+0x1B0` |
| 25 | `0e30` | **civil war / riots**, Coordinator aid (`civil-war.md`) | `44e1:07cc` | "CIVIL WAR", "riots"; lost planets return to the Galaxy market |
| 26 | `0e44` | army effectiveness, desertions from unpaid military (`expenses.md`) | `44e1:0000` | "troops desert you" |
| 27 | `0e55` | **production drift**: each planet type's current production moves toward its base (verified, `production.md`) | `48cb:267c` → `14f6:02a6` | |
| 28 | `0eb6`, `0ec3` | release the game state and announce the day's Masters (nothing reaches the disk here, see below) | `5221:04f9`, `5221:052e` | "Today's Solar Master is", "Planet Master", Galaxy `+0x396..0x39A` |

Steps between `09c5` and `0d22` print the end-of-turn summary table
(`43df:0b60` asks y/n questions there).

**Interrupted turns** (observed in issue #11): a turn broken off in the
middle (Ctrl+C in DOSBox, after the status screen) was saved with its
production already applied, and the next session printed "Continuing
previously interrupted turn..." (`1e7b:0197`, test `+0x1BA > 1`) and went
on from the expenses, without producing again. Empire int16 `+0x1BA`
appears to hold the turn step reached (`RE-CHECK(field)`).

**When the files are written** (observed in DOSBox, 2026-10-21): during a
session the game keeps the galaxy in memory. Across a whole turn, and the
start of the next one, `EMPIRE.II`, `GALAXY.II`, `PIRATE.II` and
`SYSTEM.II` stayed byte for byte the same on disk; only `PLAYER.II` and the
message, trading, event and news files were rewritten. The four were
written together when the player left the game. `TRADING.II` is the
exception seen so far: a deal is written to it as soon as it is sent
(issue #7), so the partner can receive it while the sender still plays. A snapshot of a given
turn therefore needs the player to quit right after it.

## Next

The bold steps are transcribed in their own files but not yet checked
against a sample: that needs per-turn snapshots (save before and after
one turn, quitting the game right after it) to replay a turn and compare. The maintenance (between sessions) is in `maintenance.md`. Remaining:
the rest of the bank and buy/sell, attacks, covert operations, random
events and the hourly pirate update.
