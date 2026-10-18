# `System` record (322 bytes, `SYSTEM.II`)

A single plain (unencrypted) record; constructor `6c37:0000`, init
`6c37:011d`, "System Information" screen `6c37:01f8`. In memory it is the
global at `DS:d196`. Conventions as in `empire.md`.

| Offset | Type | Name | Confidence | Sample | Source |
|---|---|---|---|---|---|
| 0x000 | char[64] | sysop name | code | "formix" | printed after "Sysop: " `6c37:0279` |
| 0x040 | char[64] | BBS name; empty = game never reset | code | "amazing" | "BBS: " `6c37:0237`; `main` prints "Sorry, this game has not been reset" when its first byte is 0 (`1848:04de`) |
| 0x080 | char[80] | registered-to name | code | "" | "This game is registered to" `1848:0a69` |
| 0x0D0 | char[80] | bank name | code | "First Intergalactic Bank of The Solar Realm" | "Welcome to" `3e40:006b` |
| 0x120 | uint32 | time_t, set at init | code | | `6c37:012d` (from the current-time global `DS:d35c`) |
| 0x124 | uint32 | time_t, set at init | code | | `6c37:013a` |
| 0x128 | int16 | registered flag (valid range 0..5) | code | 0 | set to 0 at init; 18 functions refuse features when 0 ("not allowed to visit the bank in the unregistered versions") |
| 0x12A | Signature | signature of `GALAXY.II` | code + verified | | `II.md` |

`RE-CHECK(field)`: the char-array lengths are deduced from the offsets of
the next field; the sysop and BBS names were typed at reset in this sample.

## Validity check (`6c37:02c9`)

`main` treats the game as "not reset" unless both time stamps are
strictly between 315,000,000 and 945,000,000 seconds (1979-12-25 ..
1999-12-12), the registered flag is 0..5 and the BBS name is not empty.
The upper bound is the original's Y2K bug (`docs/original-bugs.md`).
