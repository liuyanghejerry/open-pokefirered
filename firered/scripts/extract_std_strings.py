#!/usr/bin/env python3
"""Compile the decomp's standard script strings (M574) — `gStdStringPtrs`
(`src/script_menu.c:574-605`) into `assets/std_strings.json`.

`bufferstdstring STR_VAR_n, <index>` copies one of these into a script string
buffer (`ScrCmd_bufferstdstring`, `src/scrcmd.c:1688-1695`): the indices are the
`STDSTRING_*` constants of `include/constants/menu.h`, the texts the `gText_*`
literals of `src/strings.c`. Unlike the rest of the port's corpus these live in
C source, so they get their own table.

Usage:  python3 scripts/extract_std_strings.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "std_strings.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

TABLE_ROW = re.compile(r"\[(STDSTRING_\w+)\]\s*=\s*(\w+)")
C_ID = re.compile(r"#define\s+(STDSTRING_\w+)\s+(\d+)")
C_TEXT = re.compile(r'const\s+u8\s+(\w+)\[\]\s*=\s*_\("((?:[^"\\]|\\.)*)"\);')


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)

    ids = {}
    for line in (decomp / "include" / "constants" / "menu.h").read_text().split("\n"):
        m = C_ID.search(line)
        if m:
            ids[m.group(1)] = int(m.group(2))

    menu = (decomp / "src" / "script_menu.c").read_text()
    start = menu.index("const u8 *const gStdStringPtrs[] = {")
    rows = TABLE_ROW.findall(menu[start : menu.index("};", start)])

    texts = {}
    for m in C_TEXT.finditer((decomp / "src" / "strings.c").read_text()):
        texts[m.group(1)] = m.group(2)

    strings = {}
    for name, label in rows:
        if name not in ids:
            print("skipped %s (no STDSTRING_* id)" % name, file=sys.stderr)
            continue
        if label not in texts:
            print("skipped %s (no literal for %s)" % (name, label), file=sys.stderr)
            continue
        strings[str(ids[name])] = texts[label]

    data = {
        "source": "pret/pokefirered src/script_menu.c gStdStringPtrs + src/strings.c",
        "count": len(strings),
        "strings": {k: strings[k] for k in sorted(strings, key=int)},
        # The `STDSTRING_*` spellings the scripts use as the index argument.
        "names": {k: name for name, k in sorted(((n, str(i)) for n, i in ids.items()), key=lambda kv: int(kv[1]))},
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("std strings are stale — re-run without --check")
            return 1
        print("std strings are up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    print("wrote %s: %d STDSTRING_* texts" % (OUT.name, len(strings)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
