# Verification against the original

Formulas in this directory were transcribed from the disassembly. This
file records which ones were checked against data saved by the real game
(SRE 0.994b in DOSBox), and how.

## Samples

| Snapshot | What happened before it |
|---|---|
| `reset1` | `SRE RESET` |
| `turn5` | one empire ("Gregorious") created and 5 turns played, with purchases |
| `turn6` | exactly one more turn after `turn5` (with purchases: 57 supply planets bought) |
| `issue3` | issue #3: one turn buying 50 megatons of food (no selling); expenses and feeding fully paid |
| `issue9` (1st run) | issue #9 (meant for selling, but 20 megatons were bought): a new second empire's first turn, all bills paid, people fed |
| `issue9` (2nd run) | issue #9: the second empire's next turn, 20 megatons sold, all bills paid, people fed |
| `issue2` | issue #2: the second empire's next turn, people fed in full, army given 1 of 2 megatons, all bills paid automatically |
| `issue11` (1st run) | issue #11: the second empire at 81 % effectiveness; the half payment was undone by "reconsider: Yes" and an automatic payment; the next turn was broken off with Ctrl+C |
| `issue11` (2nd run) | issue #11, after `next_day.py`: the interrupted turn resumed with the army given 3 of 7 megatons; quit; next session's turn paying 150 of the 300-credit effectiveness line |
| `issue10` | issue #10: the second empire, two turns in one session: army given 5 of 11 megatons, then everything paid and fed |
| `issue5` | issue #5: both empires out of protection (`tools/end_protection.py`); the second empire proposes a Custom Treaty (14 days, 10 % soldiers, 10 % cruisers) to the first, which accepts on its turn; the second plays its next turn |
| `issue7` | issue #7: the second empire sends 2000 food and 400 soldiers for 20,000 credits (quit); the first accepts on its turn (quit); the second plays its next turn |
| `issue6`, `issue6-2`, `issue6-3` | issue #6: second breaks its Custom Treaty with test (14 days) and tries to attack test before test plays (two days), then test plays a turn and second tries again |
| `issue8` | issue #8: a third empire (200 soldiers, 56 heavy cruisers) has a Custom Treaty 50 % / 10 % with test; second invades test twice (300 soldiers, 300 fighters, 50 light and 40 heavy cruisers), the first time before the ally had seen the acceptance |
| `issue1` | issue #1: one turn feeding 54 of 60 megatons to the people (159 M), answering No to reconsider; 129 planets bought; protection still on |

Snapshots live in `re/samples/` (not committed: they are produced by the
original game). `tools/ii_decode.py` decodes and verifies them.

## Results

