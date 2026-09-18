#!/usr/bin/env python3
"""Extract `applymovement` sequences out of pret/pokefirered into
`assets/movements.json` (M560).

The decomp keeps them in two places: the shared `Common_Movement_*` set in
`data/scripts/movement.inc`, and each map's own `*_Movement_*` labels in
`data/maps/<Map>/scripts.inc`. Both are written with the movement macros
(`asm/macros/movement.inc`), and the map files also define their own
`.macro` shorthand (PewterCity's `walk_to_gym`), which this pass inlines.

Only the instructions the port executes are kept (asm/macros/movement.inc's
table is 172 macros long; the port implements the walk/face/delay/emote/
jump/visibility families and treats anything else as unsupported).

Usage:  python3 scripts/extract_movements.py [decomp] [--check]
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSET = ROOT / "assets" / "movements.json"
DEFAULT_DECOMP = "/Users/liuyanghe02/develop/pokefirered"

# The maps whose own movements the port plays (each entry is a cutscene it
# runs today); add maps here when a new scene uses one.
MAPS = [
    "PewterCity",
    "PewterCity_Museum_1F",
    "SaffronCity_PokemonTrainerFanClub",
    "SaffronCity_PokemonTrainerFanClub",
    "ViridianCity",
    "ViridianCity_Mart",
    "PalletTown",
    "PalletTown_ProfessorOaksLab",
    "Route22",
    "SixIsland_DottedHole_SapphireRoom",
    "IndigoPlateau_Exterior",
    # The early-game scenes the audit now covers (M746): the Cerulean rival's
    # exit, Mt. Moon's fossil pair, Route 24's Rocket and Bill's teleporter —
    # the four early maps whose runnable scripts name movements of their own.
    "CeruleanCity",
    "MtMoon_B2F",
    "Route24",
    "Route25_SeaCottage",
]

# The shared script files that define movement labels outside
# `data/scripts/movement.inc`: the move tutors keep the teaching NPC's
# `jump_in_place_*` poses in their own include (M562), and the Trainer Tower's
# floor cutscenes keep theirs with the tower's own scripts (M579).
SHARED_FILES = [
    ("data", "scripts", "movement.inc"),
    ("data", "scripts", "move_tutors.inc"),
    ("data", "scripts", "trainer_tower.inc"),
    # The nurse's `Movement_Bow` (`nurse_joy_bow` + `delay_4` + `step_end`,
    # data/scripts/pkmn_center_nurse.inc:63-66): the healing scene's own bow
    # and the whiteout wake-up's (M707).
    ("data", "scripts", "pkmn_center_nurse.inc"),
]

# The instruction families the executor understands (M560/M562). Anything else
# is dropped, and the label is flagged so the port never plays a half sequence.
KNOWN_PREFIXES = (
    "face_", "walk_", "jump_", "delay_", "emote_", "set_invisible", "set_visible",
    "step_end", "lock_facing_direction", "unlock_facing_direction",
    "face_original_direction", "face_player", "face_away_player", "slide_",
    "player_run_", "disable_anim", "restore_anim",
    "nurse_joy_bow", "reveal_trainer", "shake_head_or_walk_in_place",
)
# …but not the bike-acrobatics / water-current / affine families.
UNSUPPORTED = (
    "acro_", "ride_water_current", "init_affine", "clear_affine", "walk_down_affine",
    "walk_down_start_affine", "glide_", "spin_", "fly_", "raise_hand",
    "jump_special_with_effect", "rock_smash_break", "cut_tree",
    "enable_jump_landing_ground_effect", "disable_jump_landing_ground_effect",
    "set_fixed_priority", "clear_fixed_priority",
    "reveal_trainer", "shake_head_or_walk_in_place", "start_anim_in_direction",
)


def macros(path):
    """`.macro name` -> its body, for the file-local shorthands."""
    out = {}
    lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"\s*\.macro\s+(\w+)", line)
        if not m:
            continue
        name = m.group(1)
        body = []
        for l in lines[i + 1:]:
            if re.match(r"\s*\.endm", l):
                break
            s = l.strip()
            if s and not s.startswith("@"):
                body.append(s)
        out[name] = body
    return out


def sequences(path, local_macros):
    """`Label::` -> the instruction list, macros inlined."""
    out = {}
    lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
    cur = None
    for line in lines:
        head = line.rstrip()
        # A label sits at column 0 and ends with `:` (movement.inc writes
        # `Foo::`, move_tutors.inc's own labels only `Foo:`).
        if head.endswith(":") and not line[:1].isspace():
            cur = head.rstrip(":").strip()
            out[cur] = []
            continue
        if cur is None:
            continue
        s = line.strip()
        if not s or s.startswith("@") or s.startswith("."):
            continue
        # A macro invocation is expanded in place; a bare instruction is kept.
        if s in local_macros:
            out[cur].extend(local_macros[s])
        else:
            out[cur].append(s)
    return out


def keep(label, instructions):
    """Drop instruction families the executor does not run; None if the label
    loses anything (the port then declines the whole scene)."""
    kept = []
    for instr in instructions:
        name = instr.split()[0]
        if name == "step_end":
            kept.append("step_end")
            continue
        if name.startswith(UNSUPPORTED):
            return None
        if not name.startswith(KNOWN_PREFIXES):
            return None
        kept.append(name)
    if "step_end" not in kept:
        kept.append("step_end")
    return kept


def collect(decomp):
    common = {}
    for parts in SHARED_FILES:
        path = Path(decomp).joinpath(*parts)
        if not path.exists():
            continue
        common.update({k: keep(k, v) for k, v in sequences(path, {}).items()})
    common = {k: v for k, v in common.items() if v is not None and not k.startswith("@")}
    maps = {}
    for mapname in sorted(set(MAPS)):
        path = Path(decomp) / "data" / "maps" / mapname / "scripts.inc"
        if not path.exists():
            continue
        local = macros(path)
        seqs = sequences(path, local)
        kept = {k: keep(k, v) for k, v in seqs.items()}
        maps[mapname] = {k: v for k, v in kept.items() if v is not None}
    return {
        "source": "pret/pokefirered data/scripts/movement.inc + data/maps/*/scripts.inc",
        "common": common,
        "maps": maps,
    }


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = args[0] if args else DEFAULT_DECOMP
    data = collect(decomp)
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = ASSET.read_text(encoding="utf-8") if ASSET.exists() else ""
        if have.strip() != text.strip():
            print("movements.json is stale — re-run without --check")
            return 1
        print("movements.json is up to date")
        return 0
    ASSET.write_text(text + "\n", encoding="utf-8")
    print(
        "wrote %s: %d common + %d map labels"
        % (ASSET.name, len(data["common"]), sum(len(m) for m in data["maps"].values()))
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
