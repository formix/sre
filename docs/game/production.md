# Production (turn step 8)

`4629:0b58` (step 8 of `turn.md`) calls `4629:0000`, which computes the
turn's production into a 0x4C-byte result, applies it to the empire, and
returns; `4629:0b58` then reports it and adds the light cruisers.
Transcribed from the disassembly. **Not yet checked against a sample**
(the two samples are 5 turns apart, with purchases in between), so every
formula is `RE-CHECK(formula)` in the port until a per-turn snapshot
confirms it.

Notation: `n[X]` = planet count of type X, `prod[X]` = the type's current
production per planet (`Planets[X] +0x8`, see `docs/formats/empire.md`).
All values are int32, divisions truncate toward zero (Borland `LDIV@`).
`rand()` is Borland's (0..32767); `rnd(k)` below means `rand() * k / 32768`
(0..k-1). "money +=" goes through the money class `28ec:00b3` (`money.md`).
`taxable` accumulates a value stored into Empire `+0x1BC` at the end.

## Order of evaluation

```
taxable = 0

# Food (result +0x10)
if n[F] != 0:
    food = max(n[F] * prod[F] - pollution / 10, 0)
    food_stock (+0x18C) += food

# Ore (result +0x0C)
if n[O] != 0:
    ore = n[O] * prod[O]
    if n[O] < 100:
        repeat n[O] times: ore += rnd(100)        # one rand() per planet
    ore = max(ore, 0)
    money += ore;  taxable += ore / 1000

# Supply (results +0x1C .. +0x36)
if n[S] != 0:
    p = n[S] * prod[S]
    soldiers   = p * pct_soldiers  (+0x297) / 100
    fighters   = p * pct_fighters  (+0x298) / 130
    stations   = p * pct_stations  (+0x299) / 170
    generals   = p * pct_generals  (+0x29C) / 700
    carriers   = p * pct_carriers  (+0x29B) / 950
    cruisers   = p * pct_cruisers  (+0x29A) / 1200
    spent      = (soldiers*10 + fighters*13 + stations*17 + generals*70
                  + carriers*95 + cruisers*120) / 10
    credits    = (p - spent) * 100
    add each unit to its Empire field; money += credits
    taxable += credits / 1000

# Tourism (result +0x08); two rand() calls, in this order
if n[T] != 0:
    a = rnd(1000); b = rnd(1000)
    tour = n[T] * (prod[T] + a - b - state * 350 - pollution / 10)
    tour = max(tour, 0);  money += tour;  taxable += tour / 1000

# Urban (result +0x04)
if n[U] != 0:
    urban = max(n[U] * (prod[U] - state * state), 0)    # state * state in 16 bits, the rest 32-bit (4629:0681..06ad)
    money += urban;  taxable += urban / 1000

# Petroleum (result +0x00, +0x14)
if n[P] != 0:
    oil = max(n[P] * oil_price(), 0)              # oil_price = 48cb:1196, below
    money += oil;  taxable += oil / 1000
    if oil_price() > 10000: taxable += oil / 3000  # called a second time
    pollution (+0x188) += max(n[P], 0)

# Anti-pollution (result +0x18)
if n[A] != 0:
    clean = clamp(n[A] * prod[A], 0, pollution)
    pollution = max(pollution - clean, 0)

# Research
if n[R] != 0:
    r = max(n[R] * prod[R], 0)
    research (+0x293) = min(research + r, 100000)

# Taxes (result +0x38)
if population > 0:
    tax = population * tax_rate (+0x1AA, int8) * 3 / (state + 1)
    for i in 0..24:                               # trade treaties
        if relation[i].kind == 2 and empire[i] has a name:
            tax += rnd(16) * empire[i].population # rand() << 4 >> 15
    tax = max(tax, 0);  money += tax;  taxable += tax / 1000

Empire +0x1BC = taxable                           # 28ec:0094

# Back in 4629:0b58, after the report of food:
if n[R] > 0:
    lc = n[R] * 10 / (light_cruisers / 70 + 10)
    if lc > 0: light_cruisers (+0x2F0) += lc
```

`state` is Empire `+0x190` (int16, 0..7). `relation[i]` is the 4-byte
entry at Empire `+0x0EC + 4*i`, `kind` its low 5 bits of byte 1.

The `rand()` call order matters for reproducing a turn exactly: ore
(per planet, only below 100 ore planets), then tourism (two), then trade
treaties (one per treaty partner).

## Petroleum price (`48cb:1196` → `5221:03b4`), verified

`oil_price()` recomputes and returns Galaxy int32 `+0x3B6` (1900 when
the flag `DS:3ee6` is 0, which never happened in the samples):

```
price = clamp(300 * planets / (petroleum + 10), 700, 100000)
```

summed over **all 25 empire slots**. An unused slot keeps the starting
values of `48cb:0254` (27 planets, no petroleum), so in a young galaxy the
unused slots weigh heavily. Verified on the re-check samples: one empire
with 61 planets (15 petroleum) gives 300 × (61 + 24 × 27) / 25 = 8508; two
empires with 315 planets (45 petroleum) give 5105 per planet, paid exactly
(102,100 for 20 planets); 389 planets (65 petroleum) give 4040 (161,600 for
40 planets).

**Port difference** (decided 2026-10-21): the remake counts only the
existing empires, so prices no longer depend on unused slots.

## Report strings (4629:0b58)

"megatons of food grown" / "... were grown, due to excessive pollution",
"light cruisers were produced by your research planets", "Your supply
planets produce ...", "credits worth of ore has been mined", "credits have
been earned from tourist attractions" (+ "possibly due to the poor
conditions in your empire"), "credits were collected as trade taxes on
urban planets", "credits have been earned from petroleum pumping",
"exatons of pollutants have been ... the galactic atmosphere", "You
collect ... credits in taxes".

## Production drift (turn step 27, `14f6:02a6`), verified

After the turn, each planet type's current production per planet
(`Planets[t] +0x8`) moves toward its base value (`+0x4`):

```
for t in 0..9:
    d = base - current if base >= 0 else 0
    if d >= 30 or d <= -30: current += d / 30      # truncates toward zero
    elif base > current:    current += 1
    elif base < current:    current -= 1
```

On the `turn5` → `turn6` sample this gives exactly the observed values
(Ore 2455 → 2447, Tourism 3031 → 3019, Education 34 → 33, Food 48 → 47,
Urban 205 → 204). Current production starts above base after a reset and
is raised by research (`events.md`), then decays back.
