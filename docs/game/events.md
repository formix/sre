# Research, overpopulation and weapon traders (turn step 9)

`6571:2459` (step 9 of `turn.md`). Transcribed from the disassembly,
**not checked against the game**: `RE-CHECK(formula)` in the port.
Notation as in `production.md`.

## Order

```
if any pirate team is active (4b5f:0bdf > 0):
    p = pick a pirate (6571:230c)
    random_events(p)                      # 6571:00ac, see below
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

## Random events (`6571:00ac`)

Run with one active pirate team `p`, chosen at random weighted by Pirate
int16 `+0xD4` (`6571:230c`). Each event below is an independent check, in
this order. Many move what is lost to the pirate team (the pirate's
credits `+0x90`, food `+0x94`, soldiers `+0x98`, heavy cruisers `+0xA4`,
generals `+0xAC`, agents `+0xB0`, planets by type `+0xB4..+0xC6`).
Triggers are transcribed (note `<=`: e.g. `rnd(1000) <= 30` is a 31/1000
chance). Effect sizes are exact for events 8, 9, 12 and 14..18; the
others are sketched (`RE-CHECK(formula)`). `turn > 0` = out of protection.

| # | Event | Trigger | Effect (sketch) |
|---|---|---|---|
| 1 | Planets revolt "under the leadership of" a random leader (Amit Patel, Emperor Reko, Bill Clinton, Gengher Kahn, King Jello, a Talking Horse, Ziggy the Dinosaur; `rnd(40)` table) | turns used today = turns per day / 2, `turn > 0`, and the empire is the Planet Master or `planets / 100 > pirate strength` (`4b5f:01ed`) | per planet type, about `min(count, 300) * (tax / 10) / 100` (≤ 20) planets join the pirate; "Revolt" screen 1 in 5 |
| 2 | Thieves: "N credits were stolen by <pirate>" | `net_worth / 20 > pirate strength 2` (`4b5f:022f`), `rnd(5) == 0`, planets ≥ 60, `turn > 0` | `money * rnd(100) / 10000` to the pirate; "Thieves" screen 1 in 15 |
| 3 | "N cruisers were stolen by <pirate>" | `rnd(45) == 0`, net worth ≥ 10,000, `turn > 0` | about `cruisers * rnd(10) / 100`, at most `cruisers / 5`, to the pirate |
| 4 | "N cruisers were given to you by Aunt Edna!" | `rnd(45) == 0`, net worth < 100,000 | heavy cruisers += a random amount based on planets |
| 5 | "N million people were killed in riots due to high tax rates!", "Violence increases in your empire!" | `rnd(8000)` below a value growing with the tax rate, population ≥ 500 | population loss scaled by tax and score; violence + 1 with further chances `rnd(3)`, `rnd(7)`, `rnd(15)`; "HighTax" screen 1 in 15 |
| 6 | Food eaten by velociraptors / destroyed by crop disease / swallowed by Arcadian locusts / eaten by the Sysop (`rnd(10)` table) | `rnd(30) == 0`, planets ≥ 30, `turn > 0` | about `food * rnd(100) / 700` lost |
| 7 | "N megatons of food were stolen by <pirate>" | `rnd(15)` | food to the pirate; "FoodLost" screen |
| 8 | "N megatons of food were destroyed due to harsh weather." | `rnd(1000) <= 50`, food planets ≥ 100, `turn > 0` | `loss = food_planets * (rnd(5000) / 3)`; applied only if the stock is at least `loss` |
| 9 | "You received N megatons of potatoes and onions / carrots and peas / leafy vegetables / candy bars / cheese for your birthday." (`rnd(5)` picks the food) | `rnd(1000) <= 30` | food += `rnd(5000)` |
| 10 | "N exatons of toxic fumes were released due to a pumping accident." | `rnd(1000) <= 30`, petroleum planets ≥ 10, `turn > 0` | pollution += `rnd(petroleum planets)` / k (`k` not read) |
| 11 | "... released when one of your advisors burped" | `rnd(1000) <= 10`, petroleum planets ≥ 100, `turn > 0` | pollution += `rnd(petroleum planets)` / k |
| 12 | "N soldiers desert your training camps." | `rnd(1000) <= 50`, supply planets ≥ 5, `turn > 0` | `lost = min(rnd(25) * (supply_planets / 3), soldiers)`; to the pirate's soldiers |
| 13 | "N soldiers joined your army." | `rnd(1000) <= 10` | soldiers += a `rnd(5)`-scaled amount (multiplier not read) |
| 14 | "A general was captured by <pirate>" | `rnd(1000) <= 50`, generals ≥ 50, `turn > 0` | generals − 1, pirate generals + 1 |
| 15 | "A general lost a game of Solar Hangman, and was hanged." | `rnd(1000) <= 10`, generals ≥ 50, `turn > 0` | generals − 1 |
| 16 | "A general was lost bungee-jumping off the cliffs of Raekel IV." | `rnd(1000) <= 10`, generals ≥ 50, `turn > 0` | generals − 1 |
| 17 | "N covert agents were captured by <pirate>" | `rnd(1000) <= 30`, agents ≥ 500, `turn > 0` | `lost = rnd(min(agents, 3000) / 20)` (200 when agents > 3000); to the pirate's agents |
| 18 | "N soldiers have been forced to join the <pirate> force." | `rnd(1000) <= 50`, soldiers ≥ 1000, `turn > 0` | `lost = rnd(soldiers / 20)`; to the pirate's soldiers |

Events 6 and 7 are a pair: the eater/thief choice comes from one
`rnd(10)` jump table (`6571:0e4f`); the "Sysop" entry depends on
`DS:beea` (remote session) and prints the sysop name from System `+0x00`.
