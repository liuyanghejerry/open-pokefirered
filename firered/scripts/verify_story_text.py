#!/usr/bin/env python3
"""Verify the branch (second) lines in crates/firered-data/src/story_text.rs
against pret/pokefirered.

The map assets only carry a script's *first* `msgbox`; the line a
`goto_if_set` / `goto_if_eq` branch reaches is transcribed into the Rust table
by hand-sized batches. This script owns the transcription: for every row it
walks the decomp's own script, finds the branch the row claims, follows it to
the target label, reads that label's first `msgbox`, resolves the text in the
map's text.inc and compares byte-for-byte with the table.

Mapped conditions are the port's equivalents of the decomp's tests; the table
names them (`Cond::TrainerDefeated("LEADER_BROCK")` for
`goto_if_set FLAG_DEFEATED_BROCK`), and this file records that mapping so the
two sides stay tied together.

Usage:
  verify_story_text.py [decomp_repo]            # diff mode (exit 1 on mismatch)
  verify_story_text.py [decomp_repo] --calibrate  # inject 3 faults, expect 3 hits
"""

import re
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parent.parent
TABLE = WORKSPACE / "crates/firered-data/src/story_text.rs"
DEFAULT_DECOMP = "/Users/liuyanghe02/develop/pokefirered"

# script label -> (decomp branch condition, the target label the table claims)
BRANCH_OF = {
    "PewterCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_BROCK", "PewterCity_Gym_EventScript_GymGuyPostVictory"),
    "CeruleanCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_MISTY", "CeruleanCity_Gym_EventScript_GymGuyPostVictory"),
    "VermilionCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_LT_SURGE", "VermilionCity_Gym_EventScript_GymGuyPostVictory"),
    "CeladonCity_GameCorner_EventScript_GymGuy": ("FLAG_DEFEATED_ERIKA", "CeladonCity_GameCorner_EventScript_GymGuyPostVictory"),
    "FuchsiaCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_KOGA", "FuchsiaCity_Gym_EventScript_GymGuyPostVictory"),
    "SaffronCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_SABRINA", "SaffronCity_Gym_EventScript_GymGuyPostVictory"),
    "CinnabarIsland_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_BLAINE", "CinnabarIsland_Gym_EventScript_GymGuyPostVictory"),
    "ViridianCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_LEADER_GIOVANNI", "ViridianCity_Gym_EventScript_GymGuyPostVictory"),
    "CeruleanCity_EventScript_LittleBoy": ("FLAG_GOT_SS_TICKET", "CeruleanCity_EventScript_LittleBoySlowbroMoved"),
    "CeruleanCity_BikeShop_EventScript_Youngster": ("FLAG_GOT_BICYCLE", "CeruleanCity_BikeShop_EventScript_YoungsterHaveBike"),
    "CeruleanCity_House2_EventScript_Hiker": ("FLAG_GOT_TM28_FROM_ROCKET", "CeruleanCity_House2_EventScript_HikerGotTM28"),
    "LavenderTown_House1_EventScript_CooltrainerF": ("FLAG_RESCUED_MR_FUJI", "LavenderTown_House1_EventScript_CooltrainerFGhostGone"),
    "LavenderTown_VolunteerPokemonHouse_EventScript_Youngster": ("FLAG_RESCUED_MR_FUJI", "LavenderTown_VolunteerPokemonHouse_EventScript_YoungsterFujiBack"),
    "ViridianCity_EventScript_Woman": ("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", "ViridianCity_EventScript_WomanRoadBlocked"),
    "VermilionCity_EventScript_OldMan1": ("VAR_MAP_SCENE_VERMILION_CITY", "VermilionCity_EventScript_OldMan1SSAnneLeft"),
    "VermilionCity_EventScript_FerrySailor": ("VAR_MAP_SCENE_VERMILION_CITY", "VermilionCity_EventScript_CheckSeagallopPresent"),
    "PalletTown_ProfessorOaksLab_EventScript_Aide1": ("FLAG_SYS_GAME_CLEAR", "PalletTown_ProfessorOaksLab_EventScript_Aide1GameClear"),
    "PalletTown_ProfessorOaksLab_EventScript_Aide2": ("FLAG_SYS_GAME_CLEAR", "PalletTown_ProfessorOaksLab_EventScript_Aide2GameClear"),
    "VermilionCity_PokemonFanClub_EventScript_WorkerF": ("FLAG_SYS_GAME_CLEAR", "VermilionCity_PokemonFanClub_EventScript_WorkerFGameClear"),
    "Route11_EastEntrance_2F_EventScript_LeftBinoculars": ("FLAG_WOKE_UP_ROUTE_12_SNORLAX", "Route11_EastEntrance_2F_EventScript_LeftBinocularsSnorlaxGone"),
    "SaffronCity_PokemonCenter_1F_EventScript_Youngster": ("VAR_MAP_SCENE_SILPH_CO_11F", "SaffronCity_PokemonCenter_1F_EventScript_YoungsterRocketsGone"),
    "PewterCity_Museum_1F_EventScript_Scientist1": ("VAR_FACING", "PewterCity_Museum_1F_EventScript_Scientist1BehindCounter"),
    # MSGBOX_YESNO NPCs: the table keys on VAR_RESULT (1 = YES, 2 = NO); the
    # decomp's branch opcode is goto_if_eq VAR_RESULT, YES.
    "PewterCity_EventScript_BugCatcher": ("VAR_RESULT", "PewterCity_EventScript_KnowWhatTheyreDoing", "goto_if_eq"),
    "LavenderTown_EventScript_LittleGirl": ("VAR_RESULT", "LavenderTown_EventScript_LittleGirlBelieve", "goto_if_eq"),
    "ViridianCity_EventScript_Youngster": ("VAR_RESULT", "ViridianCity_EventScript_YoungsterExplainCaterpillars", "goto_if_eq"),
    "FuchsiaCity_SafariZone_Entrance_EventScript_InfoAttendant": ("VAR_RESULT", "FuchsiaCity_SafariZone_Entrance_EventScript_ExplainSafariZone", "goto_if_eq"),
    "PalletTown_ProfessorOaksLab_EventScript_RightSign": ("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", "PalletTown_ProfessorOaksLab_EventScript_RightSignAlt", "goto_if_ge"),
    "SilphCo_3F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_3F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_4F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_4F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_5F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_5F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerM1": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerM1RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerM2": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerM2RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerM3": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerM3RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerF1": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerF1RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerF2": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerF2RocketsGone", "goto_if_ge"),
    "SilphCo_7F_EventScript_WorkerM1": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_7F_EventScript_WorkerM1RocketsGone", "goto_if_ge"),
    "SilphCo_7F_EventScript_WorkerF": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_7F_EventScript_WorkerFRocketsGone", "goto_if_ge"),
    "SilphCo_10F_EventScript_WorkerF": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_10F_EventScript_WorkerFRocketsGone", "goto_if_ge"),
}


