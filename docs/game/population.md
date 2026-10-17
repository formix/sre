# Population (turn step 22)

`5f37:0000` (step 22 of `turn.md`). Population is in millions (Empire
`+0x184`). Transcribed from the disassembly, **not yet checked against a
sample**: every formula is `RE-CHECK(formula)` in the port. Notation as in
`production.md` (`rnd(k)` = `rand() * k / 32768`, divisions truncate toward
zero); `planets` = total planets, `state` = violence level (`+0x190`),
`tax` = tax rate (`+0x1AA`), `pollution` = `+0x188`.

The `rand()` calls happen in this order: births, deaths, then the
"people love thee" roll.

```
# births
births = (pop + n[U]*101 + planets/2) / (rnd(10) + 23) + 1

# deaths (crowding)
deaths = pop * (pop / (rnd(10) + 17)) / (planets + 1) / 10

# emigration
emig  = pop * (state*state + 1) / 80
emig += emig * (tax*tax + 1) / 200
emig += planets * n[T] / 100000
emig += pollution / 100

# immigration
immig = (pop + 36 * n[E] * prod[E]) / (state*state + 50)
immig = immig * (100 - tax) * (100 - tax) / 10000

# more deaths
deaths += n[O] / 10                              # mining
poll_deaths = max(pollution * 10 / (planets + 1), 0)
deaths += poll_deaths

emig = max(emig, 0)
if pop > 2,000,000,000: immig = 0; births = 0

# never lose more people than there are
k = 0
while emig + deaths > pop and k < 100:
    emig -= emig / 7;  deaths -= deaths / 7;  k += 1
while emig + deaths > pop: emig -= 1
deaths = min(deaths, pop)

births, deaths, immig, emig = max(each, 0)
poll_deaths = min(poll_deaths, deaths)

pop = max(pop + births + immig - emig - deaths, 0)
```

Report (each line only when its value is positive): "N million people
were born in your empire", "N million citizens die[, including N million
from galactic pollution]", "N million people immigrate to your empire",
"N million citizens emigrate from your empire", "A net population change
of N million people".

"Your people love thee and hope you rule forever!" is printed when
`rnd(10) == 0`, bits 0..3 of Empire byte `+0x1C4` are clear, pollution is
0, Empire int32 `+0x1B0` > 0 and the violence level is 0. It has no other
effect.

After the report, `43df:0f44` is called (desertions, see `turn.md`).
