# `Player` record (114 bytes, `PLAYER.II`)

Plain fixed-size records, one per player, at `index * 0x72` (load
`64d1:0000`, save `64d1:0183`; "Tried to open non-existent player #",
"Error reading player #"). A player is a BBS user; the empire they control
is linked from the Empire side (`Empire +0x22`). Conventions as in
`empire.md`.

| Offset | Type | Name | Confidence | Sample | Source |
|---|---|---|---|---|---|
| 0x00 | int16 | player # (record index) | code | 0 | `64d1:0000` stores it |
| 0x02 | char[32] | user name (BBS handle, from `DOORFILE.SR`), upper case | code + sample | "AMAZING" | Player Editor "User:" `4739:14c5`; unique ("already another player with that username") |
| 0x22 | char[32] | player name; empty = record unused | code | "Gargantua" | Player Editor "Name:" `4739:150b`; `64d1:0000` tests the first byte |
| 0x42 | uint8[32] | ? 16 char/attribute pairs (`20 07` = blank, grey) | sample | | |
| 0x62 | uint32 | time_t, first seen | sample | | constructed as a time object in `64d1:0000` |
| 0x66 | uint32 | time_t, last played | sample | | idem |
| 0x6A | int16 | ? | sample | 1 | |
| 0x6C | int16 | ? | sample | 1008 | |
| 0x6E | int16 | ? | sample | 0 | |
| 0x70 | int16 | ? seconds played (447; last − first = 443) | sample | 0 → 447 | |

`RE-CHECK(field)`: the user name in the port is the Linux login (see
`DESIGN.md`).
