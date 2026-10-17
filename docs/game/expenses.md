# Expenses (turn step 11)

`5e47:0b9f` (step 11 of `turn.md`) shows the yearly bill "Your empire
requires N credits this year. You have M", offers "Pay everything
automatically" or a visit to the bank, then asks for each line (payment
input in `5e47:09e3`, "You must pay at least ..."). The amounts come from
`5e47:0000`, which fills a 0x18-byte bill. Applying payments (and the
consequences of not paying: "Not paying for maintenance of your empire may
lead to DISASTEROUS consequences") is in `5e47:03f6`, not yet transcribed.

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
effectiveness = upkeep / 100 * gap

# +0x14  "The Galactic Coordinator asks that you donate"
donation = taxable (Empire +0x1BC) * galactic_tax_rate (Galaxy +0x3B0)
if coordinator_treasury (Galaxy +0x3AC) > 1,500,000,000: donation = 0
```

Since `taxable` is the turn's income divided by 1000 (`production.md`),
the donation is the tax rate "per 1000 credits" asked at reset.

## Empire fields found here

- `+0x170` int8: army effectiveness, percent (100 after reset).
- `+0x190` int16: violence/unrest level 0..7 (`state`).
- `+0x19C` int32: bank balance; negative = loan.
- `+0x1A4` int32: loan payment due per year.
