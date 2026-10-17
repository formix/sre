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
| 0x0EC | uint8[25][4] | per-empire relation entry; low 5 bits of byte 1 = kind | code (meaning unknown) | all 0 | net worth `1c59:028b` |
| 0x154 | int32 | soldiers | code | 0 → 118 | `1cf7` |
| 0x158 | int32 | fighters | code | 0 → 89 | `1cf7` |
| 0x15C | int32 | defense stations | code | 0 → 67 | `1cf7` |
| 0x160 | int32 | heavy cruisers | code | 0 → 8 | `1cf7` |
| 0x164 | int32 | carriers | code | 0 → 4 | `1cf7` |
| 0x168 | int32 | generals | code | 0 → 7 | `1cf7` |
| 0x16C | int32 | ? (used in net worth, /2) | code (meaning unknown) | 0 | `1c59:028b` |
| 0x170 | uint8 | ? | sample | 100 → 100 | |
| 0x171 | object | command ship (printed by `14f6:03d5`); first byte signed, used in net worth | code | 0 | `1cf7:0b4f` |
| 0x174 | int32 | score | code | 0 → 1092 | `1c59:072c` |
| 0x17C | int32 | money | code | 10000 → 0 | `1cf7` |
| 0x184 | int32 | population | code | 40 → 1019 | `1cf7` |
| 0x188 | int32 | loan (subtracted in net worth) | code + sample | 0 → 214 | `1c59:028b` |
| 0x190 | int16 | empire state, 0..7 (selects a status text) | code | 0 | `1c59:0740`, `1c59:002a` decrements it |
| 0x192 | int16 | ? | sample | 0 → 61 | |
| 0x194 | int16 | turn number; < 0 = under protection | code | -20 → -15 | `1cf7` |
| 0x196 | int16 | turns used in this maintenance interval | code | 0 → 5 | `1cf7` (turns left = `DS:07e8` − this) |
| 0x198 | int16 | ? | sample | 5 → 5 | |
| 0x19A | int16 | ? (follows the turn number) | sample | -20 → -15 | |
| 0x19C | int32 | bank savings | code | 0 | `1cf7` |
| 0x1AA | int8 | ? (used in net worth as `pop / (x + 10)`) | code (meaning unknown) | 23 | `1c59:028b` |
| 0x1B4 | int32 | efficiency | code | 0 → 1090 | `1cf7` |
| 0x1B8 | uint16 | option flags (Galaxy `+0x386` is OR-ed in at load) | code | | `6c37:07f2` |
| 0x1BC | int32 | income subject to the galactic tax, probably | code | 0 → 625 | taxed by Galaxy `+0x3B0` in `5e47:0384` |
| 0x22B | int32 | covert agents | code | 0 | `1cf7:09c8` |
| 0x2F0 | int32 | light cruisers (built by research planets) | code | 0 → 41 | `1c59:0613`; "light cruisers were produced by your research planets" `4629:0b58` |

Everything not listed is unknown so far (mostly zero in both samples).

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
| 0x4 | int32 | ? constant per type after reset (1900, 17, 2650, 46, 9, 2200, 2, 200, 11, 10) | sample |
| 0x8 | int32 | ? starts above field 0x4 and drops as planets are bought (e.g. Ore 2500 → 2455) | sample |

`RE-CHECK(field)`: fields 0x4 and 0x8 look like a base and a current value
of something per type (production or price); to confirm from the turn code.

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
  nw += planets * (10 - state)          # state = int16 0x190
  nw += money / 100000                  # 0x17C
  nw += agents * 7                      # 0x22B
  nw += soldiers + fighters             # 0x154, 0x158
  nw += cruisers * 3 + light_cruisers * 3   # 0x160, 0x2F0
  nw += defense_stations * 2            # 0x15C
  nw += carriers * 3 + generals * 2     # 0x164, 0x168
  nw += population / (int8[0x1AA] + 10) # 0x184
  nw += int8[0x171]                     # command ship byte
  nw += bank / 110000 - loan            # 0x19C, 0x188
  nw += int32[0x16C] / 2
  return max(nw, 0)
  ```

- Petroleum price, probably (`5221:03b4`): over all 25 slots,
  `300 * Σ planets / (Σ petroleum planets + 10)`, clamped to 700..100000
  and stored as a long at `+0x3B6` of the object passed in.
  `RE-CHECK(field)`: that object is not obviously the Galaxy (its long at
  `0x3B6` is 2502 in the turn-5 sample, while the formula gives 863).
