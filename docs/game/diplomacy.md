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
- Only one pending action per empire ("You have already proposed a ...",
  "Replace previous actions").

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

`RE-CHECK(logic)`: where pending proposals and breaks are stored (likely
a stream file such as `Trading.II` or `Message.II`) and any penalty for
breaking a treaty are not transcribed.
