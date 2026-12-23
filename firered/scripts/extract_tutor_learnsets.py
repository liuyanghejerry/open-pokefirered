#!/usr/bin/env python3
"""Compile the decomp's move-tutor table (M576) into
`assets/tutor_learnsets.json`.

`ChooseMonForMoveTutor` (`src/party_menu.c:5793-5812`) reads the tutor id the
script put in `VAR_0x8005` and asks two things of it: which move it teaches
(`GetTutorMove`, :1892-1905) and whether the picked mon may learn it
(`CanLearnTutorMove`, :1907-1930). Both come out of
`src/data/pokemon/tutor_learnsets.h`: `sTutorMoves[TUTOR_MOVE_COUNT]`
(index -> move, `TUTOR_MOVE_*` in `include/constants/party_menu.h`) and
`sTutorLearnsets[]` (species -> `1 << TUTOR_MOVE_*` bitmask). The three
starter-only tutors (FRENZY_PLANT / BLAST_BURN / HYDRO_CANNON, ids 15-17) are
*not* in the table — `CanLearnTutorMove` hard-codes VENUSAUR / CHARIZARD /
BLASTOISE for them, so they are added here.

Usage:  python3 scripts/extract_tutor_learnsets.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "tutor_learnsets.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

CONST = re.compile(r"#define\s+(TUTOR_MOVE_\w+)\s+(\d+)")
MOVES = re.compile(r"\[(TUTOR_MOVE_\w+)\]\s*=\s*(MOVE_\w+)")
LEARNSET = re.compile(r"\[(SPECIES_\w+)\]\s*=\s*([^,]+?)(?=,\s*\n\s*(?:\[|};))", re.S)
TUTOR = re.compile(r"TUTOR\((MOVE_\w+)\)")

STARTERS = {"VENUSAUR": 15, "CHARIZARD": 16, "BLASTOISE": 17}


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    consts = {}
    for line in (decomp / "include" / "constants" / "party_menu.h").read_text().split("\n"):
        m = CONST.search(line)
        if m:
            consts[m.group(1)] = int(m.group(2))
    count = consts["TUTOR_MOVE_COUNT"]

    src = (decomp / "src" / "data" / "pokemon" / "tutor_learnsets.h").read_text()
    moves: dict[int, str] = {}
    for tutor, move in MOVES.findall(src):
        moves[consts[tutor]] = move.replace("MOVE_", "")
    # `GetTutorMove`'s three starter cases (party_menu.c:1892-1905).
    moves[consts["TUTOR_MOVE_FRENZY_PLANT"]] = "FRENZY_PLANT"
    moves[consts["TUTOR_MOVE_BLAST_BURN"]] = "BLAST_BURN"
    moves[consts["TUTOR_MOVE_HYDRO_CANNON"]] = "HYDRO_CANNON"
    by_move = {v: k for k, v in moves.items()}

    learnsets: dict[str, int] = {}
    for species, body in LEARNSET.findall(src):
        mask = 0
        for move in TUTOR.findall(body):
            mask |= 1 << by_move[move.replace("MOVE_", "")]
        learnsets[species.replace("SPECIES_", "")] = mask
    for species, tutor in STARTERS.items():
        learnsets[species] = learnsets.get(species, 0) | (1 << tutor)

    data = {
        "source": "pret/pokefirered src/data/pokemon/tutor_learnsets.h "
        "+ include/constants/party_menu.h",
        "tutor_move_count": count,
        "starter_tutors": STARTERS,
        "moves": {str(k): moves[k] for k in sorted(moves)},
        "learnsets": {k: learnsets[k] for k in sorted(learnsets)},
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("tutor learnsets are stale — re-run without --check")
            return 1
        print("tutor learnsets are up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    print(
        "wrote %s: %d moves, %d species learnsets"
        % (OUT.name, len(moves), len(learnsets))
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
