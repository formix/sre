# Food market and feeding (turn step 12)

`512e:018b` (step 12 of `turn.md`): the food market ("Food is in ...
demand", "Current quantity available is ...", Buy / Sell / Visit Bank /
Continue), then the feeding screen ("Your people require N megatons",
"Your Army needs N", "Failure to feed your people/army will lead to civil
war and/or loss ...", "Do you wish to reconsider your actions").
Transcribed from the disassembly, **not yet checked against a sample**:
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

# 512e:0072  demand word shown with the price: thresholds 10, 20, 40, 60,
# 80 on food_price (strings DS:3be1, 3bea, 3bee, 3bf7, 3bfe, 3c03).
```

## Market

```
surplus   = food_stock (+0x18C) - need_people - need_army
buy_price = food_price(surplus)        # your own surplus moves the price
sell_price = buy_price / 2

Buy N  (N <= min(money / buy_price, galaxy.food_market);
        the suggested amount is the shortfall, clamped to that maximum):
    money -= N * buy_price                       # money class 28ec:0199
    if coordinator_treasury < 1,500,000,000:
        coordinator_treasury += N * buy_price / 1000
    food_stock += N;  galaxy.food_market -= N

Sell N (N <= food_stock):
    money += N * sell_price
    coordinator_treasury = max(coordinator_treasury - N * sell_price / 1000, 0)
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

`RE-CHECK(logic)`: the exact starvation consequences (`512e:0c40` ..
`0e16`) are not transcribed yet.
