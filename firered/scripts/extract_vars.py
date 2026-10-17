#!/usr/bin/env python3
"""Extract all native VAR names and IDs; --check compares the checked-in table."""
import argparse
import json
from pathlib import Path
from extract_flags import defines, evaluate

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/vars.json"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("decomp", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    env = {}
    table = {}
    for name, expression in defines(args.decomp / "include/constants/vars.h"):
        env[name] = evaluate(expression, env)
        if name.startswith("VAR_"):
            table[name] = env[name]
    expected = set(range(0x4000, 0x4100)) | set(range(0x8000, 0x8015))
    # The four-element rematch backup has only its base named in the header.
    assert expected - set(table.values()) == {0x40AB, 0x40AC, 0x40AD}, "unexpected unnamed slots"
    assert not set(table.values()) - expected, "native variable slots differ"
    for id in sorted(expected - set(table.values())):
        table[f"VAR_0x{id:04X}"] = id
    assert len(table) == len(expected), "resolve aliases explicitly before exporting"
    text = json.dumps(table, indent=2, sort_keys=True) + "\n"
    if args.check:
        assert OUT.read_text() == text, "variable table is stale"
        print("variable table is up to date: 256 save slots, 21 special slots")
    else:
        OUT.write_text(text)
        print("wrote vars.json: 256 save slots, 21 special slots")


if __name__ == "__main__":
    main()
