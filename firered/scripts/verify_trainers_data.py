#!/usr/bin/env python3
"""Verify the trainer roster (assets/trainers.json) against pret/pokefirered.

Independent re-parse of the decompilation sources the roster is extracted from:

  src/data/trainers.h            gTrainers[] entries
  src/data/trainer_parties.h     sParty_* tables (TrainerMon*)
  src/battle_main.c              gTrainerMoneyTable (prize multiple per class)
  include/constants/battle_ai.h  AI_SCRIPT_* flag bits

The engine reads the JSON through crates/firered-data/src/trainers.rs
(`TrainerData`). Run this after touching assets/trainers.json or
extract_trainers() in tools/firered-asset-converter/convert.py; it must report
0 diffs. Unlike the converter (regex over whole entries), this parser walks the
decomp files line by line, so a shared misreading is unlikely.

Usage:
  verify_trainers_data.py [decomp_repo]          # diff mode (exit 1 on mismatch)
  verify_trainers_data.py [decomp_repo] --stats  # flag/party distribution only
"""

import json
import os
import re
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parent.parent
TRAINERS_JSON = WORKSPACE / "assets/trainers.json"
DEFAULT_DECOMP_REPO = next(
    (
        str(p)
        for p in (
            Path(os.environ["POKEFIRERED"]) if "POKEFIRERED" in os.environ else None,
            WORKSPACE.parent / "tmp" / "story-branches" / "reference",
            Path.home() / "develop" / "pokefirered",
            Path("/Users/liuyanghe02/develop/pokefirered"),
        )
        if p is not None and p.exists()
    ),
    "/Users/liuyanghe02/develop/pokefirered",
)

ENTRY_RE = re.compile(r"\[(TRAINER_\w+)\] = \{")
_INLINE_MON_RE = re.compile(r"\{([^{}]*\.species\s*=[^{}]*)\}")
TABLE_RE = re.compile(r"static const struct (TrainerMon\w+) (\w+)\[\] = \{")
MON_LINE_RE = re.compile(r"\.(\w+) = ([^,]+),")


def parse_trainers(path: Path):
    """gTrainers[] -> [(TRAINER_SYMBOL, body_text)], in table order."""
    entries, symbol, body = [], None, []
    for raw in path.read_text().splitlines():
        line = raw.strip()
        m = ENTRY_RE.match(line)
        if m:
            symbol, body = m.group(1), []
            continue
        if symbol is None:
            continue
        if line == "},":
            entries.append((symbol, "\n".join(body)))
            symbol = None
            continue
        body.append(line)
    return entries


def parse_parties(path: Path):
    """sParty_* tables -> {table: [ {lvl, species, moves, iv, ...} ]}.

    The RS-leftover rows spell their mons with the DUMMY_TRAINER_* macros
    (trainer_parties.h:4-19); expand them the way the decomp's preprocessor
    would so those parties are comparable."""
    text = path.read_text()
    for macro, body in (
        ("DUMMY_TRAINER_MON_IV", "{ .iv = 100, .lvl = 5, .species = SPECIES_EKANS }"),
        ("DUMMY_TRAINER_MON", "{ .lvl = 5, .species = SPECIES_EKANS }"),
        ("DUMMY_TRAINER_STARMIE", "{ .lvl = 38, .species = SPECIES_STARMIE }"),
    ):
        text = text.replace(macro, body)
    parties, table, mon = {}, None, None
    for raw in text.splitlines():
        line = raw.strip()
        m = TABLE_RE.match(line)
        if m:
            table = []
            parties[m.group(2)] = table
            # A one-line table (`= {DUMMY_TRAINER_MON};`) carries its mon on
            # this very line.
            if not _INLINE_MON_RE.search(line):
                continue
        if table is None:
            continue
        if line == "};":
            table = None
            continue
        if line == "{":
            mon = {}
            continue
        if line == "},":
            if mon is not None:
                table.append(mon)
                mon = None
            continue
        # One-line mon bodies (the dummy macros expand inline).
        inline = _INLINE_MON_RE.findall(line)
        if inline:
            for body in inline:
                entry = {}
                for key, value in MON_LINE_RE.findall(body + ","):
                    if key == "moves":
                        continue
                    entry[key] = value.strip()
                if "species" in entry:
                    table.append(entry)
            continue
        if mon is None:
            continue
        moves = re.search(r"\.moves = \{([^}]*)\}", line)
        if moves:
            mon["moves"] = re.findall(r"MOVE_(\w+)", moves.group(1))
        for key, value in MON_LINE_RE.findall(line):
            if key == "moves":
                continue  # the generic pattern truncates at the first comma
            mon[key] = value.strip()
    return parties


def parse_money_table(path: Path):
    """gTrainerMoneyTable (battle_main.c) -> {TRAINER_CLASS_*: multiple}."""
    text = path.read_text()
    seg = text.split("gTrainerMoneyTable[] =")[1].split("};")[0]
    return {
        cls: int(mult)
        for cls, mult in re.findall(r"\{(TRAINER_CLASS_\w+),\s*(\d+)\}", seg)
    }


