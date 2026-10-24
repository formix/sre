# Diplomacy (treaties)

Segment `70d1`. Menu "Diplomacy" (`70d1:0000`): View Relations, Propose
Other Treaty, Break Treaty. Treaty kinds and the 4-byte treaty entry are
in `docs/formats/empire.md` (`+0x0EC`). Partly transcribed:
`RE-CHECK(logic)` in the port.

## Proposing (`70d1:03bd`, `70d1:0a10`)

- Pick an empire and a treaty kind (names from the resources
  `Treaty.Neutrality`, `Treaty.FreeTrade`, `Treaty.MinorAlliance`,
  `Treaty.ArmedDefense`, `Treaty.CruiserDefense`, `Treaty.TotalDefense`,
  `Treaty.Custom`, `Treaty.Break`; `70d1:2932`).
- Duration: "How many days?", 1..14. It becomes the treaty's byte 0,
  which the daily maintenance counts down (`maintenance.md`).
- Defense percentages ("This treaty will provide N% soldier defense and
  N% cruiser defense"): Minor Alliance 20/20, Armed Defense 60/0, Cruiser
  Protection 0/60, Total Defense 40/40. A Custom Treaty asks for both
  ("The total percentage of cruisers and soldiers can be up to 60%").
- Defense treaties are refused with the current Weapons Master, on
  either side ("You cannot get a defense treaty while you are the Weapons
  Master!", "X is the Weapons Master; you cannot get a defense treaty with
  today's Weapons Master").
- Only one pending action per pair of empires (below).

## Answering (`70d1:1ddf`, at the start of the partner's turn)

"X proposes a <treaty> for N days. It involves N% soldier defense and N%
cruiser defense. Do you accept" → "Treaty Accepted" / "Treaty Rejected";
the proposer is told "X accepts / rejects the <treaty> proposal". If the
receiver is the Weapons Master, an accepted defense treaty becomes a
Neutrality treaty ("Because you are the Weapons Master, the treaty has
been changed to Neutrality.").

## Breaking (`70d1:1139`)

"You send word that you wish to break the treaty." The break is applied
when the partner next plays: "X has dishonorably broken a treaty with
you!" (`70d1:1e6e`). Breaking is needed before attacking an ally
(`attacks.md`). "View Relations" (`70d1:17b1`) lists every treaty.

## Where proposals and breaks are stored

Verified for a proposal and its acceptance (issue #5, `verification.md`).

Nowhere else than the treaty entries themselves: there is no file for
them. Each pair of empires has two entries, `A.treaty[B]` and
`B.treaty[A]` (Empire `+0xEC + 4 × other`, `empire.md`), and bits 13..17
hold the pending action:

| Status | Label | Set by | Handled |
|---|---|---|---|
| 0 | — | | |
| 1 | Proposed | A proposes to B (`70d1:0a10`): written into **B's** entry for A, with the proposed kind, days and percentages | B's next turn (`70d1:1ddf`): "A proposes a ..." |
| 2 | Rejected | B rejects (`70d1:25b5`) | A's next turn: "B rejects the ... proposal", then cleared |
| 3 | Accepted | B accepts (`70d1:2463`); both entries get the new treaty, status 3 in **A's** entry for B, 0 in B's | A's next turn: "B accepts the <treaty> (S%/C%).", then cleared |
| 4 | Treaty Broken | A breaks (`70d1:1139`, "You send word ...") | B's next turn (`70d1:1e65`): "A has (dishonorably) broken a treaty with you!"; **both** entries are reset: kind 0, days 0, percentages 0, status 0 (verified, issue #6). Until then the treaty still blocks attacks |

Consequences:

- One pending action per pair: proposing again over a status 1 asks
  "You have already proposed a <kind> for N turns to X ... Replace
  previous actions"; a break already sent says "You have already sent
  word that you wish to break the treaty!", and proposing over it
  cancels it.
- After rejecting A's proposal, proposing to A first asks "You just
  rejected A's treaty. Do you wish to send a new treaty instead".
- Proposing the treaty already in force says "You already have a ...".
- Breaking has **no penalty** besides the message: no score, Coordinator
  favor or trade effect is applied (`70d1:1e40..2009`).

`RE-CHECK(logic)`: which side keeps the old treaty while a proposal is
pending (the proposal overwrites B's entry; A's entry still has the
treaty in force) and how a rejection restores B's entry (`70d1:26dd`
copies it back from A's side) are read, not tested.

# Trading (segment `6e3e`)

Player-to-player trade deals, enabled by the resource `Trading`
(default 1; turn step 18). Deals travel as stream records in `Trading.II`
and expire after the resource `Trade.Expire` (default 4).

## The deal record (`6e3e:04b0`, `0x52` bytes in a `0x56` wrapper)

| Offset | Content |
|---|---|
| `+0x08` / `+0x0A` | empire the record is addressed to / the other side (swapped each time the record travels back) |
| `+0x0C` | status: 1 pending at the receiver, 2 accepted, 4 rejected or refused, 0 void (an empire is gone, `6e3e:0088`) |
| `+0x0E` | **offer**: goods block (below) |
| `+0x2E` | **demand**: goods block |
| `+0x3C` | expiry, from `Trade.Expire` |
| `+0x44`, `+0x46` | -1 at creation |

Goods block (`0x20` bytes, `6e3e:0152`; item tables `DS:aa36` = Empire
field, `DS:aa4a` = block offset, both stored + 1):

| Block | Item | Empire field |
|---|---|---|
| `+0x00` | soldiers | `+0x154` |
| `+0x04` | fighters | `+0x158` |
| `+0x08` | heavy cruisers | `+0x160` |
| `+0x0C` | generals | `+0x168` |
| `+0x10` | carriers | `+0x164` |
| `+0x14` | credits | money `+0x17C` |
| `+0x18` | food | `+0x18C` |
| `+0x1C` | covert agents | `+0x22B` |

## Formulas

```
# carriers needed for one block (6e3e:03da); heavy cruisers and credits
# need none, carriers in the block carry themselves
carriers(g) = max(0, ceil((g.fighters + g.generals + 3 * g.agents) / 150)
                   + ceil(g.soldiers / 500) + ceil(g.food / 10000)
                   - g.carriers)
fleet = max(carriers(offer), carriers(demand))        # 6e3e:05fe
# "Current fleet requires N carriers." / "This is N more carriers than
#  you have." / "You don't have enough carriers to send the fleet."

# value of a block (6e3e:01c5): goods in transit, Empire +0x16C
value(g) = g.credits / 100000 + 7 * g.agents + g.soldiers + g.fighters
         + 3 * g.heavy_cruisers + 3 * g.carriers + 2 * g.generals
```

`+0x16C` counts in the net worth at half value, so goods in transit
still count for their owner.

## Life of a deal

1. **Send** (`6e3e:108f`, "Send this trade deal", optional message,
   "Trading fleet sent."): the offered goods and credits leave the
   sender at once; `sender[+0x16C] += value(offer)`.
2. **Receive** (turn step 4, `6e3e:1f14` → accept code `6e3e:13c4`):
   "X has sent a trading deal: ... In return for ..., you must send back
   ...". Automatic refusals (status 4): the receiver is in protection
   ("since you are in protection, you cannot trade with other empires"),
   or the two empires have no treaty at all (kind 0: "you no longer have
   any relations with that empire"). If the receiver cannot pay
   (`6e3e:1290`: for every item `demand - offer <= owned`, credits
   included), it may only keep the deal for later or reject it.
   - **Accept**: for every item `owned += offer - demand`; credits
     `money += offer - demand`, the part above 2,000,000,000 into the
     bank; `receiver[+0x16C] += value(demand) - value(offer)` while the
     demanded goods travel; status 2, record sent back.
     **Observed instead** (issue #7, value(demand) = 0): the receiver's
     `+0x16C` stayed 0 and the **sender's** fell from 400 to 0 at the
     acceptance, not on the sender's next turn. `RE-CHECK(logic)`: the port
     moves the sender's value at acceptance; which formula applies when
     both sides have a value is not tested.
   - **Reject**: status 4, record sent back.
   - **Ignore for now / Keep for later**: stays pending (status 1).
3. **Back at the sender** (`6e3e:1b9a`): the goods in the record are
   added (accepted: the demanded goods; rejected or expired: the offer
   comes back), credits to money then bank, and `+0x16C -= value`.

Verified for an accepted deal (issue #7, `verification.md`): the carrier
count, the offer leaving at once, the receiver's stocks and the credits
reaching the sender on its next turn. `RE-CHECK(logic)`: rejected and
expired deals are read from the code, not tested.

# In the remake

`crates/sre-core/src/diplomacy.rs` and `trade.rs`; screens in
`crates/sre/src/diplomacy.rs` and `trading.rs`. Choices made where the
code is unclear (each tagged `RE-CHECK` in the source):

- **Where:** Diplomacy is key 9 of the Galaxy Menu, as in the original
  (`62b0:0000`; also under protection). The treaty news (answers, breaks,
  proposals to answer) comes there and at turn step 4; the trade deals at
  turn step 4; sending a deal with [T]rade in the end-of-turn menu
  (`turn.md` steps 18..20), out of protection. Nothing of step 4 is saved
  before production: a turn broken off there asks the same questions
  again.
- **Treaty names** carry their percentages when they have some ("Custom
  Treaty (10%/10%)"); a Custom Treaty counts as a defense treaty for the
  Weapons Master rule whatever its percentages.
- **A rejection** is told as "X rejects the treaty proposal": the
  proposal's kind is gone from both entries once the receiver's is
  restored.
- **The deal screens** (choosing the empire, the offer and demand tables
  edited item by item, Enter when done) are the remake's; the texts are
  the original's. "Attach a message" waits for the messages.
- **Goods in transit:** at the acceptance the sender's value moves by
  `value(demand) - value(offer)` (observed with a demand of credits only,
  issue #7); the demanded goods count for the sender until they arrive.
- **Expiry:** a deal unanswered for 4 days (resource `Trade.Expire`)
  comes back with the offer ("A trading fleet was not able to continue").
  An erased empire's deals are lost; deals sent to it come back.

