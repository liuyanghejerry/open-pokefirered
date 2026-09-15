#!/usr/bin/env python3
"""Compile the decomp's `multichoice` lists (M575) into
`assets/multichoice.json`.

`multichoice left, top, MULTICHOICE_X, ignoreBPress` names an entry of
`sMultichoiceLists` (`src/script_menu.c:505-570`), whose `list` is one of the
`sMultichoiceList_*` arrays right above it (`:42-500`) — each row is a text
label. The ids are the `MULTICHOICE_*` constants of
`include/constants/menu.h`.

The texts are the `gText_*` literals of `src/strings.c` (C source, not part of
the port's `data/**/*.inc` corpus), so they are resolved here and stored
outright.

Usage:  python3 scripts/extract_multichoice.py [decomp] [--check]
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "multichoice.json"
DEFAULT_DECOMP = "/Users/liuyanghe02/develop/pokefirered"

C_ID = re.compile(r"#define\s+(MULTICHOICE_\w+)\s+(\d+)")
LIST_DEF = re.compile(
    r"static const struct MenuAction (sMultichoiceList_\w+)\[\] = \{(.*?)\n\};", re.S
)
LIST_ROW = re.compile(r"\{\s*(\w+)")
TABLE_ROW = re.compile(r"\[(MULTICHOICE_\w+)\]\s*=\s*MULTICHOICE\((sMultichoiceList_\w+)\)")
C_TEXT = re.compile(r'const\s+u8\s+(\w+)\[\]\s*=\s*_\("((?:[^"\\]|\\.)*)"\);')


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)

    ids = {}
    for line in (decomp / "include" / "constants" / "menu.h").read_text().split("\n"):
        m = C_ID.search(line)
        if m:
            ids[m.group(1)] = int(m.group(2))

    src = (decomp / "src" / "script_menu.c").read_text()
    lists = {
        name: LIST_ROW.findall(body) for name, body in LIST_DEF.findall(src)
    }
    table = TABLE_ROW.findall(src)

    texts = {}
    for m in C_TEXT.finditer((decomp / "src" / "strings.c").read_text()):
        texts[m.group(1)] = m.group(2)

    out = {}
    missing = []
    for name, symbol in table:
        if name not in ids:
            continue
        labels = lists.get(symbol, [])
        items = []
        for label in labels:
            if label in texts:
                items.append(texts[label])
            else:
                missing.append(label)
        out[str(ids[name])] = {"name": name, "items": items}

    data = {
        "source": "pret/pokefirered src/script_menu.c sMultichoiceLists + include/constants/menu.h",
        "count": len(out),
        "lists": {k: out[k] for k in sorted(out, key=int)},
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("multichoice table is stale — re-run without --check")
            return 1
        print("multichoice table is up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    total = sum(len(v["items"]) for v in out.values())
    print(
        "wrote %s: %d lists (%d rows)%s"
        % (
            OUT.name,
            len(out),
            total,
            "" if not missing else " — %d labels not in strings.c" % len(missing),
        )
    )
    if missing:
        print("   " + ", ".join(sorted(set(missing))[:8]), file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
