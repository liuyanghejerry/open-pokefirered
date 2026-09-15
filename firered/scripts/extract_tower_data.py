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
    `ConvertEasyChatWordsToString(dest, words, 3, 2)` — three words a line, two
    lines. Resolved here so the runtime only sees strings, and written to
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
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEECH_OUT = ROOT / "assets" / "trainer_tower_speech.json"
MUSIC_OUT = ROOT / "assets" / "trainer_tower_music.json"
DEFAULT_DECOMP = "/Users/liuyanghe02/develop/pokefirered"

# `sEasyChatGroups[]` (src/data/easy_chat/easy_chat_groups.h) — the array
# `GetEasyChatWord(groupId, index)` indexes, in include order: the group id in
# a word is its position here.
GROUP_FILES = [
    "pokemon", "trainer", "status", "battle", "greetings", "people", "voices",
    "speech", "endings", "feelings", "conditions", "actions", "lifestyle",
    "hobbies", "time", "misc", "adjectives", "events", "move_1", "move_2",
    "trendy_saying", "pokemon2",
]

EC_GROUP_MOVE_1 = 0x12
EC_GROUP_MOVE_2 = 0x13

WORD_DEF = re.compile(r'^\s*static const u8 (sEasyChatWord_\w+)\[\] = _\("(.*)"\);')
ARRAY_ROW = re.compile(r'^\s*\[(\w+)\]\s*=\s*_\("(.*)"\),')
SPEECH_FLOOR = re.compile(r'^static const struct TrainerTowerFloor (sTrainerTowerFloor_\w+) = \{')
TRAINER_NAME = re.compile(r'^\s*\.name = _\("(.*)"\),')
SPEECH_ROW = re.compile(r'^\s*\.(speechBefore|speechWin|speechLose|speechAfter) = \{([^}]*)\},')
FACILITY_CLASS = re.compile(r'^\s*\.facilityClass = (FACILITY_CLASS_\w+),')
LUT_ROW = re.compile(r'\{\s*(\w+),\s*(\w+)\s*\}')


def parse_headers(decomp: Path):
    """`word id -> text` for the non-move groups, straight off the group
    headers: the `sEasyChatWord_*` table gives each word's text and the group
    array's own order is the EC index order."""
    tables = []
    for name in GROUP_FILES:
        path = decomp / "src" / "data" / "easy_chat" / f"easy_chat_group_{name}.h"
        if not path.exists():
            tables.append([])
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        words = {
            m.group(1): m.group(2)
            for m in (WORD_DEF.match(l) for l in text.split("\n"))
            if m
        }
        order = re.findall(r"\.text = (sEasyChatWord\w+),", text)
        tables.append([words.get(sym, "?") for sym in order])
    return tables


def parse_named_array(text: str, start: str):
    """`[SYMBOL] = _("TEXT")` rows of one array (`gMoveNames`, `gSpeciesNames`)."""
    out = {}
    started = False
    for line in text.split("\n"):
        if start in line:
            started = True
            continue
        if not started:
            continue
        if line.startswith("};"):
            break
        m = ARRAY_ROW.match(line)
        if m:
            out[m.group(1)] = m.group(2)
    return out


def word_text(word: int, groups, moves) -> str:
    """One easy-chat word id as its text (`CopyEasyChatWord`,
    src/easy_chat.c:166-186); 0xFFFF is `EC_WORD_UNDEFINED` and prints nothing."""
    if word == 0xFFFF:
        return ""
    group = word >> 9
    index = word & 0x1FF
    if group in (EC_GROUP_MOVE_1, EC_GROUP_MOVE_2):
        return moves.get(index, "?")
    table = groups[group] if group < len(groups) else []
    return table[index] if index < len(table) else "?"


def parse_words(body: str, moves, consts):
    """`.speechBefore = {EC_WORD_A, EC_MOVE2(THIEF), 0xFFFF, …}` -> the six ids."""
    out = []
    for token in body.split(","):
        token = token.strip()
        if not token:
            continue
        m = re.match(r"EC_MOVE2?\((\w+)\)", token)
        if m:
            out.append(consts.get(m.group(1), 0))
            continue
        if token.startswith("0x"):
            out.append(int(token, 16))
            continue
        out.append(consts.get(token, 0))
    return out


def decode(words, groups, moves):
    """`ConvertEasyChatWordsToString(dest, words, 3, 2)`: two rows of three
    words (`src/easy_chat.c:188-214`)."""
    lines = []
    for row in range(2):
        chunk = words[row * 3 : row * 3 + 3]
        lines.append(" ".join(word_text(w, groups, moves) for w in chunk).strip())
    return "\n".join(lines).strip()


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
        words[m.group(1)] = (groups.get(m.group(2), 0) << 9) | int(m.group(3), 0)
    return words


def speech_table(decomp: Path, consts, groups, moves):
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
            trainer[key] = decode(parse_words(m.group(2), moves, consts), groups, moves)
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


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)

    consts = read_consts(decomp)
    groups = parse_headers(decomp)
    # `gMoveNames[MOVE_X]` -> index by the move's number so an `EC_MOVE(X)` id
    # (which is the move constant) resolves the same way `GetEasyChatWord`
    # does (`gMoveNames[index]`).
    move_ids = {
        m.group(1): int(m.group(2))
        for m in re.finditer(
            r"#define (MOVE_\w+)\s+(\d+)",
            (decomp / "include" / "constants" / "moves.h").read_text(
                encoding="utf-8", errors="replace"
            ),
        )
    }
    move_names = {}
    for m in re.finditer(
        r"\[(MOVE_\w+)\]\s*=\s*_\(\"(.*)\"\)",
        (decomp / "src" / "data" / "text" / "move_names.h").read_text(
            encoding="utf-8", errors="replace"
        ),
    ):
        if m.group(1) in move_ids:
            move_names[move_ids[m.group(1)]] = m.group(2)

    floors = speech_table(decomp, consts, groups, move_names)
    music = music_table(decomp)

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
        for path, text in ((SPEECH_OUT, speech_text), (MUSIC_OUT, music_text)):
            have = path.read_text(encoding="utf-8") if path.exists() else ""
            if have.strip() != text.strip():
                print(f"{path.name} is stale — re-run without --check")
                return 1
        print("trainer tower data is up to date")
        return 0

    SPEECH_OUT.write_text(speech_text + "\n", encoding="utf-8")
    MUSIC_OUT.write_text(music_text + "\n", encoding="utf-8")
    trainers = sum(len(v) for v in floors.values())
    print(
        "wrote %s: %d floor sets, %d trainers; wrote %s: %d classes"
        % (SPEECH_OUT.name, len(floors), trainers, MUSIC_OUT.name, len(music))
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
