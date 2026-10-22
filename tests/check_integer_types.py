#!/usr/bin/env python3
"""Reject plain integer types in the game sources (docs/DESIGN.md, "Integer types").

`int`, `short`, `long` (and `long long`) and `unsigned` must not appear in
C++ code under the given directory: game code uses the project aliases
(i16, i32, u8, ...) of src/core/types.hpp. Comments and string literals are
ignored. A line may use them to talk to a library or the language (e.g.
`int main()`, std::error_category::message(int)) when it carries a comment
starting with `interop:` that says why.

Usage: check_integer_types.py SOURCE_DIR
"""
import pathlib
import re
import sys

FORBIDDEN = re.compile(r"\b(int|short|long|unsigned)\b")
MARKER = "// interop:"
EXTENSIONS = {".hpp", ".cpp", ".h", ".cc", ".in"}


def strip_code(text):
    """Blank out comments, string and character literals, keeping line breaks."""
    out = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            i = j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append("\n" * text.count("\n", i, j))
            i = j
        elif text.startswith('R"', i):
            m = re.match(r'R"([^(]*)\(', text[i:])
            end = ")" + (m.group(1) if m else "") + '"'
            j = text.find(end, i)
            j = n if j < 0 else j + len(end)
            out.append("\n" * text.count("\n", i, j))
            i = j
        elif c in "\"'":
            j = i + 1
            while j < n and text[j] != c:
                j += 2 if text[j] == "\\" else 1
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def main(source_dir):
    failures = []
    for path in sorted(pathlib.Path(source_dir).rglob("*")):
        if path.suffix not in EXTENSIONS or not path.is_file():
            continue
        raw = path.read_text(encoding="utf-8").splitlines()
        code = strip_code(path.read_text(encoding="utf-8")).splitlines()
        for number, line in enumerate(code, 1):
            if FORBIDDEN.search(line) and MARKER not in raw[number - 1]:
                failures.append("%s:%d: %s" % (path, number, raw[number - 1].strip()))
    for failure in failures:
        print(failure)
    if failures:
        print("%d line(s) use a plain integer type: use i16/i32/u8/... "
              "(src/core/types.hpp) or mark an interop line" % len(failures))
        return 1
    print("integer types: ok")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1]))
