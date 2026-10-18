# `.II` data file format (SRE 0.994b)

The game state lives in `Data/*.II`, with copies in `Backup/*.II` made by the
daily maintenance (overlay function `5680:0c52`, which only copies files):

`System`, `Empire`, `Galaxy`, `Player`, `Pirate`, `Battles`, `Trading`,
`CovertOp`, `Message`, `Report`, `Event`.

None ship with the game; `SRE RESET` creates them. Everything marked
**verified** below was checked against files from a real `SRE RESET` run in
DOSBox (`tools/ii_decode.py` decodes and verifies a whole `Data` directory).

## Overview

There are three kinds of file:

| File | Kind | Record size | Signed by |
|---|---|---|---|
| `SYSTEM.II` | plain, one record | 322 (`0x142`) | — |
| `PLAYER.II` | plain, one record per player | 114 (`0x72`) | — |
| `GALAXY.II` | encrypted, one record (whole file) | file size (966 after reset) | `SYSTEM.II` @ `0x12A` |
| `EMPIRE.II` | encrypted, one record per empire slot | 764 | `GALAXY` @ `0x54 + 24*i` |
| `PIRATE.II` | encrypted, one record per pirate slot | 262 | `GALAXY` @ `0x2AC + 24*i` |
| `BATTLES`, `TRADING`, `COVERTOP`, `MESSAGE`, `REPORT`, `EVENT` | probably the stream format below | — | in-record |

The signature chain is **verified**: the System record holds Galaxy's
signature, and the decrypted Galaxy record holds one signature per Empire and
Pirate record. A reset game had 25 empire slots and 9 pirate slots (19100 and
2358 bytes). Tampering with any file breaks its own signature, and since the
signatures are random-keyed and stored in the parent file, records cannot be
copied between games or slots.

Each record is the raw memory image of a C++ object (Borland large model,
16-bit `int`, little-endian). Field layouts are documented per class as they
are recovered.

## Record files (code segment `2144`)

All `.II` files are accessed through one small class (`0x8C` bytes,
constructor `2144:096f`):

| Offset | Size | Field |
|---|---|---|
| 0x00 | 128 | `name` — path |
| 0x80 | 2 | `fd` — DOS handle, -1 when closed |
| 0x82 | 2 | `recsize` |
| 0x84 | 2 | `error` — last errno, 1 on short read/write |
| 0x86 | 4 | cached file position (-1 = unknown) |
| 0x8A | 1 | `xor_key` |
| 0x8B | 1 | `xor_len` (0 is treated as 1) |

Constructor arguments: `(this, name, recsize, xor_key, xor_len)`.

- `count()` (`2144:0f6d`) = file length / `recsize`.
- `read(recno, n, buf)` (`2144:0be7`) seeks to `recno * recsize` and reads
  `n` records; `write` (`2144:0d28`) is the mirror.
- Both pass the buffer through `2144:0b5c`, which XORs byte `i` of each
  record with `xor_key + (i % xor_len)`. It is skipped when `xor_key == 0`
  and `xor_len == 1`, which is what every `.II` file seen so far uses, so
  this layer does nothing in practice.

Galaxy is read by opening the file with `recsize = 1` to get its length, then
reopening with `recsize` = that length and reading record 0 (loader
`6c37:0349`).

## Signature (24 bytes) — verified

| Offset | Size | Field |
|---|---|---|
| 0x00 | 4 | `sum` — `checksum16` of the plaintext, as uint32 (high word always 0) |
| 0x04 | 4 | `crc` — `crc32` of the plaintext |
| 0x08 | 8 | `key` — initial encryption key (random, from Borland `rand()`) |
| 0x10 | 8 | `final_key` — key state after encrypting the whole buffer |

Code: constructor `14f6:000f` (zeroes it), make `14f6:005c`, verify
`14f6:0147`, decrypt-in-place `14f6:01cb`. Algorithms in overlay `741f`.

## Algorithms — verified

### `crc32` (`741f:009a`, table `741f:0000`)

Reflected CRC-32, polynomial `0xEDB88320`, initial value `0xFFFFFFFF`, **no
final XOR**:

```
crc = 0xFFFFFFFF
for b in buf: crc = (crc >> 8) ^ table[(crc ^ b) & 0xFF]
```

