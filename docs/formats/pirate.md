# `Pirate` record (262 bytes, `PIRATE.II`)

One encrypted record per pirate team (9 in a reset game), signed from the
Galaxy (see `II.md`). Names and colors come from the resource keys
`Pirate<n>.Name` / `Pirate<n>.Color` (`4b5f:088b`) and can be changed in
the sysop "Enemy Name Editor" (`4739:16eb`). Raids are in `5fdf:0297`
("Specify your attack fleet", "RaidWar"). Conventions as in `empire.md`.

| Offset | Type | Name | Confidence | Sample (turn 5) | Source |
|---|---|---|---|---|---|
| 0x00 | char[32] | team name | code + sample | "Planetary Nimwits" | |
| 0x20 | int16 | pirate # (1..9), 0 = not created | code | 1 | `4b5f:0896`, `4b5f:0a1d` |
| 0x22 | uint32 | time_t, last hourly growth | code | | `4b5f:03ad` |
| 0x22 | uint32 | time_t (set to the reset time; unaligned, after the int16 pirate #) | sample | | `tools/galaxy_now.py` |
| 0x8F | uint8 | ANSI color (0..15) | code | 10 | Enemy Name Editor "Change the color number" `4739:1909` |
| 0x90 | int32 | credits | code | | plunder list `5fdf:11b5` |
| 0x94 | int32 | food (megatons) | code | | `5fdf:0fea` |
| 0x98 | int32 | soldiers | code | | `5fdf:101e` |
| 0x9C | int32 | fighters | code | | `5fdf:1059` |
| 0xA0 | int32 | defense stations | code | | `5fdf:1094` |
| 0xA4 | int32 | heavy cruisers | code | | `5fdf:10cf` |
| 0xA8 | int32 | carriers | code | | `5fdf:110a` |
| 0xAC | int32 | generals | code | | `5fdf:1145` |
| 0xB0 | int32 | covert agents | code | | `5fdf:1180` |
| 0xB4 | int16[10] | planets by type (`PETFROGUSA`), revolting planets join here | code | | `5fdf:0e85`, `6571:0549` |
| 0xD4 | int16 | weight when a pirate team is picked for random events | code | | `6571:2339` |

The pirate's stock is all zero after a reset and after 5 turns; it fills as
the game runs. Unlisted offsets are unknown.

A raid on a pirate requires the attacker to be out of protection (`Empire
+0x194`) and to have a score of at least 100,000 (`Empire +0x174`,
`5fdf:0de6`); `RE-CHECK(logic)` until the raid function is transcribed.
