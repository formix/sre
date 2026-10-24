# `Galaxy` record (`GALAXY.II`)

A single encrypted record holding the whole file (966 bytes after a reset),
signed from `SYSTEM.II` (see `II.md`). In memory it is the global at
`DS:cd6a`, so code addresses it directly (`DS:cd6a + offset`).

Conventions, sources and confidence levels as in `empire.md`. Most settings
come from the reset questions (`6923:0128`), which store each answer
straight into the Galaxy; the "Your value" column is from the samples
(`reset1` → `turn5`).

| Offset | Type | Name | Confidence | Your value | Source |
|---|---|---|---|---|---|
| 0x000 | char[64] | galaxy name | sample + code | "Andromedae" | loader `6c37:0349` tests the first byte |
| 0x040 | uint32 | time_t, last daily maintenance | code | | `5680:1f69` |
| 0x044 | uint32 | time_t (set to the reset time) | sample | | |
| 0x048 | uint32 | time_t, last planet regeneration | code | | `1c59:0855` |
| 0x04C | uint32 | time_t, 0x7FFEC750 (Jan 2038) = "never" | sample | | |
| 0x050 | uint32 | time_t, end of game: no maintenance after it; 0x7FFEC750 = never | code | | `5680:0c6c` |
| 0x054 | Signature[25] | one per `EMPIRE.II` record | code + verified | | `II.md` |
| 0x2AC | Signature[9] | one per `PIRATE.II` record | code + verified | | `II.md` |
| 0x384 | int16 | inflation on (bool) | code | 1 | reset "Do you want Inflation"; checked by buy/sell `1af6` |
| 0x386 | uint16 | option flags OR-ed into every Empire's `+0x1B8` at load | code | 0 | `6c37:07ef`, `1e7b:0291` |
| 0x388 | int32 | food in the market, megatons (asked in thousands) | code + sample | 70000 → 69605 | reset "How many thousands of megatons of food" |
| 0x38C | int16 | planet regeneration: one planet every (this + 1) seconds | code | 3 | reset "How many seconds"; `1c59:0855`; local-play default 3 (`5221:02fb`) |
| 0x38E | int32 | planets buyable per turn, -1 = unlimited | code | -1 | reset; "You may buy N planets per turn" `61a6` |
| 0x392 | int32 | planets in the market | code + sample | 106 → 44 | reset "How many planets are initially available" (100..25000); regenerated in `44e1` |
| 0x396 | int16 | empire # of today's Solar Master, -1 = none | code | -1 | `1e7b:0311` |
| 0x398 | int16 | empire # of the Planet Master | code | -1 | `1e7b` |
| 0x39A | int16 | empire # of the Weapons Master | code | -1 | `1e7b`; "cannot get a defense treaty while you are the ..." |
| 0x39C | int16 | days between maintenance runs | code | 1 | reset (1..14) |
| 0x39E | int16 | turns per maintenance interval | code | 5 | reset; "Turns Left" `1cf7` |
| 0x3A0 | int16 | turns of protection for new empires | code | 20 | reset; new empires start at turn -20 |
| 0x3A4 | int16 | lottery tickets sold today | code | 0 | `5680:120b` |
| 0x3A6 | int16 | last lottery winner (empire #), -1 = none | code | -1 | `5680:1358` |
| 0x3A8 | int32 | last lottery prize, probably | code | | `5680:1372` |
| 0x3AC | int32 | Galactic Coordinator treasury (taxes stop above 1.5e9) | code + sample | 10000 → 10018 | `5e47:03a0`, `5e47:0925` |
| 0x3B0 | int16 | galactic tax rate per 1000 credits | code | 15 | reset (15..100); applied to Empire `+0x1BC` in `5e47:037b` |
| 0x3B2 | int16 | nuclear bomb power: planets one bomb destroys (+15/+5/+2 per day; -30 per use when > 50) | code | 300 | `5680:10ed`, `5c5b:097c`, `5c5b:09e6` |
| 0x3B4 | int16 | ? nuclear-weapons divisor (+1 per day up to 30; -1 per use while > 3) | code | 20 | `5680:1124`, `5c5b:0616` |
| 0x3B6 | int32 | petroleum price per planet, recomputed when read (`production.md`) | code + verified | 0 → 2502 | `48cb:1196`, `5221:03b4` |
| 0x3BA | uint32 | time_t, last hourly maintenance | code | | `5680:0e1a` |
| 0x3BE | int16 | bank interest rate, % (deposits "daily", loans "annual") | code | 3 | bank `3e40:07e3`, `3e40:0eee`; `48cb:2598` |
| 0x3C0 | int16 | newspaper state (0 after a reset or 1 = The Galactic Star, 2 = Farmer Bob's Guide to the Galaxy, 3 = Centurion Rahad's Galactic Times; `news.md`) | code | 0 | daily news `5680:0160` |
| 0x3C2 | int32 | psionic bomb price (×3 + 1,000,000 after a sale; ×0.75 per day, min 5,000,000) | code | 10,000,000 | `6571:301a`, `6571:3261`, `5680:1134` |

Unlisted offsets in `0x384..0x3C6` are unknown (zero or -1 in the samples).

## Open points

- Whether the record length (966) is fixed; the loader takes it from the
  file length and only rejects an empty file.
- The reset question ranges and defaults (`6923:0128` pushes three values
  per question; their order is not confirmed).
