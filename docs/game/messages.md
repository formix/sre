# Messages

Segment `58b5`, stored in `Message.II` (stream format, `II.md`). Read from
the code and the player documentation (`sre-doc.html`, "Messages"); the
screens are UI-heavy and the remake redraws them, keeping these
features. Resources: `Messages` (default yes) enables them,
`Messages.Anonymous` (default yes) lets players write anonymously.

## Where

- **Reading** (`58b5:1eb3`): at the start of a session, before the turns
  (`1e7b:0731`), and from the Galaxy Menu, "[6] Read Messages"
  (`62b0:1afb`; a visitor reads the public posts, `58b5:2901`).
- **Sending** (`58b5:1ce9`): from the Galaxy Menu, "[7] Send Messages"
  (`62b0:1b59`; a visitor writes as "Visitor: <name>", flag
  `(non-player)`), and from the end-of-turn menu ("send a [M]essage",
  `turn.md` steps 18..20).

## Writing

- **Addressing** (`58b5:181e`): "Choose Empires [* for a public message]
  > ": empire letters toggle, `?` lists, `Z` toggles all, `*` makes a
  public post ("(Public Message)"), Enter starts writing ("This is the
  same interface as the one for treaties, except here you can also press
  *"). Players can write to themselves (0.986).
- **Editor** (`58b5:195c`, `58b5:0b54`): "You have 99 lines for the
  message.  /S to save!", a 70-column ruler, the line number at each line;
  `/` at the start of a line asks a command: `S` save, `A` abort ("Are
  you sure?", "Aborting..."), `L` list ("List:"), `C` clear ("Cleared
  message; start over.").
- **Then** "Anonymous" (yes/no, when `Messages.Anonymous`): the author
  shows as "<Anonymous>". A public post asks "How many days would you like
  to leave this public message up? [1-30]".
- **Interception** (`58b5:1ce9`): after a message is written, every empire
  `x` with `sender.intercepts[x] > 0` (Empire `+0x2D3 + x`) that is not a
  reader gets a copy, and the count drops by one. The count is raised by
  the covert operation Infiltration, "Intercept Messages" (`attacks.md`).

## Reading

Each message: a box with "From:", "To:" and "Flags:" ((anonymous),
(public), (non-player), (sysop); the sysop also sees the real sender and
the date, `58b5:0868`), "    (reported by a spy)" for an intercepted copy,
then the text. Then "Reply, Quoted reply, or Delete?" (keys `KRDQ`, Keep
first): anything but Keep deletes it from the reader's mail; a public
post asks "Delete or Keep?" (`58b5:26ba`). A reply (`58b5:15db`) asks
"Publicly post your reply", "Send a copy to all original recipients",
"Include the original (anonymous) author", shows "Destinations:", then
the editor; a quoted reply starts with the original's text.

## In the remake

`crates/sre-core/src/message.rs`; on screen in `crates/sre/src/messages.rs`;
saved in the galaxy database (schema version 8). Choices
(`RE-CHECK` in the source where the code is unclear):

- **Line input:** the remake reads whole lines, so the editor's commands
  are typed as `/S`, `/A`, `/L`, `/C`; a line is at most 70 characters.
- **Keeping:** a kept message is shown again at the next reading; a
  private message goes once every reader deleted it. A public post is
  shown to each empire until it deletes it or the post expires. Private
  messages do not expire (the original's packing, `SRE MSGPACK`, is not
  traced).
- **No visitors and no sysop:** only empires read and write; the remake
  has no visitor login and no sysop reading of anonymous authors.
- **Defaults:** "Anonymous" and the reply questions default to No; a
  public post to 7 days.
- **An erased empire** loses its mail, and the spies planted on it or by
  it are gone.
