#!/usr/bin/env python3
"""Extract the Trainer Tower's facility graphics and speech colors."""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/trainer_tower_graphics.json"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("decomp", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    source = (args.decomp / "src/trainer_tower.c").read_text()
    tables = {}
    for key, symbol, columns in [("single", "sSingleBattleTrainerInfo", 1),
                                  ("double", "sDoubleBattleTrainerInfo", 2)]:
        body = re.search(r"\b" + symbol + r"\[\]\s*=\s*\{(.*?)\n\};", source, re.S)[1]
        rows = re.findall(r"\{([^{}]+)\}", body)
        table = {}
        female = {}
        for row in rows:
            fields = [field.strip() for field in row.split(",")]
            assert len(fields) == columns * 2 + 1, "unexpected trainer graphics row"
            assert all(re.fullmatch(r"OBJ_EVENT_GFX_\w+", field) for field in fields[:columns])
            facility = fields[columns]
            assert facility.startswith("FACILITY_CLASS_") and facility not in table
            assert all(field in ["MALE", "FEMALE"] for field in fields[columns+1:])
            table[facility] = fields[0] if columns == 1 else fields[:2]
            genders = [field == "FEMALE" for field in fields[columns+1:]]
            if any(genders):
                female[facility] = genders
        assert table and len(table) == body.count("{"), "trainer row not extracted"
        tables[key] = table
        tables[key + "_female"] = sorted(female) if columns == 1 else female
    text = json.dumps(tables, indent=2, sort_keys=True) + "\n"
    if args.check:
        assert OUT.read_text() == text, "tower graphics table is stale"
    else:
        OUT.write_text(text)
    print(f"tower graphics verified: {len(tables['single'])} single, {len(tables['double'])} double classes")


if __name__ == "__main__":
    main()
