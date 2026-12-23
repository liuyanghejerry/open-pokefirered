#!/usr/bin/env python3
"""Compile the decomp's in-game trades (M576) into `assets/ingame_trades.json`.

`GetInGameTradeSpeciesInfo` / `CreateInGameTradePokemon` / `DoInGameTradeScene`
(`src/trade_scene.c`) all index `sInGameTrades` (`src/data/ingame_trades.h`)
with the id the scripts put in `VAR_0x8004` (`INGAME_TRADE_*`,
`include/constants/trade.h`). Each entry carries both sides of the exchange:
the species the NPC asks for, and the mon handed over (species, nickname,
IVs, ability slot, OT name/id/gender, held item, contest conditions, sheen,
personality). The file has one `#if defined(FIRERED) / #elif defined(LEAFGREEN)`
block per entry — the port is FireRed, so the first branch wins.

Usage:  python3 scripts/extract_ingame_trades.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "ingame_trades.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

ENTRY = re.compile(r"\[(INGAME_TRADE_\w+)\]\s*=\s*\{(.*?)\n    \}", re.S)
FIELD = re.compile(r"\.(\w+)\s*=\s*([^,\n]+)")
IVS = re.compile(r"\.ivs\s*=\s*\{([^}]*)\}")
COND = re.compile(r"\.conditions\s*=\s*\{([^}]*)\}")


def firered_branch(body: str) -> str:
    """The FireRed half of an entry: `#if defined(FIRERED)` keeps its lines,
    `#elif`/`#else` (LeafGreen) drop theirs. Some entries guard the whole
    struct, others just `requestedSpecies`."""
    out: list[str] = []
    skip = False
    for line in body.split("\n"):
        s = line.strip()
        if s.startswith("#if"):
            skip = "FIRERED" not in s
            continue
        if s.startswith(("#elif", "#else")):
            skip = True
            continue
        if s.startswith("#endif"):
            skip = False
            continue
        if not skip:
            out.append(line)
    return "\n".join(out)


def mail_word_ids(src: str, easy_chat: str, species: str) -> dict[str, list[int]]:
    """Keep the C macros' identities, including cross-group duplicate words."""
    groups = {name: int(value, 0) for name, value in re.findall(
        r"^#define\s+(EC_GROUP_\w+)\s+(0x[\da-fA-F]+|\d+)\s*$", easy_chat, re.M)}
    species_ids = {name: int(value, 0) for name, value in re.findall(
        r"^#define\s+(SPECIES_\w+)\s+(0x[\da-fA-F]+|\d+)\s*$", species, re.M)}
    words = {name: (groups[group] << 9) | int(value, 0)
             for name, group, value in re.findall(
                 r"^#define\s+(EC_WORD_\w+)\s+\((EC_GROUP_\w+)\s*<<\s*9\)\s*\|\s*(0x[\da-fA-F]+|\d+)\s*$",
                 easy_chat, re.M)}
    table = re.search(r"sInGameTradeMailMessages\[\]\[10\]\s*=\s*\{(.*?)\n\};", src, re.S)
    if table is None:
        raise ValueError("missing original in-game trade mail table")
    result = {}
    for index, row in enumerate(re.findall(r"\{([^{}]*)\}", table.group(1), re.S)):
        tokens = [token.strip() for token in row.split(",") if token.strip()]
        if not 9 <= len(tokens) <= 10:
            raise ValueError("trade mail must supply nine words")
        ids = []
        for token in tokens[:9]:
            pokemon = re.fullmatch(r"EC_POKEMON(2?)\((\w+)\)", token)
            if pokemon:
                group = "EC_GROUP_POKEMON_2" if pokemon[1] else "EC_GROUP_POKEMON"
                ids.append((groups[group] << 9) | species_ids["SPECIES_" + pokemon[2]])
            elif token in words:
                ids.append(words[token])
            else:
                raise ValueError("unsupported trade mail word: " + token)
        result[str(index)] = ids
    if not result:
        raise ValueError("empty original in-game trade mail table")
    return result


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    src = (decomp / "src" / "data" / "ingame_trades.h").read_text()

    consts = {}
    for line in (decomp / "include" / "constants" / "trade.h").read_text().split("\n"):
        m = re.match(r"#define\s+(INGAME_TRADE_\w+)\s+(\d+)", line)
        if m:
            consts[m.group(1)] = int(m.group(2))

    trades = {}
    for symbol, body in ENTRY.findall(src):
        if symbol not in consts:
            continue
        part = firered_branch(body)
        fields = dict(FIELD.findall(part))
        ivs = [int(v) for v in IVS.search(part).group(1).replace(" ", "").split(",")]
        conditions = [int(v) for v in COND.search(part).group(1).replace(" ", "").split(",")]

        def text(key: str) -> str:
            raw = fields.get(key, '""').strip()
            m = re.search(r'_\(\s*"((?:[^"\\]|\\.)*)"\s*\)', raw)
            return m.group(1) if m else raw.strip('"')

        def number(key: str, default: int = 0) -> int:
            raw = fields.get(key, "").strip()
            try:
                return int(raw, 0)
            except ValueError:
                return default

        trades[str(consts[symbol])] = {
            "name": symbol,
            "nickname": text("nickname"),
            "species": fields.get("species", "").strip().replace("SPECIES_", ""),
            "ivs": ivs,
            "ability_num": number("abilityNum"),
            "ot_id": number("otId"),
            "conditions": conditions,
            "personality": number("personality"),
            "held_item": fields.get("heldItem", "").strip().replace("ITEM_", ""),
            "mail_num": number("mailNum", 255),
            "ot_name": text("otName"),
            "ot_gender": fields.get("otGender", "").strip() or "MALE",
            "sheen": number("sheen"),
            "requested_species": fields.get("requestedSpecies", "")
            .strip()
            .replace("SPECIES_", ""),
        }

    data = {
        "source": "pret/pokefirered src/data/ingame_trades.h (FireRed branch) "
        "+ include/constants/{trade,easy_chat,species}.h",
        "count": len(trades),
        "mail_word_ids": mail_word_ids(src,
            (decomp / "include/constants/easy_chat.h").read_text(),
            (decomp / "include/constants/species.h").read_text()),
        "trades": {k: trades[k] for k in sorted(trades, key=int)},
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("in-game trade table is stale — re-run without --check")
            return 1
        print("in-game trade table is up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    print("wrote %s: %d trades" % (OUT.name, len(trades)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
