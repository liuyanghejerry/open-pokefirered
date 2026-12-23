#!/usr/bin/env python3
"""Extract the heal-location tables (M587).

`setrespawn HEAL_LOCATION_X` (`ScrCmd_setrespawn`, src/scrcmd.c:2074-2080) hands
the id to `SetLastHealLocationWarp` (src/overworld.c:632-637), which looks the
entry up in `sHealLocations` and stores its map/x/y as `lastHealLocation`. A
whiteout then warps into the *centre* that id belongs to
(`SetWhiteoutRespawnWarpAndHealerNpc`, src/heal_location.c:80-120, reading
`sWhiteoutRespawnHealCenterMapIdxs`), at that centre's own tile, and the healer
NPC there takes the party (`sWhiteoutRespawnHealerNpcIds`, :152-173 — the id
lands in `gSpecialVar_LastTalked` so the wake-up scene can `applymovement
VAR_LAST_TALKED`).

Both tables are read off `src/data/heal_locations.h` into
`assets/heal_locations.json`:

    { "locations": { "VIRIDIAN_CITY": {"map": "ViridianCity",
                                       "x": 26, "y": 27,
                                       "center": "ViridianCity_PokemonCenter_1F",
                                       "respawn": [7, 4],
                                       "healer": "LOCALID_VIRIDIAN_NURSE"}, … } }

Usage:  python3 scripts/extract_heal_locations.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "heal_locations.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

LOCATION = re.compile(
    r"\[HEAL_LOCATION_(\w+) - 1\] = \{\s*"
    r"\.mapGroup = MAP_GROUP\(MAP_(\w+)\),\s*"
    r"\.mapNum = MAP_NUM\(MAP_\w+\),\s*"
    r"\.x = (\d+),\s*"
    r"\.y = (\d+),",
    re.S,
)
# `[HEAL_LOCATION_VIRIDIAN_CITY - 1] = { MAP_GROUP(MAP_VIRIDIAN_CITY_POKEMON_CENTER_1F), MAP_NUM(…)}`
# — the spacing inside the braces varies, so allow it.
CENTER = re.compile(
    r"\[HEAL_LOCATION_(\w+) - 1\] = \{\s*MAP_GROUP\(MAP_(\w+)\)",
    re.S,
)
# `MAP_VERMILION_CITY_POKEMON_CENTER_1F` -> the port's map name.
MAP_NAME = re.compile(r"^MAP_(.+)$")
# `[HEAL_LOCATION_VIRIDIAN_CITY - 1] = LOCALID_VIRIDIAN_NURSE,`
HEALER = re.compile(r"\[HEAL_LOCATION_(\w+) - 1\] = (LOCALID_\w+),")

# `SetWhiteoutRespawnWarpAndHealerNpc`'s own tiles (src/heal_location.c:85-115):
# the house bed, the League's lobby, One Island's and the Trainer Tower's own
# coordinates; every other centre wakes the player at (7, 4), in front of the
# counter. Keyed by the *centre* map, the way the ROM compares its map ids.
RESPAWN_TILES = {
    "PalletTown_PlayersHouse_1F": (8, 5),
    "IndigoPlateau_PokemonCenter_1F": (13, 12),
    "OneIsland_PokemonCenter_1F": (5, 4),
}
RESPAWN_DEFAULT = (7, 4)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    text = (decomp / "src" / "data" / "heal_locations.h").read_text(
        encoding="utf-8", errors="replace"
    )

    # The port knows the maps by the `MAP_*` id (`assets/maps/index.json`,
    # what `GameMap::name_of_map_id` reads): look the ROM's constant up there.
    index = json.loads((ROOT / "assets" / "maps" / "index.json").read_text())
    by_id = {m["map_id"]: m["name"] for m in index["maps"]}

    def port_name(rom):
        return by_id.get("MAP_" + rom, rom)

    centers = {
        m.group(1): port_name(m.group(2)) for m in CENTER.finditer(text)
    }
    healers = {m.group(1): m.group(2) for m in HEALER.finditer(text)}

    out = {}
    for m in LOCATION.finditer(text):
        key, map_rom, x, y = m.group(1), m.group(2), int(m.group(3)), int(m.group(4))
        entry = {"map": port_name(map_rom), "x": x, "y": y}
        center = centers.get(key)
        if center:
            entry["center"] = center
            entry["respawn"] = list(RESPAWN_TILES.get(center, RESPAWN_DEFAULT))
        if key in healers:
            entry["healer"] = healers[key]
        out[key] = entry

    data = {
        "source": "pret/pokefirered src/data/heal_locations.h",
        "locations": out,
    }
    text_out = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text_out.strip():
            print("heal locations are stale — re-run without --check")
            return 1
        print("heal locations are up to date")
        return 0
    OUT.write_text(text_out + "\n", encoding="utf-8")
    print("wrote %s: %d heal locations" % (OUT.name, len(out)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
