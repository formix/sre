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
| Population (`population.md`) | `turn5` → `turn6` | +249, inside the formula's range for this turn (+246..+284; births and deaths are random) |
| Taxable income | `turn5` → `turn6` | 668, consistent with a tourism roll inside its random range |
| Production drift (`production.md`, step 27) | `turn5` → `turn6` | exact for all types (Ore 2447, Tourism 3019, Education 33, Food 47, Urban 204) |
| Starvation riot (`food.md`, `civil-war.md` insurgents branch) | `issue1` | exact: `+0x223` = 159 × 6 / 60 = 15, flag bit 1 set; riot 15 × 100 / 316 = 4 % (population after growth); 12 M people killed (304 left), planets Tourism 1, Food 2, Research 1, Urban 1 (5), 4 of 106 heavy cruisers (rounded down), violence 0 → 1, "inconsequential" |
| Score (`turn.md` step 23) + 3 per planet bought (`buysell.md`) | `turn5` → `turn6` | exact: 1092 + 57 × 3 = 1263; 1263 − 1263/19 + 414/6 + 1268/33 = 1304 |

Observed but not yet explained:


- The Coordinator treasury went from 10018 to 9999.
- (explained) Galaxy planets in the market went from 44 to 28544: planet
  regeneration, one planet per 4 seconds of game clock (`maintenance.md`).

To check more, save a snapshot before and after a single turn whose
actions are known (ideally no purchases), decode both with
`tools/ii_decode.py`, and compare them with `tools/check_turn.py`.
