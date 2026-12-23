#!/usr/bin/env python3
"""Compile the decomp's flag table (M567) — `include/constants/flags.h` into
`assets/flags.json`.

Every `#define FLAG_*` line is evaluated the way the assembler would (the file
is a chain of `(BASE + 0xNN)` arithmetic over a handful of range constants), so
the port gets a name -> number table plus the ranges the reference cares about:

  * `TEMP_FLAGS_START` .. `TEMP_FLAGS_END` (0x0-0x1F): cleared by every map
    load (`ClearTempFieldEventData`, src/event_data.c:49-56, called from
    src/overworld.c:762/:797) — cut trees, rock-smash rocks and the
    "south edge" obstacle rule ride these (`SetHideObstacleFlag`,
    src/event_object_movement.c:1467-1471);
  * the trainer flags (`TRAINER_FLAGS_START`..`TRAINER_FLAGS_END`) — the
    `FLAG_DEFEATED_*` family is *not* here, it is the object-visibility half;
  * the system flags (`SYS_FLAGS` .. `FLAGS_COUNT - 1`);
  * `SPECIAL_FLAGS_START` .. `SPECIAL_FLAGS_END` (EWRAM, not in the save
    block).

Usage:  python3 scripts/extract_flags.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "flags.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

# The flag header pulls `MAX_TRAINERS_COUNT` (768) in from the opponent table;
# anything else the expressions use is defined inside flags.h itself.
EXTRA_HEADERS = ("include/constants/opponents.h",)

DEFINE = re.compile(r"^\s*#define\s+([A-Za-z_]\w*)\s+(.+?)\s*$")
TOKEN = re.compile(r"\s*(0[xX][0-9a-fA-F]+|\d+|[A-Za-z_]\w*|[-+*/()])")


def evaluate(expr: str, env: dict):
    """A `#define` body: hex/decimal literals, `+ - * /`, parens and names."""
    expr = expr.split("//")[0].strip()
    tokens = []
    pos = 0
    while pos < len(expr):
        m = TOKEN.match(expr, pos)
        if not m:
            raise ValueError("cannot parse %r at %d" % (expr, pos))
        tokens.append(m.group(1))
        pos = m.end()
    if not tokens:
        raise ValueError("empty definition")
    pos = 0

    def factor():
        nonlocal pos
        tok = tokens[pos]
        pos += 1
        if tok == "(":
            value = sum_expr()
            if pos >= len(tokens) or tokens[pos] != ")":
                raise ValueError("unbalanced parens in %r" % expr)
            pos += 1
            return value
        if tok in env:
            return env[tok]
        if tok.lower().startswith("0x"):
            return int(tok, 16)
        if tok.isdigit():
            return int(tok)
        raise ValueError("unknown name %s" % tok)

    def term():
        nonlocal pos
        value = factor()
        while pos < len(tokens) and tokens[pos] in ("*", "/"):
            op = tokens[pos]
            pos += 1
            rhs = factor()
            value = value * rhs if op == "*" else value // rhs
        return value

    def sum_expr():
        nonlocal pos
        value = term()
        while pos < len(tokens) and tokens[pos] in ("+", "-"):
            op = tokens[pos]
            pos += 1
            value = value + term() if op == "+" else value - term()
        return value

    value = sum_expr()
    if pos != len(tokens):
        raise ValueError("trailing tokens in %r" % expr)
    return int(value)


def new_game_flags(decomp: Path):
    """`EventScript_ResetAllMapFlags` (`data/event_scripts.s:1012-1062`, run by
    `src/new_game.c:149`): the "not yet" flags a fresh save starts with — every
    `FLAG_HIDE_*` that is set until its scene clears it."""
    path = decomp / "data" / "event_scripts.s"
    if not path.exists():
        return []
    out = []
    inside = False
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        if re.match(r"\s*EventScript_ResetAllMapFlags::", line):
            inside = True
            continue
        if not inside:
            continue
        m = re.match(r"\s*setflag\s+(\w+)", line)
        if m:
            out.append(m.group(1))
        elif re.match(r"\s*(end|\.include)\b", line):
            break
    return out


def defines(path: Path):
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        m = DEFINE.match(line)
        if m:
            yield m.group(1), m.group(2)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)

    env: dict = {}
    for rel in EXTRA_HEADERS:
        path = decomp / rel
        if not path.exists():
            continue
        for name, body in defines(path):
            try:
                env[name] = evaluate(body, env)
            except Exception:
                continue

    flags: dict = {}
    for name, body in defines(decomp / "include" / "constants" / "flags.h"):
        try:
            value = evaluate(body, env)
        except Exception as e:  # a name we do not carry: skip, and say so
            print("skipped %s: %s" % (name, e), file=sys.stderr)
            continue
        env.setdefault(name, value)
        # The range markers (`TEMP_FLAGS_START`, `FLAG_HIDDEN_ITEMS_START`, …)
        # are not flags themselves.
        if name.startswith("FLAG_") and not re.search(r"_(START|END)$", name):
            flags[name] = value

    def span(start: str, end: str):
        if start in env and end in env:
            return [env[start], env[end]]
        return None

    data = {
        "source": "pret/pokefirered include/constants/flags.h",
        "count": len(flags),
        "ranges": {
            "temp": span("TEMP_FLAGS_START", "TEMP_FLAGS_END"),
            "trainer": span("TRAINER_FLAGS_START", "TRAINER_FLAGS_END"),
            "sys": [env.get("SYS_FLAGS"), (env.get("FLAGS_COUNT") or 0) - 1],
            "special": span("SPECIAL_FLAGS_START", "SPECIAL_FLAGS_END"),
        },
        # The flags a new game starts with (the decomp's own "not yet" list).
        "new_game_set": [f for f in new_game_flags(decomp) if f in flags],
        # `ClearTempFieldEventData` clears these with the temp block.
        "temp_cleared": [
            "FLAG_SYS_WHITE_FLUTE_ACTIVE",
            "FLAG_SYS_BLACK_FLUTE_ACTIVE",
            "FLAG_SYS_USE_STRENGTH",
            "FLAG_SYS_SPECIAL_WILD_BATTLE",
            "FLAG_SYS_INFORMED_OF_LOCAL_WIRELESS_PLAYER",
        ],
        "flags": {k: flags[k] for k in sorted(flags)},
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("flag table is stale — re-run without --check")
            return 1
        print("flag table is up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    temp = data["ranges"]["temp"]
    print(
        "wrote %s: %d flags (TEMP 0x%02X-0x%02X, %d temp-cleared)"
        % (OUT.name, len(flags), temp[0], temp[1], len(data["temp_cleared"]))
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