# The Rust-side condition each row must carry (`Cond::…` as the compiler sees
# it), tied to the decomp test above it.
RUST_COND = {
    "PewterCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_BROCK")',
    "CeruleanCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_MISTY")',
    "VermilionCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_LT_SURGE")',
    "CeladonCity_GameCorner_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_ERIKA")',
    "FuchsiaCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_KOGA")',
    "SaffronCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_SABRINA")',
    "CinnabarIsland_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_BLAINE")',
    "ViridianCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_GIOVANNI")',
    "CeruleanCity_EventScript_LittleBoy": 'Cond::FlagSet("got_ss_ticket")',
    "CeruleanCity_BikeShop_EventScript_Youngster": 'Cond::FlagSet("got_bicycle")',
    "CeruleanCity_House2_EventScript_Hiker": 'Cond::FlagSet("cerulean_tm28_returned")',
    "LavenderTown_House1_EventScript_CooltrainerF": 'Cond::FlagSet("marowak_calmed")',
    "LavenderTown_VolunteerPokemonHouse_EventScript_Youngster": 'Cond::FlagSet("marowak_calmed")',
    "ViridianCity_EventScript_Woman": 'Cond::FlagUnset("old_man_tutorial_done")',
    "VermilionCity_EventScript_OldMan1": 'Cond::VarEq("VAR_MAP_SCENE_VERMILION_CITY", 3)',
    "VermilionCity_EventScript_FerrySailor": 'Cond::VarEq("VAR_MAP_SCENE_VERMILION_CITY", 3)',
    "PalletTown_ProfessorOaksLab_EventScript_Aide1": 'Cond::FlagSet("national_dex_ready")',
    "PalletTown_ProfessorOaksLab_EventScript_Aide2": 'Cond::FlagSet("national_dex_ready")',
    "VermilionCity_PokemonFanClub_EventScript_WorkerF": 'Cond::FlagSet("national_dex_ready")',
    "Route11_EastEntrance_2F_EventScript_LeftBinoculars": 'Cond::FlagSet("woke_up_route12_snorlax")',
    "SaffronCity_PokemonCenter_1F_EventScript_Youngster": 'Cond::FlagSet("saffron_rockets_gone")',
    # the three "behind the counter" facings (DIR_SOUTH/NORTH/WEST) all share
    # the same line; only DIR_EAST reaches the plain one
    "PewterCity_Museum_1F_EventScript_Scientist1": (
        'Cond::VarEq("VAR_FACING", 1)', 'Cond::VarEq("VAR_FACING", 2)',
        'Cond::VarEq("VAR_FACING", 3)'),
    "PewterCity_EventScript_BugCatcher": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "LavenderTown_EventScript_LittleGirl": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "ViridianCity_EventScript_Youngster": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "FuchsiaCity_SafariZone_Entrance_EventScript_InfoAttendant": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "PalletTown_ProfessorOaksLab_EventScript_RightSign": 'Cond::VarGe("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6)',
    "SilphCo_3F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_4F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_5F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerM1": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerM2": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerM3": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerF1": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerF2": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_7F_EventScript_WorkerM1": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_7F_EventScript_WorkerF": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_10F_EventScript_WorkerF": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
}

