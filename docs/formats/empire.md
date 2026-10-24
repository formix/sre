# `Empire` record (764 bytes, `EMPIRE.II`)

One record per empire slot (25 in a reset game), stored encrypted in
`EMPIRE.II` (see `II.md`). In memory the records form an array of `0x2FC`
(764) byte objects reached through the far pointer at `DS:c92e`.

The layout is **byte-packed** (Borland default alignment 1): `int32_t`
fields can sit at odd offsets (e.g. agents at `0x22B`). All integers are
little-endian; `int16_t` is the original `int`, `int32_t` the original `long`.

Sources:
- the sysop status window `1cf7:0009` (labels next to field reads; resident
  code, decompiled correctly);
- Empire methods in segment `1c59`;
- two real samples: `re/samples/reset1` (after `SRE RESET`) and
  `re/samples/turn5` (one empire, "Gregorious", after 5 turns), checked
  against `SRESCORE.TXT` (357 planets, score 1092, net worth 3900).

**Confidence:** *code* = the code reads/prints it under that label; *sample*
= only inferred from how the value changed between the two samples (tag
`RE-CHECK(field)` when used in the port).

## Fields

| Offset | Type | Name | Confidence | Reset → turn 5 | Source |
|---|---|---|---|---|---|
| 0x000 | int16 | empire # (slot index), -1 = free slot | sample | -1 → 0 | |
| 0x002 | char[32] | empire name; empty = no empire | code + sample | "" → "Gregorious" | Player Editor `4739:1283` |
| 0x022 | int16 | controlling player # (`PLAYER.II` index), -1 = none | code | -1 → 0 | "This player is currently controlling empire" `4739:12a3` |
| 0x024 | uint32 | time_t, created? | sample | | |
| 0x028 | uint32 | time_t, last played? | sample | | |
| 0x02C | Planets[10] | planets by type, 12 bytes each | code | | `1c59:0152`, `1c59:004b` |
| 0x0EC | Treaty[25] | treaty with each other empire, 4 bytes each (below) | code | all 0 | net worth `1c59:028b`; attacks `5c5b:0000` |
| 0x154 | int32 | soldiers | code | 0 → 118 | `1cf7` |
| 0x158 | int32 | fighters | code | 0 → 89 | `1cf7` |
| 0x15C | int32 | defense stations | code | 0 → 67 | `1cf7` |
| 0x160 | int32 | heavy cruisers | code | 0 → 8 | `1cf7` |
| 0x164 | int32 | carriers | code | 0 → 4 | `1cf7` |
| 0x168 | int32 | generals | code | 0 → 7 | `1cf7` |
| 0x16C | int32 | value of own goods travelling in trade deals (net worth counts it /2; `diplomacy.md`) | code | 0 | `1c59:028b`, `6e3e:117a` |
| 0x170 | int8 | army effectiveness, % (0..100) | code | 100 → 100 | expenses `5e47:014b`; clamped by `44e1:0000` |
| 0x171 | object | command ship (printed by `14f6:03d5`); first byte signed, used in net worth | code | 0 | `1cf7:0b4f` |
| 0x172 | int16 | lottery tickets bought today | code | | `5680:1414` |
| 0x174 | int32 | score | code | 0 → 1092 | `1c59:072c` |
| 0x178 | int32 | tournament points (Masters) | code | | `5680:1656`; resources `Points.*` |
| 0x17C | int32 | money | code | 10000 → 0 | `1cf7` |
| 0x184 | int32 | population | code | 40 → 1019 | `1cf7` |
| 0x188 | int32 | pollution (exatons) | code | 0 → 214 | production `4629:0000` (+ petroleum planets, − anti-pollution); subtracted in net worth |
| 0x18C | int32 | food stock (megatons) | code | | production adds food grown |
| 0x190 | int16 | violence/unrest level 0..7 (selects a status text) | code | 0 | `1c59:0740`; `1c59:002a` decrements it; drives the violence bill (`expenses.md`) |
| 0x192 | int16 | ? | sample | 0 → 61 | |
| 0x194 | int16 | turn number; < 0 = under protection | code | -20 → -15 | `1cf7` |
| 0x196 | int16 | turns used in this maintenance interval | code | 0 → 5 | `1cf7` (turns left = `DS:07e8` − this) |
| 0x198 | int16 | ? | sample | 5 → 5 | |
| 0x19A | int16 | turn at which the next Coordinator allowance is due (`civil-war.md`) | code + sample | -20 → -15 | `48cb:232d` |
| 0x19C | int32 | bank balance; negative = loan | code | 0 | `1cf7`; expenses `5e47:01e5` |
| 0x1A4 | int32 | loan payment due per year | code | | expenses `5e47:01fa` |
| 0x1AA | int8 | tax rate (%) | code | 23 | taxes = pop × rate × 3 / (state + 1) in `4629:0000`; net worth uses `pop / (rate + 10)` |
| 0x1AD | int8 | draft rate (soldiers drafted = population / 100 × rate when attacked) | code | | `3b7a:0e7a` |
| 0x1B0 | int32 | Galactic Coordinator favor | code | | `civil-war.md`; per turn `48cb:2731` |
| 0x1B4 | int32 | efficiency = (taxable × 1000 − bill) / planets | code | 0 → 1090 | `1cf7`; set in `5e47:09d4` |
| 0x1B8 | uint16 | option flags (Galaxy `+0x386` is OR-ed in at load) | code | | `6c37:07f2` |
| 0x1BA | int16 | turn step reached; > 1 at session start = resume an interrupted turn (`turn.md`) | code + sample | | `1e7b:0197`, `48cb:2454`; RE-CHECK(field) |
| 0x1BC | int32 | taxable income of the last turn (sum of income / 1000) | code | 0 → 625 | set by production `4629:0b4e`; taxed by Galaxy `+0x3B0` in `5e47:0384` |
| 0x1C4 | uint8 | event flags: bit 0 planned civil war (unpaid planets), bit 1 insurgent riots (starving people, `512e:0c47`), bit 2 ?, bit 3 army shortfall (unpaid or underfed military; verified for underfed, issue #2) | code | | `44e1:07cc`, `5e47:03f6`, `44e1:0000` |
| 0x1C5 | int8 | army effectiveness change this turn (≤ 0): military payment shortfall, or −39 × unfed / need for a hungry army | code + sample | 0 → −19 (issue #2) | `5e47:0453` |
| 0x1C6 | int8 | army effectiveness after the shortfall; < 0 = desertions | code | | `5e47:046e`, `44e1:0009` |
| 0x1C7 | int32[10] | planets per type to lose in the planned civil war | code | | `44e1:089f` |
| 0x223 | int32 | insurgent strength = people left hungry this turn (riot size = this × 100 / population %, max 30) | code | | `44e1:0ac9`, `512e:0c77` |
| 0x227 | uint8 | weapon flags: bit 0 nuclear bomb, bit 1 chemicals, bit 2 psionic bomb, bit 3 mothership | code | | `5c5b`, `6571:274e` |
| 0x229 | int16 | attacks made this maintenance interval (limit `Attacks.Maximum`) | code | | `508f:04d2`; incremented by each attack |
| 0x22B | int32 | covert agents | code | 0 | `1cf7:09c8` |
| 0x22F | uint32[7] | covert operations history: a set of empires (bit per slot) per operation, picked by `14f6:05dc`: Insurgent aid `+0x22F`, Dissension `+0x233`, Demoralize `+0x237`, Bombing `+0x23B`, Hostages `+0x23F`, Bribe `+0x243` (the empires where this one holds a bribed agent), Set-up `+0x247`. `+0x23B`, `+0x23F`, `+0x247` are cleared every turn (step 13) and day; the others only for a new or erased empire | code | | `409b:096c`, `14f6:05dc` |
| 0x293 | int32 | research points (max 100000) | code | | production `4629:098c` |
| 0x297 | int8[6] | supply-planet allocation %: soldiers, fighters, defense stations, heavy cruisers, carriers, generals | code | 20,20,20,20,10,10 after reset | production `4629:0285`..`0366` |
| 0x2A3 | char[32] | name of the bonds this empire offers (plural) | code | | `1719:0be7` |
| 0x2C3 | int16 | own bonds outstanding | code | | `1719:0ad4`, `4c47:284e` |
| 0x2C5 | int16 | maximum bonds outstanding (1..1000) | code | | `1719:0fe4` |
| 0x2C7 | int32 | bond price (0 = not offering) | code | | `1719:0bf6` |
| 0x2CB | int32 | bond payout | code | | `1719:0c07` |
| 0x2CF | int16 | bond maturity, hours | code | | `1719:0c1b` |
| 0x2D1 | int16 | bond maturity, turns | code | | `1719:0c11` |
| 0x2D3 | uint8[25] | by slot: messages of this empire that empire's planted spy will still intercept ("Intercept Messages" +1, each copy −1) | code | | `409b:208d`, `58b5:1ce9`; cleared `48cb:0b51`, `6923:08d9` |
| 0x2EC | uint32 | time_t, the last reading of the New News (`news.md`) | code + sample | 0 → 2026-10-21 | `62b0:0964` |
| 0x2F0 | int32 | light cruisers (built by research planets) | code | 0 → 41 | `1c59:0613`; "light cruisers were produced by your research planets" `4629:0b58` |

Everything not listed is unknown so far (mostly zero in both samples).

## Starting values (`48cb:0254`), verified

A new or free slot is initialized by `48cb:0254`; all 25 slots of the
`reset1` sample hold exactly these values. Everything not listed is 0.

| Field | Value |
|---|---|
| empire # `+0x000`, controlling player `+0x022` | -1 |
| name `+0x002` | "" |
| time stamps `+0x024`, `+0x028` | now |
| Petroleum (count, base, current) | 0, 1900, 1900 |
| Education | 3, 17, 39 |
| Tourism | 9, 2650, 3100 |
| Food | 1, 46, 53 |
| Research | 1, 9, 11 |
| Ore | 9, 2200, 2500 |
| Government | 1, 2, 3 |
| Urban | 3, 200, 210 |
| Supply | 0, 11, 15 |
| Anti-pollution | 0, 10, 10 |
| army effectiveness `+0x170` | 100 |
| money `+0x17C` | 10,000 |
| population `+0x184` | 40 |
| turn `+0x194`, `+0x19A` | −(Galaxy turns of protection `+0x3A0`), -20 without a Galaxy |
| `+0x198` | Galaxy turns per interval `+0x39E` (5 without a Galaxy) |
| tax rate `+0x1AA` | 23 |
| draft rate `+0x1AD` | 5 |
| supply allocation `+0x297..+0x29C` | 20, 20, 20, 20, 10, 10 |
| inactive days left `+0x2A1` | 4 (refilled from `InactiveTimeOut` when playing) |

So a new empire has 27 planets. The percentage fields are clamped to
0..100 when set (`48cb:0bc2`..).

## `Treaty` (4 bytes, at `+0x0EC + 4 × other empire`)

Bit fields over the 4 bytes (byte 0 is the lowest):

| Bits | Field |
|---|---|
| 0..7 | days left on the treaty (byte 0; −1 per day in the maintenance; net worth adds `(x + 5) / 3`) |
| 8..12 | treaty kind (below) |
| 13..17 | pending action: 0 none, 1 Proposed, 2 Rejected, 3 Accepted, 4 Treaty Broken (labels of "View Relations"; `diplomacy.md`) |
| 18..24 | heavy cruisers sent by this ally when you are attacked, % |
| 25..31 | soldiers sent by this ally when you are attacked, % |

Kinds (names from `DS:1ca9`): 0 No Relations, 1 Neutrality/Peace Treaty,
2 Free Trade Agreement (pays trade taxes, `production.md`), 3 Minor
Alliance Pact (20 % / 20 %), 4 Armed Defense Pact (60 % soldiers), 5
Cruiser Protection Plan (60 % cruisers), 6 Total Defense Pact (40 % /
40 %), 7 Custom Treaty. The percentages are what the attack code writes
(`3b7a:0884`). Verified (issue #8): a Custom Treaty proposed with 50 %
soldiers and 10 % cruisers stores 50 in bits 25..31 and 10 in bits
18..24.

## `Planets` (12 bytes)

The 10 entries are in the order of the type letters at `DS:9d69`,
`PETFROGUSA`; methods accept either the index 0..9 or the letter.

| Index | Letter | Type | Offset |
|---|---|---|---|
| 0 | P | Petroleum | 0x2C |
| 1 | E | Education | 0x38 |
| 2 | T | Tourism | 0x44 |
| 3 | F | Food | 0x50 |
| 4 | R | Research | 0x5C |
| 5 | O | Ore | 0x68 |
| 6 | G | Government | 0x74 |
| 7 | U | Urban | 0x80 |
| 8 | S | Supply | 0x8C |
| 9 | A | Anti-pollution | 0x98 |

| Offset | Type | Field | Confidence |
|---|---|---|---|
| 0x0 | int32 | count | code (`1c59:004b` sums it; 357 in the sample = score file) |
| 0x4 | int32 | base production per planet (constant after reset: 1900, 17, 2650, 46, 9, 2200, 2, 200, 11, 10) | sample |
| 0x8 | int32 | current production per planet; production multiplies the count by it (e.g. Ore 2500 → 2455) | code (`4629:0000`) |

Field 0x8 drifts toward field 0x4 by a thirtieth of the gap each turn
(`docs/game/production.md`, verified).

The table at `DS:9d48` holds the offsets as `0x2D + 12*i`, and the code
subtracts 1; an index outside 0..9 prints "FATAL ERROR @Empire::Planets"
and exits.

## Computed values

- Planets = sum of `Planets[i].count` (`1c59:004b`).
- Net worth (`1c59:028b`), **verified**: gives 3900 on the turn-5 sample,
  as in `SRESCORE.TXT`. All arithmetic is 32-bit signed, divisions truncate
  toward zero (Borland `LDIV@`):

  ```
  nw = 0
  for i in 0..24:                       # relation entries at 0x0EC
      kind = byte[0xED + 4i] & 0x1F
      if kind != 0:
          nw += (byte[0xEC + 4i] + 5) / 3
          if kind != 1 and kind != 2: nw += 1
  nw += planets * (10 - state)          # state = violence level, int16 0x190
  nw += money / 100000                  # 0x17C
  nw += agents * 7                      # 0x22B
  nw += soldiers + fighters             # 0x154, 0x158
  nw += cruisers * 3 + light_cruisers * 3   # 0x160, 0x2F0
  nw += defense_stations * 2            # 0x15C
  nw += carriers * 3 + generals * 2     # 0x164, 0x168
  nw += population / (int8[0x1AA] + 10) # 0x184
  nw += int8[0x171]                     # command ship byte
  nw += bank / 110000 - pollution       # 0x19C, 0x188
  nw += int32[0x16C] / 2
  return max(nw, 0)
  ```

- Petroleum price (`5221:03b4`, verified, `production.md`): over all 25 slots
  (unused ones count their starting 27 planets),
  `300 * Σ planets / (Σ petroleum planets + 10)`, clamped to 700..100000
  and stored as a long at Galaxy `+0x3B6`. The turn-5 sample holds 2502,
  the price from before its last petroleum planets were bought.
