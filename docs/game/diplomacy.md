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

Nowhere else than the treaty entries themselves: there is no file for
them. Each pair of empires has two entries, `A.treaty[B]` and
`B.treaty[A]` (Empire `+0xEC + 4 × other`, `empire.md`), and bits 13..17
hold the pending action:

| Status | Label | Set by | Handled |
|---|---|---|---|
| 0 | — | | |
| 1 | Proposed | A proposes to B (`70d1:0a10`): written into **B's** entry for A, with the proposed kind, days and percentages | B's next turn (`70d1:1ddf`): "A proposes a ..." |
| 2 | Rejected | B rejects (`70d1:25b5`) | A's next turn: "B rejects the ... proposal", then cleared |
| 3 | Accepted | B accepts (`70d1:2463`); both entries get the new treaty | A's next turn: "B accepts the ...", then cleared |
| 4 | Treaty Broken | A breaks (`70d1:1139`, "You send word ...") | B's next turn (`70d1:1e65`): "A has (dishonorably) broken a treaty with you!"; the kind is reset to 0 and the defense percentages to that kind's values |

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

Player-to-player trade deals. "Your Offer" (resource `Trading.Offer`)
and "Your Demands" (`Trading.Demand`) list megatons of food, soldiers,
fighters, heavy cruisers, generals, carriers, covert agents and credits
("New amount of <item> to send? / to demand?"). "Send this trade deal",
optionally "Attach a message", then "Trading fleet sent." Deals expire
after the resource `Trade.Expire`; pending deals and their messages are
read from the trading file (`Trading.II`, stream format) at the start of
the partner's turn (turn step 4, `6e3e:1f14`).

The goods travel by carrier fleet ("Current fleet requires N carriers.",
"You don't have enough carriers to send the fleet."):

```
carriers(side) = ceil((soldiers + fighters + 3 * heavy_cruisers) / 150)
               + ceil(food / 500) + ceil(credits / 10000) + ...   # 6e3e:03da
fleet = max(carriers(offer), carriers(demand))                    # 6e3e:05fe
```

`RE-CHECK(formula)`: the exact field-to-item mapping of the deal record
and the remaining terms; how an accepted deal moves the goods.
