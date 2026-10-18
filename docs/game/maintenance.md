# Maintenance (hourly and daily)

`5680:0c52`, run inside the game lock (`5221:04a8` / `04c2`). Partly
transcribed from the disassembly, **not checked against the game**:
`RE-CHECK(formula)` in the port. Notation as in `production.md`; `now`
is the current time (`DS:bbb9`), Galaxy fields are in
`docs/formats/galaxy.md`.

Nothing runs once `now` is past Galaxy `+0x50` (an end date; after a
reset it is `0x7FFEC750`, Jan 2038, i.e. "never").

## Planet regeneration (`1c59:0855`, first thing in the maintenance)

```
if now > galaxy.last_regen (+0x48) and galaxy.regen_seconds (+0x38C) > 0:
    if galaxy.planets_market (+0x392) < 30000:
        n = (now - last_regen) / (regen_seconds + 1)
        if n > 0:
            planets_market += n
            last_regen += n * (regen_seconds + 1)
    else:
        last_regen = now
```

Verified in size on the samples: the market went from 44 to 28,544
between two sessions (3-second setting, about 32 hours of game clock).

## Local-play defaults (`5221:0112`)

Sets the Galaxy to: maintenance every day, food market 7,000,000,
regeneration 3 seconds, 100 planets in the market, no per-turn planet
limit (...). Probably applied for "This game is configured for LOCAL PLAY
ONLY" (`RE-CHECK(logic)`: when it is called).

## Hourly ("Running hourly maintenance...")

```
while now - galaxy.last_hourly (+0x3BA) > 3600:
    for p in 1..9: pirate_hourly(p)       # 4b5f:034a, below
    galaxy.last_hourly += 3600
```

### Pirate growth (`4b5f:034a`)

For each pirate team `n` (its number `+0x20`, 1..9), once per elapsed
hour (its own time stamp is `+0x22`). `pl[t]` = the pirate's planets of
type `t` (`+0xB4 + 2*t`, `PETFROGUSA`). Each line applies only while the
stock is below its cap. Caps and constants are transcribed; the exact
form of the growth terms is `RE-CHECK(formula)` (the `/ 10` and shift
operands were read from compact listings).

| Stock | Cap | Growth per hour |
|---|---|---|
| soldiers `+0x98` | n × 3000 | `rnd(100)` + supply planets × 5 / 10 |
| fighters `+0x9C` | n × 3000 | `rnd(100)` + supply planets (shifted) / 10 |
| heavy cruisers `+0xA4` | n × 3000 | `rnd(100)` + supply planets / 10 |
| defense stations `+0xA0` | n × 3000 | `rnd(100)` + supply planets (shifted) / 10 |
| carriers `+0xA8` | n × 300 | `rnd(10)` + supply planets / 10 |
| generals `+0xAC` | n × 300 | `rnd(10)` + supply planets / 10 |
| covert agents `+0xB0` | n × 500 | `rnd(10)` |
| food `+0x94` | n × 10,000,000 | `rnd(30)` + food planets × 6 |
| credits `+0x90` | n × 10,000,000 | n × 10000 + pl[P] × 230 + pl[E] × 50 + pl[T] × 260 + pl[O] × 210 + pl[U] × 70 |
| covert agents `+0xB0` (again) | n × 10000 | + pl[G] |

So higher-numbered teams grow bigger, and the planets they take in
revolts (`events.md`) make them richer.

## Daily ("Running daily maintenance...")

Runs when `now - galaxy.last_daily (+0x40) >= days (+0x39C) * 86400`, in
this order:

1. **Backups**: every `Data/X.II` is copied to `Backup/X.II`.
2. **News**: `News/NEWS9.MSG` is deleted and `NEWS0..8` shift up one day.
3. **"Searching for illegal nuclear bomb traders..."** (`5b69:0228`), then
   the daily news (`5680:0160`, newspaper state Galaxy `+0x3C0`) and
   investments (`4c47:32f1`).
4. **Nuclear weapons supply**, presumably:
   ```
   g.x3B2 += 2 if g.x3B2 > 400 else 5 if g.x3B2 > 300 else 15
   if g.x3B4 < 30: g.x3B4 += 1
   ```
5. **Psionic bomb price** (Galaxy `+0x3C2`, `events.md`): `price = max(price * 15 / 20, 5,000,000)`.
6. **"Checking top scores and lottery..."**:
   - The lottery draw: `winner_ticket = rand() * tickets / 32768` with
     `tickets` = Galaxy `+0x3A4` (no draw when 0); each empire's tickets
     are Empire int16 `+0x172`, cleared after the draw; the winner and
     prize are stored in Galaxy `+0x3A6..0x3AA`. `RE-CHECK(logic)`: the
     payout itself is not transcribed.
   - The day's Masters, one pass over all empires:
     ```
     best = {solar: 10000, planet: 300, weapons: 50000}   # minimums
     for each empire e, for (title, value) in
             (solar, score), (planet, planets), (weapons, net worth):
         if value(e) > best[title] * 3 / 2:
             master[title] = e;  best[title] = value(e)
         elif value(e) >= best[title]:
             master[title] = none;  best[title] = value(e)
     ```
     A Master needs a 50 % lead over everyone else (and over the minimum).
     Masters are Galaxy `+0x396` (Solar), `+0x398` (Planet), `+0x39A`
     (Weapons), -1 = none.
   - Rewards: each Master gets tournament points in Empire int32 `+0x178`
     from the resources `Points.SolarMaster` (default 5),
     `Points.PlanetMaster` (1), `Points.WeaponsMaster` (1). The Solar
     Master also gets `money += coordinator_treasury * 10` while the
     treasury only loses 1 % (`treasury -= treasury / 100`); as in the
     original. ("... has been chosen today's Solar Master, and has
     received a N credit bonus!")
7. **Defense pacts of a new Weapons Master** (`5680:19b4`..`1d71`): when
   the Weapons Master changes ("X has been chosen the new Weapons Master")
   and the new one has more than 500 planets, each of its treaties that
   carries an ally contribution (soldiers % or cruisers % > 0, i.e. the
   defense pacts) is turned into a Neutrality/Peace Treaty (kind 1) on
   both sides, keeping byte 0 (", and lost some defense pacts").
8. **Interest rate** (Galaxy `+0x3BE`), only when the game is registered
   (`System +0x128`; the port is always "registered"):
   ```
   if rate < 3:      rate += 2   # "go up to N% as the galaxy's economy booms!"
   elif rate > 10:   rate -= 3   # "fall sharply to N% as pirate raids increase!"
   elif rnd(8) == 0: rate -= 2   # "fall to N% in response to a weakening economy."
   elif rnd(5) == 0: rate -= 1   # "fall slightly to N%."
   elif rnd(3) == 0: rate += 1   # "rise to N%."
   ```
9. `galaxy.last_daily = now`, `galaxy.last_hourly = now`.

Bank interest is not part of the maintenance: it is applied every turn
(`bank.md`). `RE-CHECK(logic)`: the deletion of dead and inactive players (`DeleteDeadPlayers`,
`InactiveTimeOut`) and the turn reset are not found in this function yet.