### `checksum16` (`741f:0130`)

```
a = 0; s = 0; r = 0            // all 16-bit
for b in buf:
    r ^= b; r = ror16(r, 1)
    a += b
    s += a
return (r << 16) | s           // computed in 16 bits: r << 16 == 0
```

The original evaluates `r << 16` in a 16-bit register, so the rotate-XOR part
is lost and the result is just `s` (high word 0). Any reader must reproduce
this, or every checksum will mismatch.

### Encryption (`741f:0196` encrypt, `741f:028c` decrypt + verify)

An XOR stream cipher with an 8-byte evolving key. With `k[8]` = `key` and
`c` = 0 (uint8):

```
for i in 0 .. len-1:
    j = i & 7
    p = plaintext byte i
    out[i] = p ^ k[j]
    k[j] = rol8(k[j], 3) ^ c ^ p
    c = c + 7  (mod 256)
final_key = k
```

Decryption is the same with `p = in[i] ^ k[j]`; after the last byte, `k` must
equal `final_key`, otherwise the record fails the "data security check".

## Known fields

Only what is obvious from the reset sample so far; full layouts come from
the class code.

- `SYSTEM` (322): `0x00` char[] (`"formix"` in the sample), `0x40` char[]
  (`"amazing"`), `0xD0` bank name (`"First Intergalactic Bank of The Solar
  Realm"`), `0x120` and `0x124` two `time_t` (Unix seconds), `0x12A` Galaxy
  signature.
- `GALAXY`: `0x00` galaxy name (char[], `"Andromedae"`), `0x40`..`0x53`
  `time_t` values, `0x54` 25 Empire signatures, `0x2AC` 9 Pirate signatures,
  then settings from `0x384`.
- `PLAYER` (114): `0x02` user name (char[32], upper case), `0x22` name
  (char[32]), `0x42` 16 char/attribute pairs (`20 07` = blank, grey), `0x62`
  two `time_t`.
- `EMPIRE` (764): `0x00` int16 controlling player (-1 = free slot), `0x24` two
  `time_t`, then starting values (planet counts, resources) from `0x30`.

## Stream format (code segment `1629`, "streamfile") — not yet seen

The persistence code in segment `1629` reads and writes a stream of
self-describing objects. It is probably used by the files that were still
empty after the reset (Battles, Trading, CovertOp, Message, Report, Event);
this is **unverified**.

```
record := header[80] data[header.size]
```

| Offset | Size | Field | Notes |
|---|---|---|---|
| 0x00 | 2 | `size` | int16, length of `data`. Negative: record is skipped ("negative packet size"). |
| 0x02 | 24 | `name_sig` | signature of the class-name field |
| 0x1A | 30 | `class_name` | NUL-terminated C++ class name, encrypted with `name_sig` |
| 0x38 | 24 | `data_sig` | signature of `data` |

Reading (`1629:0102`): read the header; decrypt and verify `class_name`
("header corrupted, skipping record" on failure); create the object by name
(factory `1629:004e`, "couldn't match class header {...}"); call its virtual
size method (vtable + 8), zero the object after its 2-byte vtable pointer,
read `size` bytes over it at `object + 2`, then decrypt and verify ("Data
security check failed"). Files are written to `<name>.$$$` and renamed
(`1629:07c7`).

## Open points

- Field layouts of every class.
- Whether the slot counts (25 empires, 9 pirates) are fixed or come from a
  Galaxy setting.
- Confirm the stream format on non-empty Battles/Message/... files.
- Exact use of `rand()` to derive keys (`14f6:005c`); only needed to
  reproduce files byte for byte.

## Clocks after a reset

A reset writes the current time into SYSTEM `+0x120`/`+0x124`, GALAXY
`+0x40`, `+0x44`, `+0x48`, `+0x3BA`, EMPIRE `+0x24`/`+0x28` of every slot
and PIRATE `+0x22` of every team, over a few seconds (values within about
a minute of each other). `tools/galaxy_now.py` moves all but SYSTEM's to the
present and re-signs the files; `re/dosbox/prepare.sh` runs it when it
installs the galaxy template, which had to be reset under a 1999 date.
