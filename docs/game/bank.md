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
do you wish to pay back?"), bonds, and investments (`Bank.Investments`,
step 5 `4c47`).

## Investments (partial)

Investments are stream objects (segment `4c47`, saved through the
`1629` stream classes) listed with Credits / Turn / Hours (`4c47:29cb`).
A record holds the owner empire # (`+0x02`), its current value (`+0x10`)
and a name (`+0x18`). When one matures, `4c47:2c42` credits the value to
the bank in chunks that never pass 2,000,000,000 ("Your ... have returned
your investment, giving you N credits" / "have crashed, giving you only N
credits in the bank"). Turn step 5 (`4c47:32f1`) walks the list through
virtual methods. `RE-CHECK(logic)`: where the value grows or crashes is
not found yet.
