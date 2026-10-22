# Expenses (turn step 11)

`5e47:0b9f` (step 11 of `turn.md`) shows the yearly bill "Your empire
requires N credits this year. You have M", offers "Pay everything
automatically" or a visit to the bank, then asks for each line (payment
input in `5e47:09e3`, "You must pay at least ..."). The amounts come from
`5e47:0000`, which fills a 0x18-byte bill. Applying the payments
(`5e47:03f6`) is below; its consequences land in later turn steps
("Not paying for maintenance of your empire may lead to DISASTEROUS
consequences").

Transcribed from the disassembly, **not yet checked against a sample**:
every formula is `RE-CHECK(formula)` in the port. Notation as in
`production.md`; `planets` = total planet count (`1c59:004b`), `state` =
Empire `+0x190`.

## Bill (`5e47:0000`)

Listed in the order the bill presents them.

```
# +0x10  "Maintaining your planets requires"
if not inflation (Galaxy +0x384 == 0):
    f = -1400
    v = planets + 500
    while v >= 8: f += 800; v = v / 8
    f += LOG8[v]                    # v in 0..7
    planets_cost = planets * f      # ~ planets * (800*log8(planets+500) - 1400)
else:
    planets_cost = planets * (turn + 1000)       # turn = Empire +0x194
planets_cost = max(planets_cost, 0)

LOG8 = [0, 86, 266, 422, 533, 619, 689, 748]   # table at 5e47:03c6
# 800*log8(v) rounded down for v = 2..7; v = 1 gives 86, not 0 (keep it).

# +0x0C  "For your loan, the bank requires that you pay back"
loan_payment = 0
if bank < 0:                                    # a negative bank balance is a loan
    loan_payment = Empire int32 +0x1A4
    if loan_payment + bank > 0: loan_payment = -bank

# +0x00  "Your military requires"
military = soldiers*2 + fighters*4 + cruisers*12 + light_cruisers*10
         + defense_stations*5

# +0x08  "Violence within your empire can be reduced by spending"
violence = (planets + population*2) * ((state + 1) / 2)

# +0x04  "Your Army's effectiveness can be raised by spending"
upkeep = (fighters*30 + soldiers*15 + generals*75 + cruisers*50
          + light_cruisers*30) / 10 + 17
gap = min(100 - army_effectiveness, 20)         # Empire int8 +0x170, 0..100
effectiveness = upkeep / 100 * gap               # verified (issue #11): 715 / 100 * 19 = 133

# +0x14  "The Galactic Coordinator asks that you donate"
donation = taxable (Empire +0x1BC) * galactic_tax_rate (Galaxy +0x3B0)
if coordinator_treasury (Galaxy +0x3AC) > 1,500,000,000: donation = 0
```

Since `taxable` is the turn's income divided by 1000 (`production.md`),
the donation is the tax rate "per 1000 credits" asked at reset.

## Paying the bill (`5e47:03f6`)

Called with the bill and `paid`, a struct of the same layout holding what
the player chose to pay for each line. Lines are processed in this order:

```
# military (+0x00)
if paid.military < bill.military:
    short = (paid.military - bill.military) / (bill.military / 100 + 1)  # <= 0, percent
    int8 +0x1C5 = short
    int8 +0x1C6 = army_effectiveness + short
    flags(+0x1C4) |= 8                         # desertions next (step 26)

# army effectiveness (+0x04)
per_point = bill.effectiveness
if army_effectiveness < 100:
    per_point = per_point / min(100 - army_effectiveness, 20)
paid.effectiveness = min(paid.effectiveness, bill.effectiveness * 3 / 2)
while paid.effectiveness >= per_point and per_point > 0:   # verified (issue #11): 150 at 15/point = +10
    army_effectiveness = clamp(army_effectiveness + 1, 0, 100)
    paid.effectiveness -= per_point

# violence (+0x08)
if paid.violence >= bill.violence - bill.violence / 10 and violence > 0:
    violence -= 1

# loan (+0x0C)
bank += paid.loan                              # money class 28ec:00b3
if bank >= 0: loan_payment (+0x1A4) = 0

# planets (+0x10): not paying plans a civil war
if paid.planets < bill.planets:
    short = (bill.planets - paid.planets) / (bill.planets / 1000 + 1)   # per mille
    k = (planets - 3 * n[G]) * short / 2000    # government planets soften it
    if k > 0:
        r = clamp(planets / k, 1, 10000)
        flags(+0x1C4) |= 1
        total = 0
        for t in 0..9: plan[t] = Planets[t].count / r;  total += plan[t]
        repeat at most 100 times while total < k:
            t = rnd(10)
            if Planets[t].count > plan[t]: plan[t] += 1;  total += 1
        # plan = int32[10] at +0x1C7, executed by the civil war step

# donation (+0x14)
if paid.donation > bill.donation:
    extra = (paid.donation - bill.donation) / (taxable + 1)
    if extra > 1000: extra -= 1000             # as in the original
    if extra > 0: favor (+0x1B0) += int16(extra)
coordinator_treasury (Galaxy +0x3AC) += paid.donation / 1000

# efficiency (+0x1B4)
if planets > 0 and taxable < 2,000,000:
    efficiency = (taxable * 1000 - sum of all six bill lines) / planets
```

Turn-5 sample: efficiency 1090 with taxable 625 and 357 planets implies a
bill of about 236,000 credits, consistent in size with the formulas.

## Military consequences (turn step 26, `44e1:0000`)

```
if int8 +0x1C6 >= 0:                            # verified (issue #2)
    army_effectiveness = clamp(army_effectiveness + int8 +0x1C5, 0, 100)
else:
    army_effectiveness = 0
    if flags(+0x1C4) & 8:
        d = clamp(-int8 +0x1C6, 0, 20)          # percent
        each of soldiers, fighters, defense stations, heavy cruisers,
        generals, carriers, light cruisers loses unit * d / 100
        # "N troops desert you", "N generals leave your army",
        # "fighters decay due to lack of maintainance funds", ...
```

Flag bits 0..3 of `+0x1C4`, `+0x1C5` and `+0x1C6` are cleared by
`1e7b:0f61` and when an empire is created (`48cb:0254`). `1e7b:0f61` is
called (conditionally, `1e7b:0532`) by the play-session function
`1e7b:0197` **before** its turn loop (`1e7b:0669` calls the turn driver),
so once per session. They are **also cleared during every turn**
(observed in issue #10: a hungry turn's −21 was not applied again in the
next turn of the same session); the clearing step is not located yet
(`RE-CHECK(field)`), so the port clears them at the start of each turn.

## Empire fields found here

- `+0x170` int8: army effectiveness, percent (100 after reset).
- `+0x190` int16: violence/unrest level 0..7 (`state`).
- `+0x19C` int32: bank balance; negative = loan.
- `+0x1A4` int32: loan payment due per year.
- `+0x1B4` int32: efficiency (income per planet after expenses).
- `+0x1C4` flags: bit 0 planned civil war, bit 3 army shortfall (unpaid
  or underfed military).
- `+0x1C5`, `+0x1C6` int8: military payment shortfall and resulting
  effectiveness.
