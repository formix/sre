# Attacks and covert operations (turn steps 14 and 20)

Transcribed from the disassembly, **not checked against the game**:
`RE-CHECK(formula)` in the port. Notation as in `production.md`;
`rnd(k)` = `rand() * k / 32768`.

## Attack menu (step 20, `508f:0121`)

"Attack Options": Conventional Invasion (`3b7a:0325`), Guerilla Ambush
(`545d:0000`), Pirate Raid (`5fdf:0297`), Spy on Pirates (`5fdf:19d9`),
Nuclear Offensive (`5c5b:060b`), Chemical Warfare (`5c5b:0f19`), Psionic
Attack (`5c5b:1862`). The target is chosen with `5221:1539` / `14d3`;
"The Galactic Coordinator will not let you attack more than N times per M
turns": attacks (other than pirate raids) are counted in Empire `+0x229`
and refused once it reaches the resource `Attacks.Maximum` (default -1 =
no limit; `508f:04b9`). Resources `Attacks.Conventional`, `Guerilla`,
`PirateRaid`, `PirateSpy`, `Nuclear`, `Chemical` enable each type
(`RESOURCE.DOC`; for nuclear and chemical they control acquiring the
weapons, not using them). Nuclear and
chemical attacks anger the Coordinator. Only the conventional invasion is
transcribed so far.

## Conventional invasion (`3b7a:0325`)

