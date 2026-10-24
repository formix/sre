# Money (`28ec`)

Money, bank balances and other large sums are `long`s handled by a small
class in segment `28ec` (resident code). The rules call it instead of a
plain `+=` or `-=`, so a sum never overflows. Read from the disassembly;
the bounds are compared exactly as below.

```
# 28ec:00b3  value += amount   (a negative amount is a debit)
chunk = 0x10000000
while chunk > 0:
    while value < 2,000,000,000 and chunk <= amount
          and value + chunk does not overflow:
        value += chunk;  amount -= chunk
    chunk /= 2

# 28ec:0199  value -= amount   (a negative amount is a credit)
chunk = 0x10000000
while chunk > 0:
    while value > -2,000,000,000 (0x88CA6C00) and chunk <= amount
          and value - chunk does not overflow:
        value -= chunk;  amount -= chunk
    chunk /= 2

# 28ec:003d  stores the result; 28ec:0094 stores a value (no checks)
```

Below the limit the result is exact. Once the value reaches 2,000,000,000
nothing more is added, and the rest of the amount is lost; the last chunk
can take the value a little past the limit (from 1,900,000,000, adding
500,000,000 gives 2,034,217,728). Debits stop the same way near
-2,000,000,000.

The remake implements both in `sre-core/src/money.rs`.