| Formula | Check | Result |
|---|---|---|
| Empire starting values (`docs/formats/empire.md`) | `reset1`, all 25 slots | exact |
| Net worth (`docs/formats/empire.md`) | `turn5` vs `SRESCORE.TXT` | exact (3900) |
| Planet total | `turn5` vs `SRESCORE.TXT` | exact (357) |
| Supply planet output, all six units (`production.md`) | `turn5` → `turn6` | exact (+44, +33, +25, +3, +2, +3) |
| Light cruisers from research planets | `turn5` → `turn6` | exact (+15) |
| Pollution (+ petroleum planets − anti-pollution) | `turn5` → `turn6` | exact (+114) |
| Research points | `turn5` → `turn6` | exact (+135) |
| Food grown − people's and army's needs (`production.md`, `food.md`) | `turn5` → `turn6` | exact (2427 − 387 − 4 = 2036); the army's need uses soldiers after production |
| Population (`population.md`) | `turn5` → `turn6` | +249, inside the formula's range for this turn (+246..+285 over the 100 possible draws; births and deaths are random) |
| Taxable income | `turn5` → `turn6` | 668, consistent with a tourism roll inside its random range |
| Production drift (`production.md`, step 27) | `turn5` → `turn6` | exact for all types (Ore 2447, Tourism 3019, Education 33, Food 47, Urban 204) |
| Starvation riot (`food.md`, `civil-war.md` insurgents branch) | `issue1` | exact: `+0x223` = 159 × 6 / 60 = 15, flag bit 1 set; riot 15 × 100 / 316 = 4 % (population after growth); 12 M people killed (304 left), planets Tourism 1, Food 2, Research 1, Urban 1 (5), 4 of 106 heavy cruisers (rounded down), violence 0 → 1, "inconsequential" |
| Food needs, buy price, buy maximum, purchase (`food.md`) | `issue3` | exact: needs 304 × 38 / 100 = 115 and 46 × 3 / 100 = 1; price 85 − (70000 + 2379 surplus) / 2000 = 49; MAX = 124,763 / 49 = 2546; money − 2450, market 70000 → 69950, food 48 + 2447 + 50 − 116 = 2429 |
| Coordinator treasury share of food purchases and donations (`food.md`, `expenses.md`) | `issue3` | exact: + 2450/1000 + 5505/1000 + 607/1000 = +7 (9973 → 9980) |
| Food buy price, second point (`food.md`) | `issue9` (1st run) | exact: surplus 53 − 15 = 38; 85 − (69950 + 38) / 2000 = 51; MAX = (99,801 − 27,280) / 51 = 1421; money 71,501, market 69,930, food 73 |
| Coordinator allowance (`civil-war.md`) | `issue9` (1st and 2nd run) | exact: 9980 / 300 = 33 at turn -20, `+0x19A` -20 → -15; treasury 9980 − 33 + 1020/1000 = 9948 |
| Food sell price and sale (`food.md`) | `issue9` (2nd run) | exact: needs 120 × 38 / 100 = 45 and 39 × 3 / 100 = 1; surplus 2326 − 46 = 2280; buy 85 − (69930 + 2280) / 2000 = 49, sell 49 / 2 = 24; MAX = stock 2326; market 69930 → 69950; food 58 + 572 + 1696 − 20 − 46 = 2260. No allowance (turn -19 < `+0x19A` -15) |
| Birthday food event (`events.md` #9) | `issue9` (2nd run) | 1696 megatons of cheese, inside `rnd(5000)` |
| Hungry army (`food.md`, `expenses.md` step 26) | `issue2` | exact: need 78 × 3 / 100 = 2, gave 1; `+0x1C5` = −(39 × 1 / 2) = −19, flag bit 3 set, `+0x1C6` = 0; effectiveness 100 → 81; no unit lost (all rose with production) |
| Army effectiveness bill line (`expenses.md`) | `issue11` (1st run) | exact: upkeep (108×30 + 148×15 + 8×75 + 10×50 + 14×30) / 10 + 17 = 715; 715 / 100 × 19 = 133 (division first); full payment 81 → 100 |
| Hungry army, second point (`food.md`) | `issue11` (2nd run) | exact: need 236 × 3 / 100 = 7, gave 3; −(39 × 4 / 7) = −22; 100 → 78 |
| Buying back army effectiveness (`expenses.md`) | `issue11` (2nd run) | exact: upkeep (226×30 + 313×15 + 18×75 + 22×50 + 44×30) / 10 + 17 = 1541; gap min(22, 20) = 20; bill 1541 / 100 × 20 = 300; paid 150 at 300 / 20 = 15 per point → +10, 78 → 88 |
| Shortfall cleared between sessions | `issue11` (2nd run) | `+0x1C5` = −22 saved after the hungry turn, 0 in the next session: no second drop (88 kept). Within one session: #10 |
| Shortfall within a session (suspected bug, `expenses.md`) | `issue10` | ruled out: turn 1 88 → 100 (paid, gap 12) → 79 (−39 × 6 / 11 = −21); turn 2 79 → 99 (paid, gap capped at 20), no second −21; `+0x1C5` = 0 at the end |
| Treaty proposal storage (`diplomacy.md`) | `issue5` | exact: after the proposal, only the receiver's entry for the proposer changes: kind 7, 14 days, 10/10, status 1; after acceptance both entries hold kind 7, 14 days, 10/10, status 3 in the proposer's entry and 0 in the receiver's; after the proposer's next turn ("test accepts the Custom Treaty (10%/10%).") status 0. Which 7-bit field is soldiers and which cruisers is not settled (both 10) |
| Trade deal (`diplomacy.md`) | `issue7` | exact: carriers ceil(400 / 500) + ceil(2000 / 10000) = 2; sender soldiers 698 → 298 at once, `+0x16C` = value 400; receiver soldiers 96 + 400 + 50 produced = 546; sender's next bill 168 × (3 + 1000) + 7191 military + 357 × 15 donation = 181,050 balances only with the 20,000 credits received. Difference: the sender's `+0x16C` fell to 0 at the acceptance (doc expected the receiver's to change) |
| Planet bill with inflation (`expenses.md`) | `issue1`, `issue3`, `issue7`, `issue11` | exact: planets × (turn + 1000), e.g. 61 × 982 = 59,902, 132 × 983 = 129,756, 168 × 985 = 165,480 (this galaxy has inflation on) |
| Breaking a treaty and attacking (`diplomacy.md`, `attacks.md`) | `issue6`..`6-3` | as documented: break stored as status 4 in the partner's entry, treaty kept until the partner plays; attack refused meanwhile; partner sees "second has dishonorably broken a treaty with you!", both entries zeroed (kind, 13 days left, 10/10 %), attack then allowed. No "Do you wish to continue" with No Relations (doc corrected) |
| Allies' help and loss sharing (`attacks.md`) | `issue8` | exact: no help while the ally's entry still had status 3; then 100 soldiers and 0 heavy cruisers (56 / 100 × 10); 55 drafted, 5 M people lost; 204 soldiers lost shared 33 (ally) / 152 (defender), drafted share uncharged; ally effectiveness −1 after the repelled attack; treaty field order bits 25..31 = soldiers |
| Petroleum price (`production.md`) | `issue1`, `issue2`, `issue11` (and the stored Galaxy `+0x3B6`) | exact: 300 × all 25 slots' planets (unused slots count 27) / (petroleum + 10): 8508, 5105, 4040, matching the petroleum income paid; the port counts only existing empires (decision) |
| Thousands separators (screens) | all screenshots | only from 10,000 up: "2760 credits in taxes", "10,488 credits in taxes" |
| Spending prices with inflation (`buysell.md`) | screens of issues #7, #9, #10 | exact for all nine items: e.g. turn -20: 140, 190, 260, 392, 5000, 1841, 2047, 966, 714; turn 2 (net worth 4340, score 605, deduced from the prices): 184, 255, 340, 714, 5000, 6894, 3490, 1175, 923 |
| Score (`turn.md` step 23) + 3 per planet bought (`buysell.md`) | `turn5` → `turn6` | exact: 1092 + 57 × 3 = 1263; 1263 − 1263/19 + 414/6 + 1268/33 = 1304 |

Observed but not yet explained:


- The Coordinator treasury went from 10018 to 9999.
- (explained) Galaxy planets in the market went from 44 to 28544: planet
  regeneration, one planet per 4 seconds of game clock (`maintenance.md`).

To check more, save a snapshot before and after a single turn whose
actions are known (ideally no purchases), decode both with
`tools/ii_decode.py`, and compare them with `tools/check_turn.py`.
