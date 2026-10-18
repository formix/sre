# Messages (turn step 19)

Segment `58b5`, stored in `Message.II` (stream format, `II.md`). UI-heavy;
the port can reimplement it freely while keeping these features:

- **Writing** (`58b5:0b54`, `58b5:195c`): a line editor with a ruler;
  commands `/S` (save), `=abort`, `=list`, `=clear`; a limited number of
  lines ("You have N lines for the message").
- **Addressing** (`58b5:181e`): "Choose Empires [* for a public message]",
  or All. A public message stays up 1..30 days ("How many days would you
  like to leave this public message up?").
- **Flags** (`58b5:054b`): anonymous, public, non-player, sysop; the
  header shows From / To / Flags, and for the sysop the real sender and
  the date (`58b5:0868`).
- **Reading** (`58b5:1eb3`): Reply, Quoted Reply, Delete or Keep (keys
  `KRDQ`); replies can be posted publicly, copied to all original
  recipients, and can include the original anonymous author. Messages can
  also be "reported by a spy" (intercepted through covert Infiltration,
  `attacks.md`).
- Turn step 19 also decrements Empire byte `+0x2D3` when it is above 0
  (`58b5:1ce9`); `RE-CHECK(field)`: probably the messages left to send
  this turn or the days of a public post.
