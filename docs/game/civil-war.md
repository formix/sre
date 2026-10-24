# Civil war, riots and the Coordinator's aid (turn steps 24-25)

Transcribed from the disassembly, **not yet checked against a sample**
(except the insurgent riots, verified in issue #1): every other formula is
`RE-CHECK(formula)` in the port. Notation as in
`production.md`.

## Coordinator favor (step 24, `48cb:2731`)

Empire int32 `+0x1B0` is the Galactic Coordinator's favor toward the
empire. Each turn:

```
if favor < 0: favor += 1
if favor > 0: favor -= 2
if (planets - n[P]) / 10 < n[A]: favor += 1     # enough anti-pollution
```

Favor pays for the Coordinator's recovery aid below; using nuclear or
chemical weapons "seriously angers It" (attack code, not yet read).

## Coordinator's allowance (session start, `48cb:232d`)

Paid by `1e7b:0f61`, once per play session before the turn loop
("You receive N credits from the Galactic Coordinator!"):

```
if turn (+0x194) >= next_allowance (+0x19A):
    divisor = 400 if turn < -25 else 300 if turn < 1 else 100
    amount = max(coordinator_treasury (Galaxy +0x3AC) / divisor, 0)
    money += amount;  coordinator_treasury -= amount
    next_allowance = turn + turns_per_interval (Galaxy +0x39E)
```

So an empire gets it at most once per day's worth of turns, and
protected empires (turn < 1) get a third of what established ones get.
Verified exactly (issue #9, `verification.md`): a new empire at turn -20
got 9980 / 300 = 33 and `+0x19A` went from -20 to -15; the other
empire, at turn -16 with `+0x19A` = -15, got nothing.

## Civil war (step 25, `44e1:07cc`)

Two kinds, flagged in Empire byte `+0x1C4` by earlier turn steps: bit 0
by unpaid planets (`expenses.md`), bit 1 by starving people (`food.md`). `violence_up()` is `1c59:0009`
(violence level + 1, max 7).

```
if flags(+0x1C4) & 1:                         # planned civil war
    violence_up()
    lost = 0
    for t in 0..9:
        loss = min(plan[t], Planets[t].count)  # plan = int32[10] at +0x1C7
        galaxy.planets_in_market += loss
        Planets[t].count -= loss;  lost += loss
    pct = lost * 100 / planets                 # planets after the loss: can pass 100
                                               # (the remake caps the losses at 100 %)
    killed = pop * pct / 100;  pop -= killed
    lose_military(pct)
    size = "minor" if pct < 20 else "small" if pct < 30 else
           "large" if pct < 50 else "major" if pct < 70 else "disastrous"

elif flags(+0x1C4) & 2:                       # insurgents (riots), verified
    pct = clamp(int32(+0x223) * 100 / pop, 0, 30)   # pop after step 22
    pop -= pop * pct / 100
    violence_up()
    for t in 0..9:
        loss = Planets[t].count * pct / 100
        galaxy.planets_in_market += loss;  Planets[t].count -= loss
    lose_military(pct)
    size = "inconsequential" if pct < 10 else "minor" if pct < 20 else "major"
                                              # DS:209a, 20aa, 20b0

lose_military(pct) (44e1:04f2): each of soldiers, fighters, defense
stations, heavy cruisers, generals, carriers and light cruisers loses
unit * pct / 100, rounded down (verified: 106 heavy cruisers at 4 % lose 4).
```

Reports: "Your people are in riots due to ...", "N million people were
killed in the riots.", "..., your empire plunges into a ... CIVIL WAR!",
"You lose N planets (total ...)", "You also lose ...", "... but your
officials prevent a civil war from breaking out." An option "Display hints
to avoid civil wars" explains the causes (tourism vs. ore, pollution from
petroleum, food, loans).

## Coordinator aid (end of `44e1:07cc`)

Offered ("The Galactic Coordinator offers to give you some funds to
recover from ...", "Do you accept") when all hold:

```
favor >= 25 and pct > 25
and money + bank < 100,000,000
and soldiers + fighters + defense_stations + cruisers + agents < 2000
and planets < 300
```

If accepted: `favor -= 25`; `money += min(old_favor, 100) * planets * 15`
("You receive N credits", "The Galactic Coordinator wishes you luck in
rebuilding your empire!").