def parse_ai_bits(path: Path):
    """include/constants/battle_ai.h -> {AI_SCRIPT_FOO: bit index}."""
    return {
        name: int(bit)
        for name, bit in re.findall(
            r"#define AI_SCRIPT_(\w+)\s+\(1 << (\d+)\)", path.read_text()
        )
    }


def parse_class_names(path: Path):
    """gTrainerClassNames -> {TRAINER_CLASS_*: battle-text string}.

    The strings carry charmap tokens (`{PKMN}` = the font's PK+MN ligature
    pair) verbatim; assets/trainers.json stores them the same way and the app
    expands them at use time."""
    return dict(
        re.findall(r"\[(TRAINER_CLASS_\w+)\]\s*=\s*_\(\"([^\"]*)\"\)", path.read_text())
    )


def expected_roster(repo: Path):
    parties = parse_parties(repo / "src" / "data" / "trainer_parties.h")
    money = parse_money_table(repo / "src" / "battle_main.c")
    ai_bits = parse_ai_bits(repo / "include" / "constants" / "battle_ai.h")
    class_names = parse_class_names(repo / "src" / "data" / "text" / "trainer_class_names.h")

    roster = []
    for symbol, body in parse_trainers(repo / "src" / "data" / "trainers.h"):
        party_m = re.search(r"\.party = \w+\((s\w+)\)", body)
        if not party_m:
            continue  # TRAINER_NONE and the other party-less rows
        name_m = re.search(r'\.trainerName = _\("([^"]+)"\)', body)
        class_m = re.search(r"\.trainerClass = (TRAINER_CLASS_\w+)", body)
        class_id = class_m.group(1) if class_m else ""

        ai_m = re.search(r"\.aiFlags = ([^,\n]+)", body)
        ai_flags = 0
        for flag in re.findall(r"AI_SCRIPT_(\w+)", ai_m.group(1) if ai_m else ""):
            if flag not in ai_bits:
                raise KeyError(f"{symbol}: unknown AI_SCRIPT_{flag}")
            ai_flags |= 1 << ai_bits[flag]

        items_m = re.search(r"\.items = \{([^}]*)\}", body)
        party = [
            {
                "level": int(mon.get("lvl", 5)),
                "species": re.sub(r"^SPECIES_", "", mon.get("species", "")),
                "moves": [mv for mv in mon.get("moves", []) if mv != "NONE"],
                "iv": int(mon.get("iv", 0)),
                "held_item": re.sub(r"^ITEM_", "", mon.get("heldItem", "ITEM_NONE")),
            }
            for mon in parties.get(party_m.group(1), [])
            if "species" in mon
        ]
        roster.append(
            {
                "id": symbol.removeprefix("TRAINER_"),
                "name": name_m.group(1) if name_m else symbol,
                "class": class_id,
                "class_display": class_names.get(class_id, ""),
                "money_mult": money.get(class_id, 0),
                "party": party,
                "items": re.findall(r"ITEM_(\w+)", items_m.group(1)) if items_m else [],
                "ai_flags": ai_flags,
                "double_battle": ".doubleBattle = TRUE" in body,
            }
        )
    return roster


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    stats_only = "--stats" in sys.argv
    repo = Path(args[0]) if args else Path(DEFAULT_DECOMP_REPO)

    expected = expected_roster(repo)
    if stats_only:
        by_flags = {}
        for row in expected:
            by_flags.setdefault(row["ai_flags"], []).append(row["id"])
        for flags in sorted(by_flags):
            print(f"ai_flags {flags:#04x} ({flags:>3}): {len(by_flags[flags])} rows")
        print(f"items: {sum(1 for r in expected if r['items'])} rows")
        print(f"double battles: {sum(1 for r in expected if r['double_battle'])} rows")
        print(f"party: {sum(len(r['party']) for r in expected)} mons in {len(expected)} rows")
        return

    got = json.loads(TRAINERS_JSON.read_text())
    diffs = []

    def diff(row_id, field, want, have):
        diffs.append(f"DIFF {row_id}.{field}: decomp={want!r} json={have!r}")

    if len(got) != len(expected):
        diff("<roster>", "row_count", len(expected), len(got))
    got_by_id = {row["id"]: row for row in got}
    for want in expected:
        have = got_by_id.get(want["id"])
        if have is None:
            diff(want["id"], "<missing>", "row", None)
            continue
        for field, value in want.items():
            actual=have.get(field)
            if field=="party":actual=[dict(mon,held_item=mon.get("held_item","NONE")) for mon in actual or []]
            if actual != value:
                diff(want["id"], field, value, actual)
    for extra in sorted(set(got_by_id) - {row["id"] for row in expected}):
        diff(extra, "<extra>", None, "row")

    if diffs:
        for line in diffs[:40]:
            print(line)
        if len(diffs) > 40:
            print(f"... {len(diffs) - 40} more")
        print(f"\nRESULT: {len(diffs)} diff(s)")
        sys.exit(1)
    print(f"checked {len(expected)} trainers against src/data/trainers.h")
    print(f"(party: {sum(len(r['party']) for r in expected)} mons, "
          f"items: {sum(1 for r in expected if r['items'])} rows, "
          f"double battles: {sum(1 for r in expected if r['double_battle'])} rows)")
    print("\nRESULT: 0 diffs — roster matches the decompilation")


if __name__ == "__main__":
    main()
