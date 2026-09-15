#!/usr/bin/env python3
"""Compile the decomp's object scripts into a statement table (M565).

`data/maps/*/scripts.inc` (plus the shared `data/scripts/*.inc`) hold the
scripts behind every map object: a `Label::` line and a list of asm-macro
calls (`msgbox`, `applymovement`, `goto_if_set`, …). This pass

  * splits every label into statements — the command plus its comma-separated
    argument tokens, references (labels, `VAR_*`, `FLAG_*`, text labels) left
    as written,
  * resolves each object event's script label (the decomp's `map.json`),
  * walks the `call` / `goto` / `goto_if_*` / `call_if_*` closure and marks it
    `runnable` only when **every** command in that closure is in the port's
    supported set — a half-executed scene is worse than the hand-written line
    the port already shows, so anything else falls back wholesale.

The supported set is the port's runtime surface (see `RUN_*` in
`crates/firered-data/src/object_scripts.rs`); `goto_if_questlog` is in it as a
**never-taken** branch: this is the FireRed ROM, which has no Quest Log, so the
macro's `specialvar` guard is always false (`src/quest_log.c` is GBA-Sapphire
only) — the port treats the branch as not taken, same as the ROM.

Usage:  python3 scripts/extract_object_scripts.py [decomp] [--check]
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "scripts"
INDEX = OUT / "objects.json"
DEFAULT_DECOMP = "/Users/liuyanghe02/develop/pokefirered"

# The commands the runtime implements. Anything else makes a script fall back.
SUPPORTED = frozenset(
    """
    lock lockall faceplayer release releaseall
    msgbox message waitmessage closemessage normalmsg signmsg textcolor
    end return call goto
    goto_if_eq goto_if_ne goto_if_set goto_if_unset goto_if_ge goto_if_le
    goto_if_questlog
    call_if_eq call_if_ne call_if_set call_if_unset call_if_ge call_if_le
    setvar addvar subvar copyvar setorcopyvar
    setflag clearflag checkflag
    applymovement waitmovement
    delay delayvar
    playse waitse playfanfare waitfanfare playmoncry waitmoncry playbgm
    special specialvar
    giveitem giveitem_msg finditem checkitemspace
    trainerbattle_single trainerbattle_double trainerbattle_no_intro
    trainerbattle_rematch trainerbattle_rematch_double
    waitstate fadeout fadescreen
    random
    """.split()
)

# `special` / `specialvar` only count for the ones the port implements (the
# rest would have to be faked, and a faked special is worse than the
# hand-written line the object shows today).
SPECIALS = frozenset(
    """
    Script_FacePlayer
    Script_ClearHeldMovement
    QuestLog_CutRecording
    ShouldTryRematchBattle
    SetFlavorTextFlagFromSpecialVars
    """.split()
)

# Macro invocations that are *not* commands: `msgbox` shorthands the maps
# define for themselves are expanded by `macros()` below.
MACRO_ARG_SPLIT = re.compile(r",\s*")


def split_args(rest: str):
    """`A, B, C` -> ['A', 'B', 'C'] (tokens only; none of the macros embed
    commas inside quotes)."""
    rest = rest.strip()
    if not rest:
        return []
    return [a.strip() for a in MACRO_ARG_SPLIT.split(rest) if a.strip()]


def macros(path: Path):
    out = {}
    lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"\s*\.macro\s+(\w+)", line)
        if not m:
            continue
        body = []
        for l in lines[i + 1:]:
            if re.match(r"\s*\.endm", l):
                break
            s = l.strip()
            if s and not s.startswith("@"):
                body.append(s)
        out[m.group(1)] = body
    return out


def statements(path: Path):
    """`Label::` -> [[cmd, [args]], …], map-local macros inlined."""
    out = {}
    local = macros(path)
    lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
    cur = None
    for line in lines:
        s = line.strip()
        if not s or s.startswith("@") or s.startswith("."):
            continue
        if line[:1].strip() and s.endswith("::"):
            cur = s[:-2]
            out[cur] = []
            continue
        if cur is None:
            continue
        # Inline comments ride the same line as the statement
        # (`call Foo  @ Player only has starter`): drop them before splitting.
        if " @" in s:
            s = s.split(" @", 1)[0].rstrip()
            if not s:
                continue
        if s in local:
            for sub in local[s]:
                parts = sub.split(None, 1)
                out[cur].append([parts[0], split_args(parts[1] if len(parts) > 1 else "")])
            continue
        parts = s.split(None, 1)
        if not parts:
            continue
        out[cur].append([parts[0], split_args(parts[1] if len(parts) > 1 else "")])
    return out


def control_targets(cmd: str, args):
    """The labels a statement can jump to."""
    if cmd in ("call", "goto"):
        return args[:1]
    if cmd.startswith(("goto_if_", "call_if_")):
        return args[-1:]
    return []


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)

    # Every script label of every map and shared file, last one wins (the
    # decomp has no duplicates across these files).
    scripts: dict[str, list] = {}
    for path in sorted((decomp / "data" / "maps").glob("*/scripts.inc")):
        scripts.update(statements(path))
    for path in sorted((decomp / "data" / "scripts").glob("*.inc")):
        scripts.update(statements(path))
    # `data/event_scripts.s` holds the shared fragments the maps `call`
    # (`EventScript_ReleaseEnd`, the message-box helpers, …).
    shared = decomp / "data" / "event_scripts.s"
    if shared.exists():
        scripts.update(statements(shared))

    # Object event scripts (the decomp's own map.json).
    objects = []
    for path in sorted((decomp / "data" / "maps").glob("*/map.json")):
        data = json.loads(path.read_text(encoding="utf-8", errors="replace"))
        for o in data.get("object_events", []):
            label = o.get("script") or ""
            if label and label not in ("0", "0x0"):
                objects.append(label)

    # M566: a control target that is **not** in the table would be silently
    # dropped by the runtime, i.e. a half-executed scene. Count those scripts
    # out here, at extraction time.
    missing_targets: dict[str, set] = {}

    def closed(label: str, seen: set, missing: set):
        """The labels reachable from `label` through the control flow; any
        target the table does not carry lands in `missing`."""
        if label in seen:
            return seen
        seen.add(label)
        for cmd, cargs in scripts.get(label, []):
            for target in control_targets(cmd, cargs):
                if target in scripts:
                    closed(target, seen, missing)
                elif target:
                    missing.add(target)
        return seen

    kept = {}
    runnable = 0
    for label in sorted(set(objects)):
        if label not in scripts:
            continue
        missing: set = set()
        reach = closed(label, set(), missing)
        if missing:
            missing_targets[label] = missing
        ok = not missing
        for r in reach:
            for cmd, cargs in scripts[r]:
                if cmd not in SUPPORTED:
                    ok = False
                    break
                if cmd in ("special", "specialvar") and (not cargs or cargs[-1] not in SPECIALS):
                    ok = False
                    break
            if not ok:
                break
        stmts = {r: scripts[r] for r in reach}
        kept[label] = {"runnable": ok, "stmts": stmts}
        if ok:
            runnable += 1

    data = {
        "source": "pret/pokefirered data/maps/*/scripts.inc + data/scripts/*.inc",
        "out_of_table_calls": {k: sorted(v) for k, v in sorted(missing_targets.items())},
        "supported": sorted(SUPPORTED),
        "objects": len(set(objects)),
        "compiled": len(kept),
        "runnable": runnable,
        "scripts": kept,
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = INDEX.read_text(encoding="utf-8") if INDEX.exists() else ""
        if have.strip() != text.strip():
            print("object scripts are stale — re-run without --check")
            return 1
        print("object scripts are up to date")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    INDEX.write_text(text + "\n", encoding="utf-8")
    print(
        "wrote %s: %d object scripts, %d runnable (%d compiled labels, "
        "%d scripts declined for out-of-table call/goto targets)"
        % (
            INDEX.name,
            len(kept),
            runnable,
            sum(len(v["stmts"]) for v in kept.values()),
            len(missing_targets),
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
