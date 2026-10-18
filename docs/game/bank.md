# Solar Bank (turn step 15)

`3e40:0000` (step 15 of `turn.md`; also reachable from the food market and
the expenses screen). Menu "Withdraw, take a Loan, Invest, Bonds,
Deposit, or Quit" (keys `QDWLBIS`, plus "See Investments"). In the
unregistered original the bank refuses entry ("You are not allowed to
visit the bank in the unregistered versions!"); the port has everything
unlocked (`DESIGN.md`). Partly transcribed, **not checked against the
game**: `RE-CHECK(formula)` in the port.

The bank balance is Empire `+0x19C`; a negative balance is a loan, repaid
through the yearly bill (`expenses.md`). One rate serves both savings and
loans: Galaxy int16 `+0x3BE` (3 in the sample), shown as a "daily
interest rate" for deposits and an "annual interest rate" for loans.

```
# Deposit (3e40:0771)
max_deposit = 0 if bank < 0 else min(money, 2,000,000,000 - bank)
              # "[SRE can only handle numbers up to ..., so some money
              #  will have to stay in the bank.]"

# Loan ('L', only when bank <= 0)
finance_charge = amount / 100 * rate          # "That will require a N finance charge"
yearly_payment = amount / 70 * rate + 1       # "The yearly payment is N"
if n[A] * 100 > planets + 8 * n[P]:           # "This bank rewards environmentalists ..."
    limit += limit / 2
# "Are you sure you want a loan"; "The bank is unable to find the full
# sum of money for loan."
```

## Interest (every turn, turn step 3, `48cb:2598`)

```
if -500,000,000 <= bank < 0:          # loan: the debt grows
    bank += bank / 100 * rate
if 0 < bank <= 1,000,000,000:         # savings
    bank += bank / 500 * rate
```

So with the default 3 %, savings earn 0.6 % per turn and a loan costs 3 %
per turn, on top of the yearly repayment billed by the expenses step.

`RE-CHECK(logic)`: not yet transcribed: the base loan limit, what the
finance charge is taken from, how `yearly_payment` reaches Empire
`+0x1A4`, withdrawals ("Your credit is overdrawn"), repayment ("How much
do you wish to pay back?"). Bonds and investments: below.

## Investments (bonds)

"Investments" are bonds: there is **no growth or crash of value over
time**. A bond pays a fixed amount at maturity; it "crashes" only when
its issuer cannot pay. Menu `1719:10b8`: List investments, Make an
investment, Configure your bonds, Kancel bond offers.

### The bond record (stream object, `0x6A` bytes, class `4c47:2773`)

| Offset | Content |
|---|---|
| `+0x02` | holder empire # (-1 once the holder is gone) |
| `+0x0C` | due time (time_t; "Hours" column = `(due - now + 1800) / 3600`) |
| `+0x10` | amount to pay at maturity (money) |
| `+0x18` | bond name, e.g. "Galactic Treasury Bonds" |
| `+0x66` | holder's turn counter (`+0x194`) at which it matures |
| `+0x68` | issuer empire #, -1 = Galactic Treasury |

A bond is due when the time is reached **and** the holder's turn counter
`>= +0x66` (`4c47:298d`, "whichever is later"). Due bonds are processed
at turn step 5 (`4c47:32f1`, which walks the whole timed-record queue
`Data/CovertOp`, shared with the delayed covert operations).

### Galactic Treasury Bonds (`1719:000a`)

```
price = 8500, payout = 10000, issuer = -1, due after 1 real hour
max   = min(money / 8500, 200000)
# maturity turns: count half-steps of the bank rate from 8.5M to 10M
x = 8_500_000; n = 0
while n < 200 and x < 10_000_000:
    x += x / (turns_per_day * 100) * bank_rate    # Galaxy +0x39E, +0x3BE
    n += 1
turns = max(n / 2, 5)
```

With the defaults (rate 3, 5 turns per day) `n = 28`, so 14 turns. The
price is subtracted from money.

### Player bonds (`1719:0b7d` configure, `1719:0394` buy)

An empire can offer its own bonds (Empire fields `+0x2A3..+0x2D1`,
`empire.md`). Defaults when first configured: price 8,500, payout 10,000,
10 turns, 1 hour, at most 1 outstanding. Limits: price ≤ 1,000,000,
payout ≤ 2,000,000, turns ≤ 100, hours ≤ 240, maximum outstanding
≤ 1000, and turns and hours cannot both be 0. The Galactic Coordinator
refuses a bond that is "too profitable":

```
reject if (payout - price) / (3 * turns + hours) * 30 > price    # 1719:0f58
```

The buy menu lists the Treasury and every other empire whose offer has a
price and fewer outstanding bonds than its maximum. Buying `n`:

- `n <= min(money / price, max_outstanding - outstanding)`;
- the issuer receives `n * price` into money, the overflow above the
  2,000,000,000 cap into the bank; if the bank overflows too, `n` is cut
  by the excess (rounded up to whole bonds): "Your financial team could
  only acquire N bonds at this time.";
- the buyer pays `n * price` from money; the issuer's outstanding count
  (`+0x2C3`) grows by `n`; maturity = buyer's turns + issuer turns, and
  issuer hours.

### Maturity (`4c47:2c42`) and the issuer's payment (`4c47:3bc9`)

1. The issuer pays (Treasury: always in full). An empire pays from money,
   then the bank; if still short it sells assets at **one third of their
   buy price**, repeated round by round while something is left to sell:
   100 soldiers, 100 fighters, 100 defense stations, 10 generals, 100
   heavy cruisers, 10 carriers, 10 covert agents, 100 food (for 200), 10
   population (for 100), then one planet of each type; only stocks above
   the chunk size are sold. The issuer is told "N credits were taken from
   you to pay for bond payoffs. Some of your assets had to be sold ...".
2. The holder is credited the full payout into the bank, then money,
   never above 2,000,000,000 each; the rest is kept in the record ("N
   credits have been re-invested because your bank was full.") and paid
   on a later turn.
3. Message: payout fully paid: "Your <bonds> have returned your
   investment, giving you N credits in the bank"; partly paid: "have
   crashed, giving you only N" (the unpaid part is taken back); nothing
   (issuer deleted, `4c47:284e` zeroes the payout): "have crashed!".
4. When the record is fully paid, the issuer's outstanding count drops
   by one.

`RE-CHECK(logic)`: the round-by-round sale order and the exact
overflow handling are read from the disassembly, not tested.