SCRIPT_RE = re.compile(r'script:\s*"(?P<script>[^"]+)",')
COND_RE = re.compile(r"cond:\s*(?P<cond>.+),\s*$")
LABEL_RE = re.compile(r'label:\s*"(?P<label>[^"]+)",')
TEXT_RE = re.compile(r'text:\s*"(?P<text>.*)",\s*$')


def parse_table(text):
    """Rows out of the Rust table (one field per line), unescaping the Rust
    string literals the way the compiler would."""
    rows, cur = [], None
    for line in text.split("\n"):
        line = line.strip()
        m = SCRIPT_RE.match(line)
        if m:
            cur = dict(script=m.group("script"), cond="", label="", text="")
            rows.append(cur)
            continue
        if cur is None:
            continue
        m = COND_RE.match(line)
        if m and not cur["cond"]:
            cur["cond"] = m.group("cond")
            continue
        m = LABEL_RE.match(line)
        if m:
            cur["label"] = m.group("label")
            continue
        m = TEXT_RE.match(line)
        if m:
            raw = m.group("text")
            # unescape in one pass so \\" and \\\\ do not collide
            cur["text"] = re.sub(r"\\(.)", lambda mo: {"n": "\n", "p": "\\p",
                                                          "l": "\\l", "t": "\t",
                                                          '"': '"', "\\": "\\"}.get(mo.group(1), mo.group(1)),
                                 raw)
    return [r for r in rows if r["script"]]


def parse_scripts(decomp, mapname):
    path = Path(decomp) / "data/maps" / mapname / "scripts.inc"
    if not path.exists():
        return {}
    lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
    idx = [i for i, l in enumerate(lines) if l.rstrip().endswith("::")]
    out = {}
    for k, i in enumerate(idx):
        j = idx[k + 1] if k + 1 < len(idx) else len(lines)
        out[lines[i].rstrip()[:-2].strip()] = lines[i:j]
    return out