`5c5b:0000` first checks that the attack is allowed. The attacker then
chooses how many soldiers, fighters, light cruisers and heavy cruisers to
send ("Take how many ...?"; enough generals and carriers are needed to
lead them, "You do not have enough generals and carriers to lead all your
forces into battle"). The treaty between the two empires is then reset
(`3b7a:0884`, same rule as below).

### Forces

Four pools per side, paired:

| Pool | Attacker | Defender |
|---|---|---|
| 0 | soldiers sent | soldiers + drafted + allies' soldiers |
| 1 | fighters sent | defense stations |
| 2 | heavy cruisers sent | heavy cruisers + allies' cruisers |
| 3 | light cruisers sent | light cruisers |

The defender drafts `drafted = population / 100 * draft_rate` soldiers
(Empire int8 `+0x1AD`; "N soldiers are drafted") and loses `drafted / 10`
million people. Allies send soldiers and heavy cruisers ("'s allies send
N soldiers and N heavy cruisers", `3b7a:0bc4`):

```
for each live empire e (all 25 slots):
    t = e.treaty[defender]                  # the ally's own entry
    if t.status == 0:                       # no proposal/break pending (verified, issue #8:
                                            # an ally whose "Accepted" was not yet seen sends nothing)
        ally_soldiers[e] = e.soldiers / 100 * t.soldier_pct        # bits 25..31
        ally_cruisers[e] = e.heavy_cruisers / 100 * t.cruiser_pct  # bits 18..24
```

Verified (issue #8): 200 / 100 × 50 = 100 soldiers and 56 / 100 × 10 = 0
heavy cruisers (the division comes first); drafted = 1103 / 100 × 5 = 55,
and the defender lost 5 million people.

The treaty kind is not tested: the percentages are only non-zero for
defense treaties (Minor Alliance 20/20, Armed Defense 60/0, Cruiser
Protection 0/60, Total Defense 40/40, Custom as set). An ally whose own
army is busy elsewhere still sends its full share (nothing is reserved).

For each pool pair, a hit removes `chunk[i] = (attacker[i] +
defender[i]) / 50 + 1` units (computed once, before the battle).

### Battle

```
init_att = sum(attacker pools); init_def = sum(defender pools)
round = 0
repeat:
    # eight duels; "loses(order)" removes chunk[i] from the first pool in
    # `order` that is not empty (3b7a:0035), never below 0
    if round >= 3 and rnd(200) < defender.army_eff + 90:
        attacker loses (soldiers, heavy, fighters, light)
    if round >= 3 and rnd(200) < attacker.army_eff + 90:
        defender loses (soldiers, heavy, stations, light)
    if round >= 2 and rnd(200) < 100:
        attacker loses (fighters, soldiers, heavy, light)
    if round >= 2 and rnd(200) < 100:
        defender loses (stations, soldiers, heavy, light)
    if round >= 5 and rnd(200) < defender.cmd_ship / 2 + 50:
        attacker loses (heavy, DEFENDER light, fighters, soldiers)   # see note
    if round >= 5 and rnd(200) < attacker.cmd_ship / 2 + 50:
        defender loses (heavy, light, stations, soldiers)
    if rnd(200) < 100:
        attacker loses (light, heavy, fighters, soldiers)
    if rnd(200) < 100:
        defender loses (light, heavy, stations, soldiers)
    round += 1
until round > 77
   or sum(attacker pools) <= init_att / 10
   or sum(defender pools) <= init_def / 10
```

`army_eff` is Empire int8 `+0x170`; `cmd_ship` is the signed byte at
`+0x171` (`(x - sign) >> 1`, i.e. division by 2 toward zero).

Note: in the fifth duel the original passes a pointer to the
**defender's** light-cruiser pool in the attacker's loss list
(`3b7a:1289`), so when the attacker has no heavy cruisers left the
defender loses light cruisers instead. `RE-CHECK(bug)`: probably a
typo in the original; keep it for fidelity or fix it, to decide when
testing (`docs/original-bugs.md`).

### Outcome

```
score = 0
for each pool pair (a, d):
    score += (a > 0) + (a > 2*d) - (d > 0) - (d > 2*a)
if score > 0:                                  # attacker wins
    score *= 2
    if attacker.net_worth > defender.net_worth and
       attacker.planets > defender.planets:
        score = score / 3 + 1                  # big empires capture less
    divisor = max(20 / score + 1, 3)
    for each planet type t:
        take = defender.Planets[t].count / divisor
        if take == 0 and count > 0: take = 1
        if take == 1 and count > 1: take = 2
        take = min(take, count)                # "pl/planets incorrect assignment"

    # top up at random to at least defender.planets / divisor in total
    while sum(take) < defender.planets / divisor:
        t = rnd(10)
        if defender.Planets[t].count > take[t]: take[t] += 1
    credits = defender.money / divisor

    attacker.army_eff -= 13;  attacker.cmd_ship -= 7          # clamped 0..100
    defender.army_eff -= 3;   defender.cmd_ship -= rnd(5) + 2
    move take[t] planets of each type and `credits` from defender to attacker
    attacker.score += defender.score * score / 10 + sum(take) * 17
    defender.score = max(defender.score - defender.score * score / 20
                         - sum(take) * 7, 0)
    if defender.planets == 0:                    # wiped out
        attacker.score += defender.score;  defender.score = 0
else:                                            # attacker loses
    attacker.cmd_ship -= rnd(7) + rnd(3) + 3
    attacker.army_eff += score                   # score <= 0
    defender.cmd_ship -= 5;  defender.army_eff -= 4
    attacker.score = max(attacker.score - (rnd(100) + 110), 0)
```

Real losses are a **third** of the battle casualties (`3b7a:1f7a`):

```
for each attacker pool: loss = (sent - remaining) / 3
attacker.generals -= (soldier_loss + 50) / 200
attacker.carriers -= min(attacker.carriers, (fighter_loss + 200) / 1000)
for each defender pool: loss = (initial - remaining) / 3
    # soldiers counted with the drafted and allied ones
```

Reports (`3f61`, also used by the other attack kinds and by the covert
set-up). The defender's report (`3f61:00cb`) depends on the battle score:

| score | "X ..." |
|---|---|
| > 10 | "demolished your empire and spread terror throughout the land!" |
| 5..10 | "invaded your empire and caused devastation!" |
| 3..4 | "caused considerable damage to your land in a fierce attack." |
| 1..2 | "attacked you and defeated your forces." |
| -2..0 | "attacked but was repelled by your forces." |
| -5..-3 | "attempted an invasion but was unable to penetrate your defenses." |
| ≤ -6 | "made a feeble attempt to invade your lands." |

The news line (`3f61:0209`): "X <verb> Y" with verb by score: > 10
"pulverized", 9..10 "devastated", 5..8 "demolished", 3..4 "invaded",
1..2 "defeated", "completely destroyed" when Y has no planets or people
left, and "unsuccessfully attacked" when score ≤ 0. If the resource
`News.AttackVictim` (default 1) is 0, Y is not named: "a smaller empire"
when X has more planets and a higher net worth, "a larger empire" when
fewer of both, otherwise "another empire". Victory report `3b7a:023b` ("You have won the battle!
You capture N planets and N credits"; the WinWar screen 1 time in 5);
defeat: "You have lost the battle. You lost ...", LoseWar screen; a
defender with nothing left "is completely destroyed!!!"; the defender is
told "You defended against ...".

The defender's soldier and heavy-cruiser losses are shared with the
allies in proportion to what each put in (`3b7a:231b`..`27b0`;
`muldiv(a, b, c) = a * b / c`, `3b7a:00a9`, scales the operands down to
avoid overflow):

```
pool0 = defender.soldiers + drafted + sum(ally_soldiers)
lost  = (pool0 - remaining0) / 3
for each ally e: e.soldiers -= muldiv(lost, ally_soldiers[e], pool0)
defender.soldiers -= muldiv(lost, defender.soldiers, pool0)
# same for heavy cruisers with pool2 and ally_cruisers;
# the drafted soldiers are NOT added to defender.soldiers: they fight,
# then vanish, and their share of the losses is charged to nobody
if score < 0: each helping ally's army effectiveness -= 1 (min 0)
```

Verified exactly (issue #8): pool 459 + 55 drafted + 100 allied = 614,
204 lost; ally muldiv(204, 100, 614) = 33 (200 → 167), defender
muldiv(204, 459, 614) = 152 (459 → 307), the other 19 uncharged; heavy
cruisers 114 → 98 with no allied ones; the repelled attack (score < 0)
cost the ally 1 point of effectiveness (100 → 99). Reports seen: "attempted
an invasion but was unable to penetrate your defenses" and "attacked but
was repelled by your forces" (two attacks), news "second unsuccessfully
attacked test."; the ally's treaty with the defender is kept.

## Permission check (`5c5b:0000`)

Before any attack: "You can not attack X because that empire is under
protection!" (target turn < 0); the treaty with the target is shown ("You
have a <treaty> with X"); a Neutrality/Peace Treaty forbids the attack;
allies cannot be attacked "unless you first break the treaty from the
Diplomacy Menu"; "That empire has collapsed!" when it has no planets or
population. Treaty kinds: see `docs/formats/empire.md` (`+0x0EC`).

### Treaty rules for attacks

```
t = target.treaty[attacker]                    # Empire +0x0EC + 4 * attacker
if t.kind == 1:  refuse  "Your Neutrality Treaty prevents you from attacking."
elif t.days > 0: refuse  "You cannot attack your allies unless you first
                          break the treaty from the Diplomacy Menu."
else:            ask     "Do you wish to continue"   # a treaty that ran out
# Observed (issue #6): with No Relations (kind 0) nothing is asked; the
# unit questions follow at once. All units 0 = "ABORTED" (no attack).
# then the attack limit check (508f:0000) and, if the attack goes ahead:
reset(target.treaty[attacker]); reset(attacker.treaty[target])
reset(e) = kind 0 (No Relations), days 0, defense percentages 0
           (the second entry also loses its pending status)
```

The reset is done by the permission check (`5c5b:02d1`) and again by
each attack (`3b7a:0884` invasion, `5c5b:060b` nuclear, `5c5b:0f19`
chemical, `5c5b:1862` psionic, `545d:0000` guerilla). Each copy is
followed by a block that sets the percentages for kinds 3..6, which
never fires because the kind was just set to 0 (dead code, harmless).
Covert operations reset the treaty with the target the same way, right
after paying (`409b:0508`), for insurgent aid, set-up (both empires
involved), dissension, demoralize, bombing and hostages; spying,
infiltration and bribing a spy leave it alone. The daily maintenance
(`5680:0c52`) and empire deletion (`6923:057d`) use the same reset when
a treaty runs out or an empire disappears.

So a treaty never survives an attack, and an ally must first break the
treaty (which takes effect at the partner's next turn, `diplomacy.md`)
and wait for it to be applied before attacking. Verified (issue #6):
refused twice while the break was pending ("You have a Custom Treaty with
X. You cannot attack your allies ..."), allowed right after the partner's
turn, the days left having been cleared with the kind.

## Nuclear offensive (`5c5b:060b`)

Needs a bomb: bit 0 of Empire byte `+0x227` ("You have no nuclear
weapons!"); the Galactic Coordinator's warning is shown first. Using it:

```
attacker.flags_227 &= ~1;  attacker.attacks (+0x229) += 1
if galaxy.nuke_power (+0x3B2) > 50: galaxy.nuke_power -= 30
if galaxy.x3B4 > 3: galaxy.x3B4 -= 1

victim = attacker if rnd(33) == 0 else target     # "Your bomb was booby-trapped"
# destroy about min(planets, nuke_power) planets, spread over all types
k0 = 100 / galaxy.x3B4 + 1          # x3B4 read before its -1; 6 with the default 20
k = smallest k in [k0 .. 100) with victim.planets / k <= nuke_power
for each planet type t: victim.Planets[t].count -= count / k
```

So one bomb destroys at most `1/k0` of each planet type (a sixth with
the defaults), less when `nuke_power` is the limit. Reports
(`5c5b:0a66`..`0ee2`):

- Booby-trapped (the attacker is the victim): "Your bomb was
  booby-trapped, and you completely destroyed N of your own planets with
  the Nuclear Bomb!"; news "X was hit by X's own nuclear bomb!".
- Otherwise the bomb is **always traced**: the attacker's Coordinator
  favor is halved (`+0x1B0 /= 2`), the news says "Y was hit by a nuclear
  bomb traced to X.", the victim's report says "You lost N planets in a
  Nuclear Attack from X", the attacker sees "You completely destroyed N
  planets with the Nuclear Bomb!" and the NukeWar screen 1 time in 3.
## Chemical warfare (`5c5b:0f19`)

Needs bit 1 of `+0x227` ("You have no chemical weapons!"). Accepting the
Coordinator's warning sets the attacker's favor to 0. Then:

```
attacker.flags_227 &= ~2;  attacker.attacks += 1
if rnd(10) == 0 and target.agents > 0:          # sabotage
    attacker.population -= attacker.population / 2
    # "Your opponent sent N agents to sabotage your weapon. You kill N
    #  million of your own civilians!"
else:
    target.population -= target.population / 2   # "ChemWar" screen
```

## Psionic attack (`5c5b:1862`)

Needs bit 2 of `+0x227` ("You have no psionic bomb!"); no randomness:

```
attacker.flags_227 &= ~4;  attacker.attacks += 1
target.violence (+0x190) = 7                     # "UNDER COUP"
target.army_eff = 0
attacker.favor /= 2
```

## Guerilla ambush (`545d:0000`)

Soldiers only. The attacker sends `A` soldiers and sets a withdrawal
threshold ("Withdraw after loss of how many soldiers?"); `F = A - threshold`.
`D` = the defender's soldiers.

```
round = 0
while A > F and D > 0 and round < 78:            # "A battle to the death..."
    if rnd(min(A,30000)) < rnd(min(D,30000)): A -= D / 300 + 1
    if rnd(min(A,30000)) < rnd(min(A,30000)): A -= A / 500 + 1   # attrition
    if rnd(min(D,30000)) < rnd(min(A,30000)): D -= A / 100 + 1
    round += 1
result = (A > F) - (A < F) - (D > 0)             # > 0: attacker wins
# the "Guerilla" screen is shown 1 time in 13
```

The ambush favors the attacker (hits remove `A/100` against `D/300`).
`result` is 1 (win) or -2..0 (failure). Aftermath (`545d:0480`..`0e3b`):

```
attacker.soldiers -= min(A0 - A, attacker.soldiers)    # full losses
attacker.attacks += 1                                  # +0x229
defender.soldiers -= (D0 - D) / 3                      # a third, min 0
if result > 0:                                         # success, anonymous
    attacker.score += 10
    attacker.army_eff -= 10;  defender.army_eff -= 5   # clamped 0..100
    if defender.violence < 7 and rnd(2) == 0:
        violence_up(defender)                          # "Riots break out in
                                                       #  your opponent's empire"
    # attacker: "You have weakened the enemy without revealing your identity."
    # defender: "Someone attempted a secret guerilla invasion of your empire!
    #            You lost N soldiers defending."
else:                                                  # discovered
    attacker.army_eff += 2 * result                    # result <= 0
    attacker.score = max(attacker.score - (rnd(200) + 220 - 40 * result), 0)
    reset both treaty entries (as for every attack)
    # "Your immoral acts have been discovered and reported to Y."
    # news / defender: "X attempted a guerilla invasion of Y."
```

The second treaty reset sits on the failure path only, but the
permission check (`5c5b:02d1`) has already reset the treaty before the
ambush, so relations end either way; a success only keeps the attacker
anonymous in the reports. `RE-CHECK(logic)`: that the guerilla menu goes
through the permission check like the other attacks.

`RE-CHECK(logic)`: `rnd(n)` here is `rand() * n / 32768` with `n` capped
at 30000 (int16).

## Pirate raid (`5fdf:0297`)

No requirement: the menu calls it directly (`508f:0450`). The team is
chosen from a "Pirate Teams" menu (`5fdf:0000`; "No pirate teams have
been created." when there is none). The fleet: credits to spend
(suggested: a tenth of the money, at most all of it), soldiers, fighters,
heavy cruisers (each suggested and limited to all of them; a raid needs
no generals or carriers) ("Specify your attack fleet", `5fdf:0307..0457`).
Sending no unit ends the raid with nothing spent, and the menu goes on.
The credits buy the raid's strength:

```
p = 1000 if credits > 500 * net_worth else max(2 * credits / net_worth, 200)
money -= credits
S = soldiers_sent + pirate.soldiers        # combined pools, fixed for the raid
F = fighters_sent + pirate.fighters
H = cruisers_sent + pirate.heavy_cruisers

round = 0
loop:
    if rnd(1100) < p and pirate.soldiers > 0: pirate.soldiers -= S/80 + 1
    if rnd(1300) < p and pirate.heavy    > 0: pirate.heavy    -= H/80 + 1
    if rnd(1200) < p and pirate.fighters > 0: pirate.fighters -= F/80 + 1
    if rnd(1200) < p and pirate.stations > 0: pirate.stations -= pirate.stations/80 + 1
    if rnd(500) < 80 and soldiers > 0: soldiers -= S/80 + 1   # pirates hit back
    if rnd(500) < 80 and cruisers > 0: cruisers -= H/80 + 1
    if rnd(500) < 80 and fighters > 0: fighters -= F/80 + 1
    round += 1
    stop if round > 25                     # so at most 26 rounds
    stop if each remaining unit type <= half of what was sent    # retreat
    stop if pirate soldiers, heavy cruisers and fighters are all 0  # won
    stop if soldiers + cruisers + fighters < (S + H + F) / 5
```

(pirate values clamped at 0). The attacker loses everything that fell in
the raid (not a third, unlike an invasion).

Outcome (`5fdf:0a49`..`0d78`), from what is left on each side for
fighters, soldiers and heavy cruisers:

```
score = 0
for each type: score -= (pirate's > 0);       score += (ours > 0)
for each type: score -= (pirate's > ours);    score += (pirate's < ours)
for each type: score -= (ours * 2 < pirate's); score += (pirate's * 2 < ours)
score += 5 if pirate(F*2 + S + H*13) <= ours(F*2 + S + H*13) else -5
won = score > 0
```

A win ("RaidWar" screen 1 time in 13). Plunder (`5fdf:0d81`):

```
d = 3
if attacker.turn < 0:          d += 3
if attacker.score > 100000:    d += 2
if attacker.planets > 500:     d += 2
if attacker.net_worth > 100000: d += 4
d -= (score > 3) + (score > 6) + (score > 9)
d = max(d, 2)
for each planet type t:
    take = clamp(pirate.planets[t] / d, 0, 100)
    attacker.Planets[t].count += take;  pirate.planets[t] -= take
for soldiers, fighters, defense stations, heavy cruisers, carriers,
    generals, covert agents: attacker gets pirate.stock / d,
                             pirate.stock -= pirate.stock / d
attacker.food += pirate.food;   attacker.money += pirate.credits   # whole
pirate.food = 0;  pirate.credits = 0
pirate.grudge[attacker] += 1                                      # 5fdf:131f
```

The raider reads "You lost <units>, and you slaughtered (score > 10) /
crushed (> 8) / humiliated (> 5) / defeated the <team>." and "You
captured <plunder>."; a lost raid, "You lost <units>; you were unable to
defeat the <team>." The news gets " raided " / " attempted to raid ...,
but failed." A raid, done or lost, and a spy report end the attack menu
(`508f:0458..04b5`); a raid is not counted in `+0x229`.
"Spy on Pirates" (`5fdf:19d9`, attack menu choice 4) is free and only
shows a table, "Spy Report on Pirate Teams" (PirateSpy screen): one row
per existing team (pirate # `+0x20 > 0` and a non-empty name, at most 9,
counted by `4b5f:0bdf`) with its number, name (resource
`Pirate<n>.Name`, else the record's name; `4b5f:0c38`) in its color
(`Pirate<n>.Color`, else `+0x8F`; `4b5f:0ced`), its planets (sum of the
planet counts, `4b5f:01ed`) and its net worth (`4b5f:022f`, formula in
`events.md`). It does not show the units, and nothing is changed.

## Covert operations (step 14, `409b:0a6d`)

Menu: Send spy, Insurgent aid, Set up, Support dissension, Demoralize
troops, Bombing operations, Infiltration, Take hostages, Bribe spy.
Common preparation (`409b:084d`): check that the empire can pay the
operation's cost, choose the target (`409b:033d`), confirm, pay
(`money -= cost`) and log the operation in a history object at Empire
`+0x22F`. A caught agent is reported to the target ("A covert agent from
... was caught spying on your empire and was terminated!"). The operation
costs are not read yet.

### Success test (`409b:0197`)

Used by the operations that can fail (agents caught: "... was caught
spying on your empire and was terminated!"):

```
if me == target: success
a = my.agents     * (target.planets + 300)
d = target.agents * (my.planets + 300)
a, d = a + d / 5, d + a / 5          # both computed from the original values
while a > 32000 or d > 32000: a /= 2; d /= 2      # unsigned 16-bit after this
if a == 0: fail
if d == 0: success
success = a + rnd(d) > d + rnd(a)    # rnd(d) is drawn first
```

### Operations (code `409b:0e40`..`2849`)

What each one does, from its messages; the exact effects are not
transcribed yet (`RE-CHECK(logic)`):

| Operation | Cost | Effect |
|---|---|---|
| Send spy | 3,100 (880 while protected) | shows the target's status ("Your spy was successful. Spy results are...") |
| Insurgent aid | 10,000 | on success the target's violence level rises (`1c59:0009`; "Your spy was successful in raising X's insurgency to <state>"; refused when it is already at the top) |
| Set up | 20,000 | delayed (below): makes one empire believe another attacked it |
| Support dissension | 25,000 | delayed (below) |
| Demoralize troops | 30,000 | delayed (below) |
| Bombing operations | 30,000 | on success: 2 in 3 the target loses **all** its food, otherwise half (`409b:1ceb`; "CovBomb" screen 1 in 8); on failure the agent may also blow himself up or be electrocuted |
| Infiltration | 30,000 | "Intercept Messages" (plants a spy that reports the target's messages) or "Diplomatic Status" (shows its treaties) |
| Take hostages | 50,000 | delayed (below) |
| Bribe spy | 50,000 | turns one of the target's agents ("You have successfully bribed an agent from ..."); needs the target to have agents not bribed yet and no spy of yours already there (both refunded); two success tests; see below |

Costs are set at `409b:0a87`. Every operation runs the success test;
a failed operation costs the attacker one covert agent (`+0x22B` − 1) and
the target is told ("A covert agent from X was caught ... and was
terminated/executed!").

### Delayed effects (`4c47`, `CovertOp.II`)

Several operations do not act at once: they create a record (stream
format, `II.md`) in `CovertOp.II`, resolved later for the target. The
record classes found so far share `+0x02` target empire #, `+0x10` sender
empire #, `+0x12` success flag:

| Class | Resolved by | Effect |
|---|---|---|
| Dissension | `4c47:052e` | success: target soldiers -= soldiers / (`rnd(7)` + 9) ("N soldiers dissented from your army due to propaganda"), the sender's agent comes back (+1); failure: the agent "was caught trying to support dissension and was executed!" |
| Demoralize | `4c47:0bf3` | success: target army effectiveness -= effectiveness / (`rnd(7)` + 7), clamped 0..100 ("Mysterious shipments of alcohol demoralized your troops."); the sender's agent comes back (+1) |
| Hostages | `4c47:1292` | success: ransom = money / (`rnd(3)` + 5) + bank / (`rnd(5)` + 7), taken from the target and paid to the sender ("Terrorists took hostages and you had to pay N credits as ransom."), money capped at 2,000,000,000 |
| Setup | `4c47:1bc9` | record: `+0x10` sender, `+0x14` framed "attacker", target = "defender". Success: the treaty between attacker and defender is cleared on both sides exactly as after a real attack (same bit-field updates as `3b7a:0884`), the attack is reported as if it happened (`3f61`), the sender's agent comes back. Failure: "Your covert agent was caught setting up ..." / the target learns "X was caught trying to make you think Y attacked you" |

Investments are in the same segment: a listing with Credits / Turn /
Hours (`4c47:29cb`) and a payout (`4c47:2c42`, "Your ... have returned
your investment" / "have crashed, giving you only N credits in the
bank") that credits the bank in chunks of 10,000,000 and 10,000 so it
never passes 2,000,000,000. They are bonds, fully described in
`bank.md` ("Investments (bonds)").

## In the remake

`crates/sre-core/src/attack.rs`; the menu in `crates/sre/src/attacks.rs`,
opened with [A]ttack (or a key 1..7) in the end-of-turn menu (`turn.md`
steps 18..20); after an attack, Attack is no longer offered that turn.
Choices made where
the code is unclear (each tagged `RE-CHECK` in the source):

- **Forces:** at most 50 soldiers per general and 100 fighters per carrier
  (100,000 more with a mothership), every cruiser; the original's fighter
  limit has a C precedence bug (`docs/original-bugs.md`).
- **Giving up protection** (`508f:0000`): a protected attacker needs 200
  defense stations, 200 soldiers and 200 planets, and confirms; its turn
  counter becomes 0. The original then subtracts the new turn (0) from
  the score, a no-op kept as it is.
- **The fifth duel** takes the attacker's own light cruisers (the
  original's defender pool is taken as a typo).
- **Reports:** the attacker sees the battle at once; the defender, and
  each ally that sent troops ("You defended X against Y and lost ..."),
  read theirs at the start of their next turn (notices). The defender's
  report adds what was taken and its own losses (new lines). The news
  reports the attacks (`news.md`).
- **Pirates** (`crates/sre-core/src/pirate.rs`, `crates/sre/src/pirates.rs`):
  the nine teams are created when a galaxy has none (also for galaxies
  saved before the pirates were in the remake) and grow at the hourly
  maintenance. The raid and the spy report follow the original; the
  "RaidWar" screen is left out (its draw is kept). An erased empire's
  slot loses the teams' grudges (`RE-CHECK`: not traced in the original).
- **Not yet:** the attack limit (`Attacks.Maximum`) has its default,
  none; the attacks are counted and reset each day. The news of raids
  follows `News.PirateRaids`, off by default.
- **Open question** (`RE-CHECK(flow)` in `crates/sre/src/attacks.rs`):
  after an invasion, ambush or weapon attack the remake goes back to the
  menu. The original leaves the menu when a local (`[bp-0x14]`) is
  non-zero (`508f:08b4..08dd`); what sets it is not traced. If it means
  "an attack took place", the original allows one attack per turn.

### Covert operations in the remake

`crates/sre-core/src/covert.rs`; the menu in `crates/sre/src/covert.rs`
(turn step 14, every turn). Read from the code (`409b:0a6d..2849`
disassembled with `tools/disasm.py`; Ghidra did not follow the menu's
jump table) or chosen where it is unclear (`RE-CHECK` in the source):

- **"Chance of success"** (`409b:0000`): the success test's two strengths
  halved together until one is below 2; equal = FAIR; otherwise the
  other's size picks UNFAVORABLE / SLIM / VERY SLIM / NONEXISTENT (below
  4, 8, 16, above) or FAVORABLE / GOOD / FAIRLY GOOD / ALMOST CERTAIN.
  An empire without agents still has a fifth of the other's strength.
- **Limits, by operation** (`409b:033d`, `14f6:05dc`): each limited
  operation keeps its own set of the empires it was done to (Empire
  `+0x22F..`). Set-up, bombing and hostages: once per target per turn
  (their sets are cleared every turn and day). Insurgent aid, dissension
  and demoralize: once per target, ever (their sets are never cleared,
  but for a new or erased empire). Spying, infiltration and bribing: not
  limited. The original's refusal says "per day" for the first group and
  "per turn" for the second, against its own clearing: the remake says
  "Limit one empire per turn." and "Only once per empire." (marked
  adapted in the catalog).
- **Treaty partners** (a treaty still running, or a Neutrality/Peace
  Treaty) are left out of the list for every operation but spying and
  infiltration (`409b:03f7`). Every operation needs a covert agent and its
  cost.
- **Insurgent aid** repeats the success test once per level the target's
  insurgency already has (the loop at `409b:1061`), then raises it.
- **Bombing:** 2 times in 3 all the target's food, otherwise half; the
  target learns only "A bomb blew up food supplies!".
- **Set-up** names an "attacker" and a "defender" (the target): it ends
  their treaty and makes the defender believe it was attacked.
- **Delayed operations** (set-up, dissension, demoralize, hostages): the
  agent leaves at once and the success test is drawn then; the mission
  acts at the start of the target's next turn (step 5), the agent comes
  back on success (hostages included, assumed), and the sender is told on
  its own next turn.
- **Intercept Messages** (`409b:1ed6..208d`): the agent is spent before
  the success test, success or not (it stays planted); success adds one
  to the target's count for the attacker (Empire `+0x2D3`, `messages.md`)
  and prints "Your spy was has been planted." (sic); failure is reported to
  the target ("... was caught trying to intercept your messages and was
  killed!"). At 255 waiting, the original fails the operation.
- **Bribe spy** (`409b:23f8..27a7`): the target must have more agents
  than are bribed already (by anyone), and the briber none there yet
  (both refused with a refund); two success tests, then the target joins
  the briber's Bribe set (Empire `+0x243`); a failure costs the agent and
  is reported ("... was caught trying to bribe your covert agent and was
  shot!"). Not limited per turn. Empires with a running treaty, or a
  Neutrality/Peace Treaty, are left out of the list (`409b:033d`). A
  bribed agent makes Send spy succeed when its test fails (`409b:0e6f`).
- **Double agents** (turn step 17, `432e:006f`): an empire's agents
  bribed by others. When there are more of them than agents, random
  bribers lose theirs until they fit. With double agents, 1 time in 3:
  "ALERT!  Double Agents" with Find a double-spy (agents × 430 credits:
  each found 2 times in 3, and its briber loses it), Eliminate all spies
  (agents + 100, "Are you sure": every double agent goes, and all the
  empire's agents too), Bribe a double spy (agents × 1037: those found 2
  times in 3, one of them at random now works for this empire in its
  briber's), Ignore this threat. A price above the money: "You can not
  afford to do that!" and the menu again. The briber is not told.
  The original also offers the Solar Bank there in registered games
  (an unlabeled entry); the remake does not.

