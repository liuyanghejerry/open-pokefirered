#!/usr/bin/env python3
"""Decode the Trainer Tower's floor data the port needs beyond the teams (M579).

Two lookup tables, both read straight off the decomp:

  * **The trainers' easy-chat speeches.** Every floor trainer in
    `src/trainer_tower_sets.c` carries four six-word speeches — `.speechBefore`
    (the intro), `.speechWin` (what they say when the player loses),
    `.speechLose` (when the player wins) and `.speechAfter` (talked to again).
    The words are easy-chat ids (`EC_WORD_X = (EC_GROUP_* << 9) | index`,
    `EC_MOVE(X)` / `EC_MOVE2(X)` for the move groups);
    `BufferTowerOpponentSpeech` (src/trainer_tower.c:626-663) prints them with
    the original word dictionary, a 196-pixel width check and a scrolling
    third line for wider phrases. The resulting field strings are written to
    `assets/trainer_tower_speech.json` keyed the way
    `assets/trainer_tower.json` keys its floor sets.

  * **The encounter music.** `PlayTrainerTowerEncounterMusic` (:958-980) walks
    the queried facility class through `gFacilityClassToTrainerClass`
    (src/data/pokemon/trainer_class_lookups.h:160) into
    `sTrainerEncounterMusicLUT` (src/trainer_tower.c:204-311), then through
    `sTrainerTowerEncounterMusic` (:386-401) to an actual `MUS_ENCOUNTER_*`.
    The port plays the step's own track (the decomp's chain is a 1:1 map), so
    the whole chain is pre-resolved into `assets/trainer_tower_music.json`:
    facility class name -> `MUS_*`.

Usage:  python3 scripts/extract_tower_data.py [decomp] [--check]
"""
import os
import json
import re
import struct
import sys
from pathlib import Path

from field_text_snapshot import decode_field_text

ROOT = Path(__file__).resolve().parent.parent
TOWER_OUT = ROOT / "assets" / "trainer_tower.json"
SPEECH_OUT = ROOT / "assets" / "trainer_tower_speech.json"
MUSIC_OUT = ROOT / "assets" / "trainer_tower_music.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

SPEECH_FLOOR = re.compile(r'^static const struct TrainerTowerFloor (sTrainerTowerFloor_\w+) = \{')
TRAINER_NAME = re.compile(r'^\s*\.name = _\("(.*)"\),')
SPEECH_ROW = re.compile(r'^\s*\.(speechBefore|speechWin|speechLose|speechAfter) = \{([^}]*)\},')
LUT_ROW = re.compile(r'\{\s*(\w+),\s*(\w+)\s*\}')


def parse_words(body, moves, consts):
    words = []
    for token in (token.strip() for token in body.split(",") if token.strip()):
        move = re.fullmatch(r"EC_MOVE(2?)\((\w+)\)", token)
        if move:
            group = 0x13 if move[1] else 0x12
            word = group << 9 | moves["MOVE_" + move[2]]
        elif token.startswith("0x"):
            word = int(token, 16)
        else:
            word = consts[token]
        words.append(word)
    assert len(words) == 6, body
    return words


def decode(words, dictionary, widths):
    """Format the six native words as TT_ConvertEasyChatMessageToString does."""
    def rows(columns):
        lines = []
        for start in range(0, 6, columns):
            row = bytearray()
            for i, word in enumerate(words[start:start + columns]):
                if word == 0xFFFF:
                    continue
                row.extend(dictionary[word])
                if i < columns - 1:
                    row.append(0)
            lines.append(row)
        return lines

    lines = rows(3)
    # These English facility speeches use single-byte glyphs in FONT_NORMAL.
    assert all(byte < 0xF7 for line in lines for byte in line)
    if max(sum(widths[byte] for byte in line) for line in lines) > 196:
        lines = rows(2)
    display = [decode_field_text([*line, 0xFF]).replace("’", "'") for line in lines]
    if len(display) == 3:
        return display[0] + "\n" + display[1] + r"\l" + display[2]
    return "\n".join(display)


def read_consts(decomp: Path):
    """`EC_WORD_*` / `EC_GROUP_*` ids from the easy-chat header."""
    src = (decomp / "include" / "constants" / "easy_chat.h").read_text(
        encoding="utf-8", errors="replace"
    )
    groups = {
        m.group(1): int(m.group(2), 0)
        for m in re.finditer(r"#define (EC_GROUP_\w+)\s+(0x[0-9A-Fa-f]+|\d+)", src)
    }
    words = {}
    for m in re.finditer(
        r"#define (EC_WORD_\w+)\s+\(?(EC_GROUP_\w+) << 9\) \| (0x[0-9A-Fa-f]+|\d+)", src
    ):
        words[m.group(1)] = (groups[m.group(2)] << 9) | int(m.group(3), 0)
    words["EC_WORD_UNDEFINED"] = 0xFFFF
    return words


