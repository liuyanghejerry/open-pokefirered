#!/usr/bin/env python3
"""Compile the decomp's game-stat table (M574) — `include/constants/game_stat.h`
into `assets/game_stats.json`.

`incrementgamestat` / `getgamestat` index `gSaveBlock2Ptr->gameStats` by the
number this header defines (`GetGameStat`/`SetGameStat`, `src/game_stat.c`), so
the port needs the same ids to answer the scripts by name.

Usage:  python3 scripts/extract_game_stats.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "game_stats.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

DEFINE = re.compile(r"^\s*#define\s+(GAME_STAT_\w+)\s+(\d+)\s*$")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    path = decomp / "include" / "constants" / "game_stat.h"
    if not path.exists():
        print("missing %s" % path, file=sys.stderr)
        return 1

    stats: dict = {}
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        m = DEFINE.match(line)
        if m:
            stats[int(m.group(2))] = m.group(1)
    if not stats:
        print("no GAME_STAT_* defines found", file=sys.stderr)
        return 1

    ids = sorted(stats)
    data = {
        "source": "pret/pokefirered include/constants/game_stat.h",
        "count": len(ids),
        "names": [stats[i] for i in ids],
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("game-stat table is stale — re-run without --check")
            return 1
        print("game-stat table is up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    print("wrote %s: %d GAME_STAT_* counters" % (OUT.name, len(ids)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
