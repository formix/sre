#!/usr/bin/env python3
"""Flatten a Borland C++ 3.x VROOMM-overlaid DOS EXE into a single MZ image.

Each overlay's code is appended as a new segment (after the original BSS/stack
area, so nothing overlaps), its fixups become ordinary MZ relocations, and each
stub entry `INT 3Fh; dw ofs; db 0` is rewritten as `JMP FAR newseg:ofs`.

The result is meant for static analysis (Ghidra/REA), not for execution.

Usage: deoverlay.py IN.EXE OUT.EXE [MAP.json]
"""
import json
import struct
import sys

FBOV = b"FBOV"
STUB_HDR = 0x20          # stub header size; entries follow
ENTRY_SIZE = 5           # CD 3F lo hi 00
SEGFLAG_STUB = 3


def para(n):
    return (n + 15) // 16


def main(src, dst, mapfile=None):
    d = open(src, "rb").read()
    (cblp, cp, crlc, cparhdr, minalloc, maxalloc, ss, sp, csum, ip, cs,
     lfarlc, ovno) = struct.unpack_from("<13H", d, 2)
    hdr = cparhdr * 16
    load_end = (cp - 1) * 512 + (cblp or 512)
    image = bytearray(d[hdr:load_end])
    relocs = [struct.unpack_from("<HH", d, lfarlc + 4 * i) for i in range(crlc)]
    relocs = [(seg, off) for off, seg in relocs]

    if d[load_end:load_end + 4] != FBOV:
        sys.exit("no FBOV overlay block after load image")
    _, ovl_size, segtab, segcnt = struct.unpack_from("<4sIII", d, load_end)
    ovl_data = load_end + 16
    segs = [struct.unpack_from("<4H", d, segtab + 8 * i) for i in range(segcnt)]

    # New overlay segments start past the original BSS/stack so they never
    # alias memory the program uses at runtime.
    next_seg = para(len(image)) + minalloc
    out_map = {"overlays": [], "resident_segments": []}

    for idx, (seg, size, flags, minoff) in enumerate(segs):
        if flags != SEGFLAG_STUB:
            out_map["resident_segments"].append(
                {"index": idx, "seg": seg, "size": size, "flags": flags})
            continue
        stub = seg * 16
        if image[stub:stub + 2] != b"\xcd\x3f":
            sys.exit("segment %04x flagged as stub but lacks INT 3Fh" % seg)
        fileoff, codesz, fixsz, nent = struct.unpack_from("<IHHH", image, stub + 4)
        code = bytearray(d[ovl_data + fileoff:ovl_data + fileoff + codesz])
        fix = d[ovl_data + fileoff + codesz:ovl_data + fileoff + codesz + fixsz]
        newseg = next_seg
        next_seg += para(codesz)

        # Each fixup word in the code holds the byte offset of the target's
        # entry in the segment table (index * 8), not a paragraph: replace it
        # with that segment's image-relative paragraph, then register it as an
        # ordinary MZ relocation.
        for (off,) in struct.iter_unpack("<H", fix):
            if off + 2 > codesz:
                sys.exit("overlay %d: fixup at %04x outside code" % (idx, off))
            (ref,) = struct.unpack_from("<H", code, off)
            if ref % 8 or ref // 8 >= segcnt:
                sys.exit("overlay %d: fixup at %04x holds %04x, not a segment "
                         "table offset" % (idx, off, ref))
            struct.pack_into("<H", code, off, segs[ref // 8][0])
            relocs.append((newseg, off))

        entries = []
        for e in range(nent):
            at = stub + STUB_HDR + ENTRY_SIZE * e
            if image[at:at + 2] != b"\xcd\x3f":
                sys.exit("bad stub entry at %05x" % at)
            (target,) = struct.unpack_from("<H", image, at + 2)
            image[at:at + 5] = b"\xea" + struct.pack("<HH", target, newseg)
            relocs.append((seg, (at - stub) + 3))
            entries.append({"stub_off": at - stub, "target_off": target})

        pad = para(codesz) * 16 - codesz
        image.extend(b"\0" * (newseg * 16 - len(image)))
        image.extend(code + b"\0" * pad)
        out_map["overlays"].append({
            "index": idx, "stub_seg": seg, "new_seg": newseg,
            "code_size": codesz, "fixups": fixsz // 2, "entries": entries})

    # Rebuild header: 0x1C bytes of fields, then the relocation table.
    reloc_off = 0x1C
    new_hdr_paras = para(reloc_off + 4 * len(relocs))
    total = new_hdr_paras * 16 + len(image)
    header = bytearray(new_hdr_paras * 16)
    struct.pack_into("<2s13H", header, 0, b"MZ",
                     total % 512, (total + 511) // 512,
                     len(relocs), new_hdr_paras, 0, maxalloc, ss, sp, 0, ip, cs,
                     reloc_off, 0)
    for i, (seg, off) in enumerate(relocs):
        struct.pack_into("<HH", header, reloc_off + 4 * i, off, seg)

    with open(dst, "wb") as f:
        f.write(header + image)
    print("%s: %d overlays flattened, %d relocations, image %d bytes"
          % (dst, len(out_map["overlays"]), len(relocs), len(image)))
    if mapfile:
        with open(mapfile, "w") as f:
            json.dump(out_map, f, indent=1)


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    main(*sys.argv[1:])
