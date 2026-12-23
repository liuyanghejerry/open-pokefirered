#!/usr/bin/env python3
"""Extract every text label the decomp ships (M565).

`data/maps/*/text.inc` and `data/text/*.inc` hold the game's whole dialogue
corpus: a `Label::` line followed by `.string "…"` fragments that the scanner
concatenates. This pass keeps each label's fragments **byte for byte** — the
control codes (`\\n`, `\\l`, `\\p`), the `{PLAYER}` / `{RIVAL}` / `{PKMN}`
placeholders and the `$` terminator all stay as written — so the runtime can
print the ROM's own line instead of a hand-copied one.

`.braille "…"` lines (39 of them, the Sevii braille slabs) go to their own
table: they are braille glyph codes, not text to print. The one
`.if REVISION < 1 / .else / .endif` (data/text/help_system.inc:980-986) takes
its `.else` branch — this port is the rev-1 ROM the audit measures against.

Usage:  python3 scripts/extract_texts.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "text"
INDEX = OUT / "lines.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

STRING = re.compile(r'^\s*\.string\s+"(.*)"\s*$')
BRAILLE = re.compile(r'^\s*\.braille\s+"(.*)"\s*$')
# A label line: `Name:`/`Name::`, optionally with a trailing comment. A line
# like `\t.equ FOO, BAR` or `\t.byte 1` has a space and never matches.
LABEL = re.compile(r'^[A-Za-z_][A-Za-z0-9_.]*:{1,2}\s*(?:@.*)?$')
# `src/strings.c`'s own table: `const u8 gText_BoulderBadge[] = _("BOULDERBADGE");`
# — the `gText_*` / `gOtherText_*` / `gExpandedPlaceholder_*` family the C code
# uses (the list menus' rows, the save prompts, the mart's strings…). They are
# real text labels the scripts' `msgbox gText_…` also reach (M724).
C_STRING = re.compile(
    r'^\s*(?:static\s+)?const\s+u8\s+(g\w+)\[\]\s*=\s*_\("(.*)"\);\s*$'
)
C_STRING_CONCAT = re.compile(
    r'^\s*(?:static\s+)?const\s+u8\s+(g\w+)\[\]\s*=\s*_\("(.*)"\s*$'
)


def text_files(decomp: Path):
    files = sorted((decomp / "data" / "maps").glob("*/text.inc"))
    files += sorted(p for p in (decomp / "data" / "text").glob("*.inc"))
    # A few script files carry their own text labels (`data/scripts/
    # cable_club.inc`'s `Text_TakeSeatStartBattle`, …); they are scanned too,
    # and a label with no `.string` fragment of its own is dropped below.
    files += sorted(p for p in (decomp / "data" / "scripts").glob("*.inc"))
    # …and `data/event_scripts.s` carries a few text labels of its own
    # (`Text_WirelessClubUndergoingAdjustments`).
    shared = decomp / "data" / "event_scripts.s"
    if shared.exists():
        files.append(shared)
    return files


def c_string_lines(decomp: Path):
    """`src/strings.c`'s label -> text pairs (`const u8 gX[] = _("…");`).

    A few of the entries sit on two lines (`_("…"\n    "…");`) — the scanner
    folds those, and anything it cannot parse is left out."""
    path = decomp / "src" / "strings.c"
    if not path.exists():
        return {}
    out: dict[str, str] = {}
    pending: tuple[str, str] | None = None
    for raw in path.read_text(encoding="utf-8", errors="replace").splitlines():
        line = raw.rstrip()
        if pending is not None:
            m = re.match(r'^\s*"([^"]*)"\);?\s*$', line)
            if m:
                out[pending[0]] = pending[1] + m.group(1)
                pending = None
                continue
            pending = None
        m = C_STRING.match(line)
        if m:
            out[m.group(1)] = m.group(2)
            continue
        m = C_STRING_CONCAT.match(line)
        if m:
            pending = (m.group(1), m.group(2))
    return out


def collect(decomp: Path):
    lines: dict[str, str] = {}
    braille: dict[str, str] = {}
    labels = 0
    skipped_directives: dict[str, int] = {}
    for path in text_files(decomp):
        cur = None
        cur_braille = False
        # The one conditional: `REVISION < 1` is false for this (rev-1) ROM,
        # so the `.else` arm wins.
        in_dead_branch = False
        for raw in path.read_text(encoding="utf-8", errors="replace").splitlines():
            line = raw.rstrip()
            s = line.strip()
            # Both spellings are labels the assembler takes: `::` is the one
            # the map text files use, a single `:` the one a script file's own
            # text labels carry (`data/scripts/mystery_event_club.inc:111`,
            # `Text_IdLoveToHearYourProfile:`). A single-colon label is only a
            # *text* label when `.string` fragments follow it — the `if v`
            # filter at the end drops the script labels that carry none.
            if s.endswith("::") or (s.endswith(":") and LABEL.match(s)):
                cur = s[:-2] if s.endswith("::") else s[:-1]
                cur_braille = False
                labels += 1
                continue
            if cur is None:
                continue
            if s.startswith(".if "):
                in_dead_branch = "REVISION < 1" in s
                continue
            if s == ".else":
                in_dead_branch = False
                continue
            if s == ".endif":
                continue
            if in_dead_branch:
                continue
            m = STRING.match(line) or BRAILLE.match(line)
            if m:
                if BRAILLE.match(line):
                    braille[cur] = braille.get(cur, "") + m.group(1)
                    cur_braille = True
                else:
                    lines[cur] = lines.get(cur, "") + m.group(1)
                continue
            if s and s.startswith("."):
                skipped_directives[s.split()[0]] = skipped_directives.get(s.split()[0], 0) + 1
    # `src/strings.c`'s own table joins the corpus (M724): the C code's
    # `gText_*` family, which the scripts reach too (`msgbox gText_…`).
    for label, text in c_string_lines(decomp).items():
        lines.setdefault(label, text)
    # A script label with commands but no text of its own is not a text label.
    lines = {k: v for k, v in lines.items() if v}
    braille = {k: v for k, v in braille.items() if v}
    return {
        "source": (
            "pret/pokefirered data/maps/*/text.inc + data/text/*.inc"
            " + the text labels inside data/scripts/*.inc + src/strings.c"
        ),
        "files": len(text_files(decomp)),
        "labels": labels,
        "braille_labels": len(braille),
        "skipped_directives": dict(sorted(skipped_directives.items())),
        "lines": lines,
        "braille": braille,
    }


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    data = collect(decomp)
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = INDEX.read_text(encoding="utf-8") if INDEX.exists() else ""
        if have.strip() != text.strip():
            print("text lines are stale — re-run without --check")
            return 1
        print("text lines are up to date")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    INDEX.write_text(text + "\n", encoding="utf-8")
    print(
        "wrote %s: %d labels (%d braille), %d files"
        % (INDEX.name, data["labels"], data["braille_labels"], data["files"])
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
