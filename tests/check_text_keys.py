#!/usr/bin/env python3
"""Check that the text catalogs match the code (docs/DESIGN.md, "Text").

Every key used in the sources ("area.name" string literals under src/app
and src/ui) must exist in every catalog, and all catalogs must have the
same keys, so that both text sets and every language stay complete.

Usage: check_text_keys.py SOURCE_DIR LOCALE_DIR
"""
import pathlib
import re
import sys

KEY = re.compile(r'"([a-z_]+\.[a-z0-9_.]+)"')
ENTRY = re.compile(r'^msgid(?:_plural)? "([^"]+)"', re.MULTILINE)


def main(source_dir, locale_dir):
    used = set()
    for folder in ("app", "ui"):
        for path in pathlib.Path(source_dir, folder).rglob("*.[ch]pp"):
            used.update(KEY.findall(path.read_text(encoding="utf-8")))
    used = {k for k in used if not k.endswith((".hpp", ".cpp", ".db", ".lock", ".new"))}

    catalogs = {p: set(ENTRY.findall(p.read_text(encoding="utf-8")))
                for p in sorted(pathlib.Path(locale_dir).rglob("*.po"))}
    failures = []
    for path, keys in catalogs.items():
        for key in sorted(used - keys):
            failures.append("%s: missing %s" % (path, key))
        for key in sorted(keys - used):
            failures.append("%s: unused %s" % (path, key))
    for line in failures:
        print(line)
    if failures:
        return 1
    print("text keys: %d keys, %d catalogs ok" % (len(used), len(catalogs)))
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1], sys.argv[2]))
