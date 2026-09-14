#!/usr/bin/env python3
"""Regenerate firered/assets/items.json from the pret/pokefirered decomp.

The decomp's src/data/items.json is the authoritative item table (375
entries). This script merges it with the repo's derived fields (heal /
cures / teach / ball_bonus) so the runtime can classify every bag item
the way the original does:

- ``item_type`` mirrors the ROM's ``struct Item.type`` byte
  (include/item.h): ITEM_TYPE_MAIL=0, PARTY_MENU=1, FIELD=2,
  UNUSED=3, BAG_MENU=4. It decides which exit callback the bag USE
  action takes (src/bag.c ItemMenuAction table).
- ``field_use_func`` carries the ROM's ``fieldUseFunc`` name verbatim
  (FieldUseFunc_Medicine, FieldUseFunc_Repel, ...) — the per-item
  route inside the party/field paths.

Usage: python3 scripts/gen_items_json.py [path/to/pokefirered]
"""
import json
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DECOMP_DEFAULT = Path.home() / "develop" / "pokefirered"

TYPE_NAMES = {
    0: "MAIL",
    "ITEM_TYPE_MAIL": "MAIL",
    1: "PARTY_MENU",
    "ITEM_TYPE_PARTY_MENU": "PARTY_MENU",
    2: "FIELD",
    "ITEM_TYPE_FIELD": "FIELD",
    3: "UNUSED",
    "ITEM_TYPE_UNUSED": "UNUSED",
    4: "BAG_MENU",
    "ITEM_TYPE_BAG_MENU": "BAG_MENU",
}

POCKET_NAMES = {
    "POCKET_ITEMS": "ITEMS",
    "POCKET_POKE_BALLS": "POKE_BALLS",
    "POCKET_TM_CASE": "TM_CASE",
    "POCKET_BERRY_POUCH": "BERRY_POUCH",
    "POCKET_KEY_ITEMS": "KEY_ITEMS",
}


def rom_name(english: str) -> str:
    # decomp "POKé BALL" -> repo "POKE_BALL"; uppercase, underscores.
    return (
        english.upper()
        .replace("É", "E")
        .replace("é", "E")
        .replace(" ", "_")
        .replace("-", "_")
        .replace(".", "")
    )


def main() -> None:
    decomp_root = Path(sys.argv[1]) if len(sys.argv) > 1 else DECOMP_DEFAULT
    decomp = json.loads((decomp_root / "src/data/items.json").read_text())["items"]
    ours = json.loads((REPO / "assets/items.json").read_text())
    if isinstance(ours, dict):
        ours = ours["items"]
    prev = {x["name"]: x for x in ours}

    out = []
    unmatched = []
    for item in decomp:
        name = rom_name(item["english"])
        old = prev.get(name)
        if old is None:
            unmatched.append(name)
        raw_type = item["type"]
        if isinstance(raw_type, int):
            # "u8 type; // unused for balls" — ball rows carry the ball id.
            type_name = f"BALL_ID_{raw_type}"
        else:
            type_name = TYPE_NAMES.get(raw_type, str(raw_type))
        entry = {
            "name": name,
            "price": item["price"],
            "battle_usage": item["battleUsage"],
            "item_type": type_name,
            "field_use_func": (
                None if item["fieldUseFunc"] in ("NULL", None) else item["fieldUseFunc"]
            ),
            "pocket": POCKET_NAMES.get(item["pocket"], item["pocket"]),
            # The bag's message window prints this (`ItemId_GetDescription`,
            # src/data/items.json's own `gItemDescription_*` text). The
            # decomp JSON carries the C source's escape as a literal `\n`;
            # the runtime wants the line breaks themselves (the same
            # convention as summary/move_text.json).
            "description": (item.get("description_english") or "").replace("\\n", "\n"),
        }
        # Carry the repo's derived effect fields forward unchanged.
        for key in ("heal", "cures", "teach", "ball_bonus"):
            if old is not None and old.get(key) is not None:
                entry[key] = old[key]
        out.append(entry)

    (REPO / "assets/items.json").write_text(
        json.dumps(out, ensure_ascii=False, indent=1) + "\n"
    )
    print(f"wrote {len(out)} items ({len(unmatched)} without prior derived fields)")
    if unmatched:
        print("new/renamed:", ", ".join(sorted(unmatched)[:20]))


if __name__ == "__main__":
    main()
