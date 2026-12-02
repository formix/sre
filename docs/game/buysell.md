# Buying and selling (turn step 16)

`1af6:07dd` (step 16 of `turn.md`) is the "Government Spending" screen
("Buying" / "Selling", columns Item, Price, Owned; "Release Planets").
Prices come from nine functions in segment `1af6` (resident code),
listed in menu order. The **sell price is the buy price / 3** for every
item (`1af6:08f1`). The prices **with inflation are verified** on the
original's screens (issues #7, #9, #10, `verification.md`); the prices
without inflation and the sell price are read from the code only.

Notation: `nw` = net worth (`1c59:028b`, see `docs/formats/empire.md`),
`planets` = total planets, `turn` = Empire `+0x194` (negative while in
protection, so prices are lower then), `score` = `+0x174`. All int32,
divisions truncate toward zero. The **inflation** setting (Galaxy
`+0x384`, asked at reset) selects the formula.

| Item | Function | Without inflation | With inflation |
|---|---|---|---|
| Soldiers | `1af6:0006` | 180 + nw/1000 | 180 + 2·turn + soldiers/1800 + fighters/12400 + nw/5000 |
| Fighters | `1af6:00b8` | 240 + nw/800 | 240 + (5·turn)/2 + soldiers/7000 + fighters/1690 + nw/400 |
| Defense stations | `1af6:0172` | 320 + nw/700 | 320 + 3·turn + soldiers/7500 + fighters/9000 + stations/1460 + nw/300 |
| Generals | `1af6:024c` | 670 + nw/300 | 670 + 14·turn + soldiers/1790 + generals/170 + planets/10 |
| Command ship | `1af6:0307` | 8800 + nw/100 | 5000 + soldiers/850 + fighters/950 |
| Colonize planets | `1af6:0379` | 13000 + planets + nw/100 | see below |
| Covert agents | `1af6:0495` | 4300 + nw/200 | 2218 + 18·turn + agents + 7·planets + score/10 |
| Heavy cruisers | `1af6:0542` | 1100 + nw/600 | 1100 + 7·turn + fighters/1220 + planets/5 + stations/2500 + nw/150 |
| Carriers | `1af6:0624` | 850 + nw/700 | 850 + 7·turn + planets/10 + nw/100 |

`(5·turn)/2` truncates toward zero (computed as `(x - sign) >> 1`).

Colonizing a planet with inflation:

```
d = 3 if turn < 0 (protection) else 2 if planets < 300 else 1
price = ((planets + score/2 + nw/10 + max(turn, 0)) * 97 + 50000) / d / 10
```

## Buying and selling a quantity (`61a6:010a`, `61a6:04d2`)

```
# buy ("Buy how many <item>?", MAX shown)
max = min(money / price, limit)          # limit: per item, -1 = none
if limit == 0: "No <item> are available to buy this year."
elif max == 0: "You can not afford any <item>!"
money -= n * price; owned += n

# sell ("Sell how many <item>?")
max = min(owned, (2,000,000,000 - money) / sell_price)   # sell_price = price / 3
money += n * sell_price; owned -= n
```

The limit passed by the spending screen (`1af6:07dd`, read from its
disassembly): -1 (none) for soldiers, fighters, defense stations, heavy
cruisers and carriers. Generals and covert agents are limited by the room
on government planets (`48cb:282f`, `48cb:27c6`):

```
room = government_planets * 300 - generals * 6 - agents
generals limit = room / 6        # "One government planet is required for every 50 generals"
agents limit   = room            # "... for every 300 agents"
```

When the limit is 0 or less the screen prints that message instead of
asking. The Selling screen offers soldiers, fighters, defense stations,
generals, covert agents, heavy cruisers and carriers, and, as item 6,
"Release Planets" (`61a6:091b`): a planet type and a number, the planets
go back to the Galaxy market for nothing ("You receive NO money from
releasing planets") and `+0x192` is lowered by them.

Military purchases can be turned off with the resource
`Spending.Military` (forcing supply-planet production).

## Colonizing planets (`61a6:0b7f`)

"Buy Planets": "There are N planets available" (Galaxy `+0x392`), "You
may buy N planets per turn" (Galaxy `+0x38E`, -1 = unlimited). Buying `N`
planets of a type (`61a6:071e`):

```
available -= N                      # the planets-in-market counter passed in
score += N * 3                      # verified on the turn5 -> turn6 sample
money -= N * price                  # money class 28ec:0199
```

The screen also reports pollution and food production per year
(`61a6:0eec`, `0f39`) and "Current earnings: [Ore = ...] [Tourism = ...]
[Petroleum = ...]" (`61a6:0aab`). Any of the ten types can be bought.
The planet type menu ("BuyPlanets" / "SellPlanets", `61a6:0000`) lists
each type with the number of planets of that type the empire owns
(`1c59:0099` per type, in menu order `PETFROGUSA`).

The price and the most planets (`min(money / price, available, per-turn
room)`) are computed once when the screen opens. The screen then asks a
type and a number again and again, each purchase lowering that most,
until it reaches 0 or the player answers Q: several types can be bought
in one visit, all at the opening price.
`RE-CHECK(field)`: the port reads Empire `+0x192` (raised by purchases,
lowered by releases) as the planets bought this turn, checked against
the per-turn limit.

## Command ship (`61a6:0384`, `48cb:2488`)

Empire int8 `+0x171` is the command ship's completion, 0..100 %. Buying it
on the spending screen (price from `1af6:0307`):

```
if ship >= 100: "You have already completed work on your command ship!"
elif money < price: "You can't afford to start your command ship now."
else:
    ship = 5 if ship == 0 else ship + 5      # "You added some strength ..."
    money -= price
```

Once started it builds itself every turn (turn step 2):

```
if ship > 0: ship += 5 if ship < 90 else 3 if ship < 95 else 1
ship = clamp(ship, 0, 100)
```

Its value counts in net worth and in the battle hit chance
(`attacks.md`, `ship / 2 + 50` out of 200).
