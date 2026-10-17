# Bugs in the original SRE 0.994b

Behaviour of the original that the port must **not** reproduce (or must
reproduce only where file compatibility needs it). Each entry says how it was
found and what is still unknown.

## Y2K: game "not reset" with a current date

- **Seen:** in DOSBox with the host date (2026), `SRE RESET` completes, but
  `SRE` then prints "The game has not been reset. Please inform the sysop."
  With the date faked to 1999 (`faketime`), reset and play work.
- **Code:** the message is printed by `6c37:110a` when `DS:3ee6` is 0.
  `DS:3ee6` is a reference count on the loaded game: `5221:04a8` (acquire)
  calls the loader `6c37:0349` when it is 0 and stores its result (0 =
  failed); `5221:04c2` (release) saves via `6c37:0a9a` when it drops to 0.
  So under the real date the loader fails. Its failure paths print
  "data files ... tampered with" (Galaxy signature), "Game data files
  corrupt!", or "Empire file format has changed" (Empire file length vs.
  25 × 764) to the screen only; no log file is written.
- **Cause:** not yet found. Suspects: a date comparison in the load step
  (reset date vs. today, or a year stored in too few bits), or a
  timestamp/signature mismatch between `SYSTEM.II` and `GALAXY.II`. To
  locate after the corrected overlay re-import.
- **Port:** use 64-bit `time_t` throughout; any date check must work past
  2038. If the cause is a stored-format field, keep the field width in the
  file layer only.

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