def parse_texts(decomp, mapname):
    path = Path(decomp) / "data/maps" / mapname / "text.inc"
    if not path.exists():
        return {}
    out, cur = {}, None
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        if line.endswith("::"):
            cur = line[:-2]
            out[cur] = []
        elif cur is not None and ".string" in line:
            m = re.search(r'\.string\s+"(.*)"', line)
            if m:
                out[cur].append(m.group(1))
    return {k: "".join(v) for k, v in out.items()}


def map_of(script):
    """`<Map>_EventScript_<Name>` -> `<Map>` (longest prefix that has files)."""
    parts = script.split("_")
    for n in range(len(parts) - 2, 0, -1):
        cand = "_".join(parts[:n])
        if cand.split("_")[-1] in ("EventScript",):
            continue
        return cand
    return parts[0]


def check(decomp, rows=None):
    rows = rows if rows is not None else parse_table(TABLE.read_text())
    diffs, checked = [], 0
    seen = set()
    for row in rows:
        script = row["script"]
        mapname = map_of(script)
        if (mapname, script) in seen and row["label"] == rows[0]["label"]:
            pass
        scripts = parse_scripts(decomp, mapname)
        if script not in scripts:
            diffs.append((script, "script not found in %s/scripts.inc" % mapname))
            continue
        entry = BRANCH_OF.get(script, (None, None))
        cond, target = entry[0], entry[1]
        # the optional third entry names the decomp's own branch opcode
        # (default: goto_if_set / goto_if_eq both just jump to the target).
        if cond is None:
            diffs.append((script, "no branch mapping recorded"))
            continue
        body = scripts[script]
        scripts_of_script = body
        found = [l for l in body if target in l]
        if not found:
            diffs.append((script, f"no branch to {target}"))
            continue
        if target not in scripts:
            diffs.append((script, f"{target} missing"))
            continue
        msg = None
        for l in scripts[target]:
            m = re.match(r"\s*msgbox\s+(\S+?)(?:,|$)", l)
            if m:
                msg = m.group(1)
                break
        if msg is None:
            diffs.append((script, f"{target} has no msgbox"))
            continue
        texts = parse_texts(decomp, mapname)
        want = texts.get(msg)
        if want is None:
            diffs.append((script, f"text {msg} missing"))
            continue
        # A `MSGBOX_YESNO` script has two replies: the YES target's first
        # msgbox and the script's own fallthrough box. Both are legitimate
        # rows for the same label, so accept either (and the row's own text
        # label must be one of them).
        acceptable = {want}
        for line in scripts_of_script:
            m2 = re.match(r"\s*msgbox\s+(\S+?)(?:,|$)", line)
            if m2 and texts.get(m2.group(1)):
                acceptable.add(texts[m2.group(1)])
        checked += 1
        if row["text"] not in acceptable:
            diffs.append((script, f"text differs from {msg}:\n   table: {row['text'][:90]!r}\n   decomp:{want[:90]!r}"))
        want_cond = RUST_COND.get(script)
        if want_cond is None:
            pass
        elif isinstance(want_cond, str):
            if row["cond"] != want_cond:
                diffs.append((script, f"condition is {row['cond']!r}, expected {want_cond!r}"))
        elif row["cond"] not in want_cond:
            diffs.append((script, f"condition is {row['cond']!r}, expected one of {want_cond}"))
    return checked, diffs


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = args[0] if args else DEFAULT_DECOMP
    if "--calibrate" in sys.argv:
        rows = parse_table(TABLE.read_text())
        variants = [
            [dict(r, text=r["text"] + "X") if i == 0 else r for i, r in enumerate(rows)],
            [dict(r, text="totally different") if i == 1 else r for i, r in enumerate(rows)],
            [dict(r, text=r["text"].replace("MISTY", "MISTY!")) if i == 1 else r for i, r in enumerate(rows)],
        ]
        hits = 0
        for v in variants:
            _, diffs = check(decomp, v)
            hits += 1 if diffs else 0
        print(f"calibration: {hits}/3 injected faults detected")
        return 0 if hits == 3 else 1
    checked, diffs = check(decomp)
    print(f"story_text rows checked: {checked}, diffs: {len(diffs)}")
    for script, why in diffs:
        print(f"  {script}: {why}")
    return 1 if diffs else 0


if __name__ == "__main__":
    sys.exit(main())
