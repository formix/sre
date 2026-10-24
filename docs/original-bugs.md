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
- **Workaround for the original:** only the reset needs the fake date.
  The check reads the two time stamps written into `SYSTEM.II` by
  `SRE RESET`, which never change afterwards, so once the galaxy is reset
  under a pre-1999-12-12 date (e.g. `faketime '1999-01-13' dosbox ...`),
  `SRE` can be played with the real date. Confirmed in practice: the
  galaxy here was reset with a fake date and the turns were then played.
- **Port (required fix):** the remake must not have this window. Use
  64-bit times everywhere, never reject a galaxy because
  of its creation date, and when importing original `.II` files accept any
  time stamp. See `DESIGN.md`.

## `checksum16` loses its high word

`(r << 16) | s` is evaluated in 16 bits, so the checksum is only the
Fletcher-style sum `s` (see `formats/II.md`). Harmless; needed only to read
or write original `.II` files.

## Conventional attack: wrong pool in one loss list (suspected)

- **Code:** in the battle loop of `3b7a:0325`, the fifth duel (defender's
  command ship hits) passes the defender's light-cruiser pool (`bp-0x38`)
  in the attacker's loss list (`3b7a:1289`).
- **Effect (from reading):** once the attacker has no heavy cruisers,
  those hits destroy the defender's own light cruisers.
- **Port:** decide when testing; see `docs/game/attacks.md`.

## One carrier carries 100,000 fighters (C precedence)

- **Code:** the invasion's fighter limit (`3b7a:051c..0557`) computes
  `carriers * 100 + mothership_bit`, and if that is not zero allows
  100,000 fighters, else none: the source was surely
  `carriers * 100 + mothership ? 100000 : 0`, which C reads as
  `(carriers * 100 + mothership) ? 100000 : 0`.
- **Effect:** one carrier lets 100,000 fighters fly; without carriers
  (and no mothership) no fighter can attack.
- **Port:** the rule meant: 100 fighters per carrier, plus 100,000 with a
  mothership (`sre_core::attack::max_forces`).

## Conventional attack: wrong pool in one loss list (port decision)

The fifth duel's loss list (above, "suspected") is taken as a typo: the
remake removes the attacker's own light cruisers there
(`sre_core::attack::invade`, `RE-CHECK(bug)`).

## Capped loans add no yearly payment (suspected)

- **Code:** when a loan would push money past 2,000,000,000, the bank
  (`3e40:1002`) pays it out in chunks and then jumps to the end of the
  loan code (`3e40:1116`), skipping `Empire[+0x1A4] += yearly_payment`.
- **Effect (from reading):** that loan is never billed through the
  yearly payment; only the per-turn interest grows the debt.
- **Port:** always add the yearly payment for what was actually lent (done:
  `sre_core::bank::take_loan`).
