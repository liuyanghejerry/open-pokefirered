#!/usr/bin/env python3
"""Extract native object graphics IDs for field spawn and Quest Log identity."""
import argparse
import json
from pathlib import Path
from extract_flags import defines, evaluate

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/object_graphics.json"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("decomp", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    env = {}
    table = {}
    for name, expression in defines(args.decomp / "include/constants/event_objects.h"):
        if name.startswith("OBJ_EVENT_GFX_") or name == "NUM_OBJ_EVENT_GFX":
            env[name] = evaluate(expression, env)
            if name != "NUM_OBJ_EVENT_GFX" and name != "OBJ_EVENT_GFX_VARS":
                table[name] = env[name]
    assert env["NUM_OBJ_EVENT_GFX"] == 152
    assert set(table.values()) == set(range(152)) | set(range(240, 256))
    assert len(table) == 168, "resolve native graphics aliases explicitly"
    text = json.dumps(table, indent=2, sort_keys=True) + "\n"
    if args.check:
        assert OUT.read_text() == text, "graphics table is stale"
        print("object graphics table is up to date: 152 graphics, 16 variable slots")
    else:
        OUT.write_text(text)
        print("wrote object_graphics.json: 152 graphics, 16 variable slots")


if __name__ == "__main__":
    main()
