# WIP: step 12, random events and pirates (paused 2026-10-24)

Uncommitted on main before this branch: nothing. Step 11 (`5df6c53`) is on main.

## Done
- `crates/sre-core/src/pirate.rs` (NOT yet in `lib.rs`; its test
  `teams_grow_every_hour_up_to_their_caps` must be updated to the
  once-per-run growth): teams, names (19 x 17 words, random start and
  stride), colors `DS:2e3c`, net worth, hourly growth, the pick for
  events weighted by grudges.

## Verified from the disassembly (fix the docs with these)
- Growth `4b5f:034a` (maintenance.md table is wrong in places): soldiers
  rnd(100)+S*5/10; fighters rnd(100)+S*4/10; heavy rnd(100)+S/10; stations
  rnd(100)+S*4/10; carriers, generals rnd(10)+S*2/10 (cap n*300); agents
  rnd(10) (cap n*500); food rnd(30)+F*6; credits as documented; agents
  += G*2 while < n*10000. Grows when now - stamp >= 3600 and stamps `now`:
  ONE growth per maintenance run, not one per elapsed hour.
- Pirate `+0xD4` is int16[25], a grudge per empire slot (pirate.md says one
  int16). Raised by 1 for the attacker's slot (Empire +0x00) on each won
  raid (`5fdf:131f`); lowered at `6571:00a5`.
- Raid `5fdf:0297`: team chosen from a "Pirate Teams" menu (`5fdf:0000`;
  "No pirate teams have been created."). Credits prompt MAX = money/10?
  (`5fdf:0313`, check). No score/protection gate: `5fdf:0de6` is the
  plunder divisor (attacks.md and pirate.md are wrong on that).
  Battle constants as in attacks.md (checked).
  Outcome score: -1 per pirate type (soldiers, fighters, heavy) > 0, +1
  per own type > 0; per type -1 if pirate > own, +1 if pirate < own,
  -1 if own*2 < pirate, +1 if pirate*2 < own; then -5 if
  pirate(F*2+S+H*13) > own(same) else +5. Win if score > 0.
  Win: rnd(13)==0 RaidWar screen; d as documented (score>3,>6,>9 each -1,
  min 2); planets min(p/d,100); attacker gets soldiers, fighters,
  generals, heavy, carriers, stations, agents each /d, and ALL food and
  credits (credit via 18ec:00b3); grudge +1; pirate loses each /d, food
  and credits to 0. Text: "You lost <list>, and you slaughtered (>10) /
  crushed (>8) / humiliated (>5) / defeated the <pirate>." "You captured
  <list>." Loss: "You lost <list>; you were unable to defeat the
  <pirate>." News lines (" raided ", " attempted to raid ... but
  failed.") wait for the news step.
- Strings DS:7304..748e (raid), event strings around "under the
  leadership of" (see events.md table, all present in SRE.EXE).
- RESEARCH.DAT: 41 records decoded fine (struct <hihhi, msg at 0x0E with
  ^\XX color codes to strip).
- Disaster event (6571:1d2e..): rnd(90)==0, planets > 90, turn > 0: per
  type loss = rnd(count / 179?) (0xb3 pushed, check), kinds by rnd(9)
  jump table 6571:22d6 (tear in space-time, supernova, hungry sysop,
  nebular collapse, BBS crash, black hole, inter-planetary warfare,
  planet eater, Federation starship, captured by pirate). Not in
  events.md yet: transcribe.

## Next
1. Add pirate.rs to lib.rs, store (schema v7: pirate table), create at
   reset, grow in run_hourly.
2. Raid + Spy on Pirates in attack.rs / attacks.rs.
3. Events (turn step 9): research, mothership, overpopulation, weapon
   traders, random events 1..18 + disaster; texts in both ftl files.
4. Docs: maintenance.md, pirate.md, attacks.md, events.md fixes; README.
