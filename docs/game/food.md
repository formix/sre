# Food market and feeding (turn step 12)

`512e:018b` (step 12 of `turn.md`): the food market ("Food is in ...
demand", "Current quantity available is ...", Buy / Sell / Visit Bank /
Continue), then the feeding screen ("Your people require N megatons",
"Your Army needs N", "Failure to feed your people/army will lead to civil
war and/or loss ...", "Do you wish to reconsider your actions").
Transcribed from the disassembly, **not yet checked against a sample**
(except buying and selling food, the food needs and starvation:
verified in issues #1, #2, #3 and #9, `verification.md`):
`RE-CHECK(formula)` in the port. Notation as in `production.md`.

## Helpers

```
# 512e:0105  food needed per turn
need_people = population * 38 / 100
need_army   = soldiers * 3 / 100

# 512e:0000  food price per megaton, for a market quantity q
food_price(q):
    q = max(galaxy.food_market (+0x388) + q, 0)
    return 85 - q / 2000 if q < 160000 else 5

# 512e:0072  demand word shown with the price: "very low" < 10, "low" < 20,
# "moderate" < 40, "medium" < 60, "high" < 80, else "great"
# (DS:3be1, 3bea, 3bee, 3bf7, 3bfe, 3c03; checked in SRE.EXE).
```

## Market

```
surplus   = food_stock (+0x18C) - need_people - need_army
buy_price = food_price(surplus)        # your own surplus moves the price (verified)
sell_price = buy_price / 2             # verified (49 -> 24)

Buy N  (N <= min(money / buy_price, galaxy.food_market);
        the suggested amount is the shortfall, clamped to that maximum):
    money -= N * buy_price                       # money class 28ec:0199
    if coordinator_treasury < 1,500,000,000:
        coordinator_treasury += N * buy_price / 1000
    food_stock += N;  galaxy.food_market -= N

Sell N (N <= food_stock):
    money += N * sell_price
    coordinator_treasury = max(coordinator_treasury - N * sell_price / 1000, 0)  # RE-CHECK: not observed (sales < 1000 credits)
    food_stock -= N;  galaxy.food_market += N
```

The prices are computed once when the screen opens, not after each
trade. The menu loops until Continue ('C'); "Visit Bank" calls the Solar
Bank (`3e40:0000`).

## Feeding

The feeding screen works on a copy of the Empire block `+0x1BA` ..
`+0x226` (turn state: `+0x1BA`, taxable income `+0x1BC`, flags `+0x1C4`,
`+0x1C5`, `+0x1C6`, civil war plan `+0x1C7`, ...), lets the player give
food to the people and then to the army (each capped by the stock and by
the need), and on confirmation writes the copy back together with the
remaining food stock (`512e:0e75`). A shortfall is turned into events in
that copy (civil war / losses, applied by later turn steps).

## Starvation (`512e:0c2a` .. `0e16`)

The player types how much to give each side (people first, capped by
the need and the stock). Enter gives the default, `min(need, stock)`
(`512e:0bc2` area: the prompt's default is set to that before reading),
and the reimplementation shows that number on the answer line. A shortfall only sets fields in the turn
state; the damage is done by later turn steps:

```
if fed_people < need_people:
    flags(+0x1C4) |= 2                                   # insurgents
    int32 +0x223 = max(0, population * (need_people - fed_people)
                          / need_people)                 # insurgent strength
if fed_army < need_army:
    s = -(39 * (need_army - fed_army) / need_army)       # 0 .. -39
    int8 +0x1C5 = min(int8 +0x1C5, s)                    # effectiveness change
    flags(+0x1C4) |= 8
```

- **People** (turn step 25, `civil-war.md`, insurgents branch): the
  riots kill and take planets and military in proportion to
  `+0x223 * 100 / population`, capped at **30 %**; violence + 1. The
  population there is the one **after** this turn's growth (step 22), so
  the riot is smaller than the share left unfed: feeding 90 % of 159 M
  people (`+0x223` = 15) with +157 M growth gave 15 × 100 / 316 = 4 %.
  Feeding nobody or half usually gives the full 30 %. Protection does not
  prevent the riot. Verified exactly (issue #1, `verification.md`).
- **Army** (turn step 26, `expenses.md`): army effectiveness drops by up
  to 39 points. Desertions also need the military **payment** shortfall
  (`+0x1C6 < 0`), so an army that is paid but hungry loses effectiveness
  only. Verified exactly (issue #2): half fed (1 of 2), 100 → 81, no
  desertions.
- Before confirming, "Failure to feed your people/army will lead to
  civil war and/or loss of forces." / "Do you wish to reconsider your
  actions" loops back to the screen.

`+0x223` is overwritten, not added to, so it keeps only this turn's
shortfall.
