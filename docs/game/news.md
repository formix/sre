# News

The galaxy's news: ten files, `News/NEWS0.MSG` (today) to `NEWS9.MSG`,
written through one text stream (`DS:d138`, segment `5b69`: each item
stamped `#date <time>`, set off by a bullet and a colored rule,
`5b69:0929`). Read from the disassembly; texts are in the original
catalog.

## Reading (Galaxy Menu)

- **[2] New News** (`62b0:0964`): "New news since <date>:", then every
  item newer than Empire `+0x2EC` (the last reading), from `NEWS9` to
  `NEWS0`; `+0x2EC` becomes now.
- **[3] Daily News** (`62b0:0a82`): "See news from how many days ago?
  [0=Today, or 1-9]"; a digit shows "N day(s)" and that day's file, or
  "The news file from N days ago is missing."; Enter, Escape or Q leaves.

## The day (daily maintenance, `5680:0c52`)

"Updating news files...": `NEWS9` is deleted, `NEWS0..8` move up one day.
Then ("Searching for illegal nuclear bomb traders...", `5b69:0228`, which
also writes the files of the resources `News<n>.File.ANSI/Text` for BBS
bulletins) the day's newspaper (`5680:0160`). Its state is Galaxy `+0x3C0`
(`DS:d12a`): 0 after a reset or 1 = The Galactic Star, 2 = Farmer Bob's
Guide to the Galaxy, 3 = Centurion Rahad's Galactic Times.

```
Star (0, 1):  masthead "The Galactic Star  <date>", rule of _
    if rnd(10)==0: rnd(3)==0 Reko's car | rnd(3)==0 Reko's daughter
                   | rnd(3)==0 Reko's heir | rnd(10)==0 Ross Perot
    if rnd(10)==0: rnd(3)==0 pirates | rnd(3)==0 bank loans
                   | rnd(3)==0 lottery fixing | rnd(10)==0 investments
    if rnd(10)==0: state = 2, "The Galactic Star is on the verge of bankrupcy..."
Farmer Bob (2): masthead "Printed Annually", rule of ─
    if rnd(3)==0: one of rnd(3): crops, space storm, broccoli
    if rnd(7)==0: rnd(4): sheep, "Galactic tollway rnd(999)...", redfoxes, gnus
    if rnd(10)==0: state = 3, "Centurion Rahad has come out of retirement..."
Rahad (3):    masthead with the date, rule of ═
    if rnd(5)==0: rnd(3): the Yip, "Science Station <rnd(9999)+1><A+rnd(26)>
                  is being converted into a military outpost." (letter drawn
                  first), military hardware prices
    if rnd(5)==0: rnd(4): the Planet Master "appears to be a good military
                  target", the Weapons Master "would be a strong opponent",
                  the Solar Master "can be defeated by a united offense"
                  (nothing without one), "All is quiet, unfortunately."
    if rnd(10)==0: state = 1, "Centurion Rahad is considering retiring!"
```

Then the day's maintenance news: erased empires ("Player X has
collapsed!", "Empire X erased - inactive for N days.", `5680:1f8f`), the
Masters (`5680:1666..1921`) and the interest rate (`5680:1da8..1f48`).

## Writers

| Writer | News | Gate |
|---|---|---|
| Invasion `3f61:0209` | "X pulverized / devastated / demolished / invaded / defeated / completely destroyed / unsuccessfully attacked Y." (`attacks.md`) | Y unnamed without `News.AttackVictim` |
| Ambush `545d:0bda` | "X attempted a guerilla invasion of Y." when discovered | |
| Nuclear `5c5b:0a8e`, `0d5c` | "X was hit by X's own nuclear bomb!", "Y was hit by a nuclear bomb traced to X." | |
| Chemicals `5c5b:1410`, `16a5` | "The ruler of X killed N million of X's own civilians with a chemical weapon!", "X used chemical weapons to kill innocent civilians in Y." | |
| Psionic `5c5b:1cef` | "Y was hit by a psionic bomb from X." | |
| Raid `5fdf:1631`, `1892` | "X raided T.", "X attempted to raid T, but failed." | `News.PirateRaids` |
| Insurgent aid `409b:115a` | "X attempted to aid insurgents in Y!" | `News.FailedCovertOps` |
| Missions `4c47:0995..2587` | "X was caught trying to support dissension in / demoralize troops of / take hostages from Y.", "X attempted to set up Y and Z." | `News.FailedCovertOps` |
| Civil war `44e1:0f7c` | "X has suffered a major civil war!" (more than 30 % of the planets) | `News.CivilWar` |
| Reset `6923:03ee` | "The game was reset." | |
| Sysop `4739` | "Empire X changed name to Y.", "X was deleted by the sysop." | |

Resources (`RESOURCE.DOC`): `News.FailedCovertOps` true, `News.AttackVictim`
true, `News.PirateRaids` false, `News.CivilWar` false.

## In the remake

`crates/sre-core/src/news.rs`; on screen in `crates/sre/src/news.rs`;
saved in the galaxy database (schema version 10). Choices:

- **Items, not files:** the news is kept as data, worded when read (in the
  reader's language), with the names of the day; the galaxy counts its
  days (one per daily maintenance) instead of renaming files. Ten days are
  kept.
- **Resources:** the original's defaults, fixed (no sysop configuration
  yet): no raid or civil-war news, victims named.
- **Not in the remake:** the BBS bulletin files (`News<n>.File.*`), the
  sysop's news (no sysop editor), the tampering warnings.
- **Display** (`RE-CHECK`): items get the bullet; the original's colored
  rule between items is left out. The day's maintenance news goes only to
  the news, as in the original (the remake printed it before).
