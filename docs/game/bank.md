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

Menu keys: **D** deposits (or, with a loan, repays), **W** withdraws
(only with savings), **L** takes a loan (only when the balance is ≤ 0),
**I** lists investments, **B** bonds (both `Investments` below).

```
# Deposit / repay ('D', 3e40:0761)
if bank >= 0:   max = min(money, 2,000,000,000 - bank)
                # "[SRE can only handle numbers up to ..., so some money
                #  will have to stay in the bank.]"
else:           max = money        # "You have loaned N credits at R%
                                   #  annual interest rate. How much do
                                   #  you wish to pay back?"
money -= amount; bank += amount    # paying more than the loan leaves savings

# Withdraw ('W', only when bank > 0, 3e40:09e3)
max = min(bank, 2,000,000,000 - money)
# moved in steps of 10,000,000 while money < 1,990,000,000, then of
# 10,000 while money < 2,000,000,000 (avoids overflow); same result.

# Loan ('L', only when bank <= 0, 3e40:0c8a)
limit = turns_played * 35                           # Empire +0x194
      + soldiers * 3 + fighters * 8 + stations * 10
      + heavy_cruisers * 10 + generals * 13 + food / 31
      + 230 * (n[E] + n[T] + n[U]) + 500 * (n[O] + n[F])
      + 400 * n[S] + 330 * n[G] + 50 * n[R] + 1100 * n[A]
      + 150,000                                      # 3e40:00f0..02d5
available = limit + bank                             # bank <= 0 here
if available <= 0: "Your credit is overdrawn."
if planets + 8 * n[P] < 100 * n[A]:                  # "This bank rewards
    available += available / 2                       #  environmentalists ..."
# "At a R% annual interest rate, how much do you wish to borrow?" MAX=available
finance_charge = amount / 100 * rate                 # "That will require a N finance charge"
yearly_payment = amount / 70 * rate + 1              # "The yearly payment is N"
# "Are you sure you want a loan"
bank  -= amount + finance_charge                     # the charge is added to the debt
money += amount
Empire[+0x1A4] += yearly_payment                     # billed by expenses.md
```

If the loan would push money past 2,000,000,000 ("The bank is unable to
find the full sum of money for loan."), it is paid out in steps of
10,000,000 (debt + 10,000,000 + 100,000 × rate each) while money <
1,990,000,000, then of 10,000 (debt + 10,000 + 100 × rate each) until money
reaches 2,000,000,000 or the amount is used up. That path skips the
`+0x1A4` update (`3e40:1116` jumps past it), so a capped loan adds no
yearly payment: a bug of the original (`original-bugs.md`).

## Interest (every turn, turn step 3, `48cb:2598`)

```
if -500,000,000 <= bank < 0:          # loan: the debt grows
    bank += bank / 100 * rate
if 0 < bank <= 1,000,000,000:         # savings
    bank += bank / 500 * rate
```

So with the default 3 %, savings earn 0.6 % per turn and a loan costs 3 %
per turn, on top of the yearly repayment billed by the expenses step.

`RE-CHECK(formula)`: all of the above is read from the disassembly, not
yet checked against a game; planet letters as in `empire.md`
(`PETFROGUSA`).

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

## In the remake

`crates/sre-core/src/bank.rs` and `bonds.rs`, screens in
`crates/sre/src/bank.rs`. Choices made where the code is unclear (each
tagged `RE-CHECK` in the source):

- The bank opens at turn step 15, from the food market ("[V]isit the
  bank") and from the bill when the money does not cover it ("Do you wish
  to visit the bank").
- Invest and Bonds are always offered (the original gates them behind the
  resource `Bank.Investments`; the remake has everything unlocked). `I`
  buys bonds, `B` opens the investments menu, `S` lists the bonds held.
- One bond record per purchase, holding its count; the issuer's
  outstanding count drops by that count when the issuer pays.
- Planets an issuer sells to pay its bonds go back to the Galaxy market.
- A payout that does not fit in the holder's bank and money stays in the
  record, already paid by the issuer, and is delivered on a later turn.
- The issuer, who is not playing, is told at the start of its next turn
  (a notice, `crates/sre-core/src/notice.rs`).
- A capped loan bills the yearly payment of what was lent
  (`docs/original-bugs.md`).

