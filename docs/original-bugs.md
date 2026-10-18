# Bugs in the original SRE 0.994b

Behaviour of the original that the port must **not** reproduce (or must
reproduce only where file compatibility needs it). Each entry says how it was
found and what is still unknown.

## Y2K: game "not reset" with a current date (cause found)

- **Seen:** in DOSBox with the host date (2026), `SRE RESET` completes,
  but `SRE` then says the game has not been reset. With the date faked to
  1999 (`faketime`), reset and play work.
- **Cause:** the System record check `6c37:02c9`, called by `main`
  (`1848:04d3`), accepts `SYSTEM.II` only when both of its time stamps
  (`+0x120`, `+0x124`, written at reset by `6c37:011d`) lie strictly
  between `0x12C684C0` (315,000,000 s = 1979-12-25) and `0x38538E40`
  (945,000,000 s = **1999-12-12**), and the registered flag `+0x128` is
  0..5. A reset made after 12 December 1999 stores a time stamp above the
  window, so the check fails and `main` prints "Sorry, this game has not
  been reset." Any date before 12 Dec 1999 works (the samples are stamped
  13 Jan 1999).
- **Port:** no such window; use 64-bit `time_t`. `RE-CHECK(bug)` if the
  check is kept for imported original files: widen or drop the upper
  bound.

## `checksum16` loses its high word

`(r << 16) | s` is evaluated in 16 bits, so the checksum is only the
Fletcher-style sum `s` (see `formats/II.md`). Harmless; needed only to read
or write original `.II` files.

## Military shortfall sticks for the whole session (suspected)

- **Code:** the bill payment (`5e47:03f6`) sets `+0x1C5`/`+0x1C6` and flag
  bit 3 only when the military is underpaid; they are cleared by
  `1e7b:0f61`, which runs once per play session before the turn loop.
- **Effect (from reading, not tested):** after one underpaid turn, later
  turns of the same session still see `+0x1C6 < 0`, so army effectiveness
  stays 0 and units keep deserting even when paid in full.
- **Port:** decide when testing against the original; if confirmed, clear
  the shortfall at the start of each turn and tag it `RE-CHECK(bug)`.

## Conventional attack: wrong pool in one loss list (suspected)

- **Code:** in the battle loop of `3b7a:0325`, the fifth duel (defender's
  command ship hits) passes the defender's light-cruiser pool (`bp-0x38`)
  in the attacker's loss list (`3b7a:1289`).
- **Effect (from reading):** once the attacker has no heavy cruisers,
  those hits destroy the defender's own light cruisers.
- **Port:** decide when testing; see `docs/game/attacks.md`.
