# Maintenance (hourly and daily)

`5680:0c52`, run inside the game lock (`5221:04a8` / `04c2`). Partly
transcribed from the disassembly, **not checked against the game**:
`RE-CHECK(formula)` in the port. Notation as in `production.md`; `now`
is the current time (`DS:bbb9`), Galaxy fields are in
`docs/formats/galaxy.md`.

Nothing runs once `now` is past Galaxy `+0x50` (an end date; after a
reset it is `0x7FFEC750`, Jan 2038, i.e. "never").

## Hourly ("Running hourly maintenance...")

```
while now - galaxy.last_hourly (+0x3BA) > 3600:
    for p in 1..9: pirate_hourly(p)       # 4b5f:034a, not transcribed
    galaxy.last_hourly += 3600
```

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
7. Relation entries (Empire `+0x0EC`) are cleared in two loops
   (`5680:1a56` .. `1d71`, "... and lost some defense pacts");
   `RE-CHECK(logic)`: conditions not transcribed.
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
