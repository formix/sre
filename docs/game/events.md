# Research, overpopulation and weapon traders (turn step 9)

`6571:2459` (step 9 of `turn.md`). Transcribed from the disassembly,
**not checked against the game**: `RE-CHECK(formula)` in the port.
Notation as in `production.md`.

## Order

```
if any pirate team is active (4b5f:0bdf > 0):
    p = pick a pirate (6571:230c)
    pirate_event(p)                       # 6571:00ac, not transcribed (7 KB)
if rnd(3) == 0: research()
else:           mothership()
overpopulation()
weapon_traders()
```

## Research (`RESEARCH.DAT`)

`DATA/RESEARCH.DAT` holds 41 records of 255 bytes (read by segment
`6db2`):

| Offset | Type | Field |
|---|---|---|
| 0x00 | int16 | record number |
| 0x02 | int32 | cost per planet, in research points |
| 0x06 | int16 | planet type 0..9 (`PETFROGUSA`; e.g. 5 = Ore) |
| 0x08 | int16 | mode: 1 = raise base production, 2 = raise current production |
| 0x0A | int32 | amount |
| 0x0E | char[] | message, with `^\x` color codes (e.g. "New mining techniques increase ore production!") |

```
r = record rnd(count)                          # count from 6db2:05da
if r.type not in 0..9: error "R.index( ... ) in random() is ..."
cost = Planets[r.type].count * r.cost
if cost <= research_points (+0x293) and Planets[r.type].count > 0
   and rnd(2) == 0:
    Planets[r.type].base    (+0x4) += r.amount if r.mode == 1 else 0
    Planets[r.type].current (+0x8) += r.amount if r.mode == 2 else 0
    research_points -= cost
    show r.message
```

## Mothership

```
if research_points >= 10000 and not (flags_227 & 8):
    flags_227 |= 8      # "Your research planets develop a Mothership carrier ..."
```

## Overpopulation of agents and generals

Government planets house generals and covert agents (`48cb:27c6`):

```
room = n[G] * 300 - generals * 6 - agents      # 50 generals per government planet
excess_agents   = clamp(-room,     0, agents)
excess_generals = clamp(-room / 6, 0, generals)    # 48cb:282f
agents   -= excess_agents / 3     # "covert agents are killed in covert civil wars
                                  #  caused by spy overpopulation"
generals -= excess_generals / 3   # "generals kill each other in military
                                  #  conflicts caused by overpopulation of generals"
```

`RE-CHECK(formula)`: the exact threshold before killing (the code tests
`excess >= 2`) and the rounding.

## Weapon traders

Only in registered games in the original (`System +0x128`); the port is
always registered. One check per weapon, in this order:

```
for weapon, bit, resource in (nuclear, 1, Attacks.Nuclear),
                             (chemical, 2, Attacks.Chemical),
                             (psionic, 4, psionic resource at DS:8182):
    if resource enabled and agents / (planets + 200) > rnd(20)
       and not (flags_227 & bit) and turn > 0:
        offer it                  # trader name picked with rnd(5) for the bomb
```

| Weapon | Offer | Price |
|---|---|---|
| Nuclear bomb | "You are approached by a sleazy trader / Bauk'ar de Gorash / Torras Ysarr / a well dressed trader / Diku Mudd who offers you a Nuclear Bomb" | 3,000,000 |
| Chemicals | "A well-dressed trader approaches you and offers to sell a megaton of Chemicals for chemical warfare" | 1,000,000 |
| Psionic bomb | "A well-known smuggler approaches you and offers to sell a one-pound Psionic Bomb" | Galaxy `+0x3C2` (10,000,000 after reset) |

Buying sets the weapon's bit in Empire `+0x227` ("You have bought one
nuclear bomb from the underground trading market"); payment is taken
from money and the rest from the bank ("But you can't afford it" when
both are short). After a psionic bomb is sold, its price becomes
`price * 3 + 1,000,000`; the daily maintenance lowers it to 75 % per day,
never below 5,000,000.