def speech_table(decomp: Path, consts, moves):
    native = ROOT / "assets/easy_chat_native"
    encoded = (native / "words.bin").read_bytes()
    dictionary = {word: encoded[offset:offset + length - 1] for word, length, offset
                  in struct.iter_unpack("<HHI", (native / "index.bin").read_bytes())}
    widths = (ROOT / "assets/font/latin_widths.bin").read_bytes()
    src = (decomp / "src" / "trainer_tower_sets.c").read_text(encoding="utf-8", errors="replace")
    floors = {}
    current = None
    trainer = None
    for line in src.split("\n"):
        m = SPEECH_FLOOR.match(line)
        if m:
            current = m.group(1).replace("sTrainerTowerFloor_", "")
            floors[current] = []
            continue
        if current is None:
            continue
        m = TRAINER_NAME.match(line)
        if m:
            trainer = {"name": m.group(1)}
            floors[current].append(trainer)
            continue
        m = SPEECH_ROW.match(line)
        if m and trainer is not None:
            key = {
                "speechBefore": "before",
                "speechWin": "win",
                "speechLose": "lose",
                "speechAfter": "after",
            }[m.group(1)]
            trainer[key] = decode(parse_words(m.group(2), moves, consts), dictionary, widths)
        if line.startswith("};"):
            current = None
            trainer = None
    return floors


def music_table(decomp: Path):
    """facility class -> `MUS_*`, the whole `PlayTrainerTowerEncounterMusic`
    chain resolved (`FACILITY_CLASS_* -> TRAINER_CLASS_* -> music enum ->
    MUS_*`)."""
    lookup = (decomp / "src" / "data" / "pokemon" / "trainer_class_lookups.h").read_text(
        encoding="utf-8", errors="replace"
    )
    facility_to_class = {}
    for m in re.finditer(
        r"\[(FACILITY_CLASS_\w+)\]\s*=\s*(TRAINER_CLASS_\w+)", lookup
    ):
        facility_to_class[m.group(1)] = m.group(2)

    tower = (decomp / "src" / "trainer_tower.c").read_text(encoding="utf-8", errors="replace")
    music_enum = {
        m.group(1): int(m.group(2))
        for m in re.finditer(
            r"#define (TRAINER_ENCOUNTER_MUSIC_\w+)\s+(\d+)",
            (decomp / "include" / "constants" / "trainers.h").read_text(
                encoding="utf-8", errors="replace"
            ),
        )
    }
    # `sTrainerTowerEncounterMusic[music enum] = MUS_*`
    step = tower.split("sTrainerTowerEncounterMusic[] = {", 1)[1].split("};", 1)[0]
    enum_to_mus = {}
    for m in re.finditer(r"\[(TRAINER_ENCOUNTER_MUSIC_\w+)\]\s*=\s*(MUS_\w+)", step):
        enum_to_mus[m.group(1)] = m.group(2)

    # `sTrainerEncounterMusicLUT[] = { {FACILITY_CLASS_X, TRAINER_ENCOUNTER_MUSIC_Y}, … }`
    # The rows are *named* after facility classes, but the lookup compares them
    # against `gFacilityClassToTrainerClass[facilityClass]` — a trainer class.
    # The two enums are separate, their numbers are what line up.
    lut_body = tower.split("sTrainerEncounterMusicLUT[105] = {", 1)[1].split("};", 1)[0]
    constants = {}
    for m in re.finditer(
        r"#define ((?:FACILITY_CLASS|TRAINER_CLASS|TRAINER_ENCOUNTER_MUSIC)_\w+)\s+([0-9x]+)",
        (decomp / "include" / "constants" / "trainers.h").read_text(
            encoding="utf-8", errors="replace"
        ),
    ):
        constants[m.group(1)] = int(m.group(2), 0)
    lut = {}
    for m in LUT_ROW.finditer(lut_body):
        lut[constants.get(m.group(1), -1)] = m.group(2)

    out = {}
    for facility, trainer_class in facility_to_class.items():
        row = lut.get(constants.get(trainer_class, -2))
        if row is None:
            continue
        mus = enum_to_mus.get(row)
        if mus:
            out[facility] = mus
    return out


def tower_sets_table(decomp: Path) -> dict:
    """Floor sets and challenge mode schedules (`assets/trainer_tower.json`)."""
    hdr = (decomp / "include" / "constants" / "trainer_tower.h").read_text(
        encoding="utf-8", errors="replace"
    )
    consts = {
        m.group(1): int(m.group(2), 0)
        for m in re.finditer(r"#define (\w+)\s+(0x[0-9A-Fa-f]+|\d+)", hdr)
    }
    src = (decomp / "src" / "trainer_tower_sets.c").read_text(
        encoding="utf-8", errors="replace"
    )
    floors = {}
    for fm in re.finditer(
        r"static const struct TrainerTowerFloor sTrainerTowerFloor_(\w+)\s*=\s*\{(.*?)\n\};",
        src,
        re.S,
    ):
        fname, fbody = fm.group(1), fm.group(2)
        fidx_raw = re.search(r"\.floorIdx\s*=\s*(\w+)", fbody).group(1)
        floor_idx = int(fidx_raw) if fidx_raw.isdigit() else consts[fidx_raw]
        challenge = re.search(r"\.challengeType\s*=\s*CHALLENGE_TYPE_(\w+)", fbody).group(1)
        prize = re.search(r"\.prize\s*=\s*TTPRIZE_(\w+)", fbody).group(1)
        trainers = []
        for tm in re.finditer(
            r'\.name\s*=\s*_\("([^"]+)"\),\s*\.facilityClass\s*=\s*FACILITY_CLASS_(\w+,?).*?\.mons\s*=\s*\{(.*?)\n\s{2,4}\}\s*\n\s{1,3}\}',
            fbody,
            re.S,
        ):
            tname, fclass, mbody = tm.group(1), tm.group(2), tm.group(3)
            mons = []
            for mm in re.finditer(r"\{([^{}]+(?:\{[^{}]*\}[^{}]*)*)\}", mbody):
                mb = mm.group(1)
                if "DUMMY_TOWER_MON" in mb or ".species" not in mb:
                    continue
                sp = re.search(r"\.species\s*=\s*SPECIES_(\w+)", mb).group(1)
                item = re.search(r"\.heldItem\s*=\s*ITEM_(\w+)", mb).group(1)
                mvs = [
                    mv
                    for x in re.search(r"\.moves\s*=\s*\{([^}]*)\}", mb).group(1).split(",")
                    if x.strip()
                    for mv in (x.strip().removeprefix("MOVE_"),)
                    if mv != "NONE"
                ]
                evs = [
                    int(re.search(rf"\.{stat}EV\s*=\s*(\d+)", mb).group(1))
                    for stat in ("hp", "attack", "defense", "speed", "spAttack", "spDefense")
                ]
                ivs = [
                    int(re.search(rf"\.{stat}IV\s*=\s*(\d+)", mb).group(1))
                    for stat in ("hp", "attack", "defense", "speed", "spAttack", "spDefense")
                ]
                ab = int(re.search(r"\.abilityNum\s*=\s*(\d+)", mb).group(1))
                nick = re.search(r'\.nickname\s*=\s*_\("([^"]*)"\)', mb).group(1)
                fr = int(re.search(r"\.friendship\s*=\s*(\d+)", mb).group(1))
                mons.append({
                    "species": sp,
                    "held_item": item,
                    "moves": mvs,
                    "evs": evs,
                    "ivs": ivs,
                    "ability_num": ab,
                    "nickname": nick,
                    "friendship": fr,
                })
            trainers.append({"name": tname, "class": fclass, "mons": mons})
        floors[fname] = {
            "floor_idx": floor_idx,
            "challenge": challenge,
            "prize": prize,
            "trainers": trainers,
        }

    modes = {}
    gbody = src.split("gTrainerTowerFloors", 1)[1]
    for mm in re.finditer(r"\[CHALLENGE_TYPE_(\w+)\]\s*=\s*\{([^}]*)\}", gbody):
        modes[mm.group(1)] = re.findall(r"&sTrainerTowerFloor_(\w+)", mm.group(2))
    return {"floors": floors, "modes": modes}


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)

    consts = read_consts(decomp)
    move_ids = {
        m.group(1): int(m.group(2))
        for m in re.finditer(
            r"#define (MOVE_\w+)\s+(\d+)",
            (decomp / "include" / "constants" / "moves.h").read_text(
                encoding="utf-8", errors="replace"
            ),
        )
    }
    tower_sets = tower_sets_table(decomp)
    floors = speech_table(decomp, consts, move_ids)
    music = music_table(decomp)

    tower_text = json.dumps(tower_sets, separators=(",", ":"), ensure_ascii=True)
    speech = {
        "source": "pret/pokefirered src/trainer_tower_sets.c easy-chat speeches",
        "floors": floors,
    }
    speech_text = json.dumps(speech, indent=1, ensure_ascii=False, sort_keys=True)
    music_data = {
        "source": "pret/pokefirered src/trainer_tower.c encounter music chain",
        "classes": music,
    }
    music_text = json.dumps(music_data, indent=1, ensure_ascii=False, sort_keys=True)

    if "--check" in sys.argv:
        for path, text in ((TOWER_OUT, tower_text), (SPEECH_OUT, speech_text), (MUSIC_OUT, music_text)):
            have = path.read_text(encoding="utf-8") if path.exists() else ""
            if have.strip() != text.strip():
                print(f"{path.name} is stale — re-run without --check")
                return 1
        print("trainer tower data is up to date")
        return 0

    TOWER_OUT.write_text(tower_text + "\n", encoding="utf-8")
    SPEECH_OUT.write_text(speech_text + "\n", encoding="utf-8")
    MUSIC_OUT.write_text(music_text + "\n", encoding="utf-8")
    trainers = sum(len(v) for v in floors.values())
    print(
        "wrote %s, %s: %d floor sets, %d trainers; wrote %s: %d classes"
        % (TOWER_OUT.name, SPEECH_OUT.name, len(floors), trainers, MUSIC_OUT.name, len(music))
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
