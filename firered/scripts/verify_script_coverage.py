#!/usr/bin/env python3
"""M565 coverage audit: how much of the decomp's script/text corpus the port's
new channels actually carry.

Reports (and checks):

  * the object scripts the extractor found, how many compiled, how many are
    `runnable` (every command in the `call`/`goto` closure supported);
  * the text labels the corpus holds, and how many the runnable scripts can
    reach through `msgbox` / `message` / `giveitem_msg`;
  * how many `runnable` object scripts the port *already* answered by hand
    (the game modules mention the label) — those keep their hand-written behaviour,
    the executor only decides who runs them;
  * the hand-written branch rows (`story_text.rs`) that the corpus channel can
    reproduce byte for byte (the `verify_story_text.py` phase, counted here).

Usage:
  verify_script_coverage.py                      # report + checks
  verify_script_coverage.py --calibrate          # inject 3 faults, expect 3 hits
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "assets" / "scripts" / "objects.json"
TRIGGERS = ROOT / "assets" / "scripts" / "triggers.json"
MAPS = ROOT / "assets" / "scripts" / "map_scripts.json"
REFS = ROOT / "assets" / "scripts" / "map_references.json"
TEXTS = ROOT / "assets" / "text" / "lines.json"
MOVEMENTS = ROOT / "assets" / "movements.json"
GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"

# The maps the port aligns first (the reviewer's "early game"): Pallet Town
# through Cerulean, the routes and interiors that string them together. Every
# script these own must be runnable — see the audit's own check below.
# Early-map scripts the port answers from its own field code instead of by
# running the corpus label — the audit carries them as hand-written rather
# than as gaps, each with the reason.
# Labels early maps name but which belong to a facility the port does not have
# at all — it is a single-player port, so the Cable Club's own wireless resume
# is out of scope rather than missing.
# Early-map scripts whose corpus label cannot run *yet*, each with what it is
# waiting on. The audit prints them on every run (and stays green): a recorded
# decision, not a silent skip.
#
# Empty as of M742: the one entry it ever held, Pewter's Center's
# `MysteryEventClub_EventScript_Woman`, now runs — `special ShowEasyChatScreen`
# and the profile's own four fields landed, so she belongs to the corpus like
# every other early-game script. The mechanism stays for the next one.
EARLY_KNOWN_GAPS: dict = {}

# Movement labels the movement asset deliberately does not carry, each with the
# port's own path that plays the scene instead — a recorded decision rather than
# a missing scene. Since M748 the check runs over every map, so this table is
# not early-game-only any more.
#
# Empty as of M808: the two it ever held, `Movement_CutTreeDown` and
# `Movement_BreakRock` (`data/scripts/field_moves.inc:33`, :98), are in the
# asset now — the obstacle's own removal is an instruction the executor runs
# (`Instruction::ObstacleBreak`), not a field effect the port fakes. The
# mechanism stays for the next one.
HAND_MOVEMENTS: dict = {}

EARLY_OUT_OF_SCOPE = {
    "CableClub_OnResume": "the Union Room's wireless init (no link play in the port)",
}

EARLY_HAND_WRITTEN = {
    "PalletTown_PlayersHouse_2F_EventScript_PC":
        "the bedroom PC opens from the port's own field path (M654), the corpus "
        "label only rides along",
}

EARLY_MAPS = frozenset(
    """
    PalletTown PalletTown_ProfessorOaksLab PalletTown_PlayersHouse_1F
    PalletTown_PlayersHouse_2F PalletTown_RivalsHouse
    ViridianCity ViridianCity_Gym ViridianCity_Mart ViridianCity_PokemonCenter_1F
    Route1 Route2 ViridianForest ViridianForest_SouthEntrance
    PewterCity PewterCity_Gym PewterCity_Mart PewterCity_Museum_1F
    PewterCity_Museum_2F PewterCity_PokemonCenter_1F
    Route3 Route3_PokemonCenter_1F MtMoon_1F MtMoon_B1F MtMoon_B2F
    MtMoon_PokemonCenter_1F Route4 Route4_PokemonCenter_1F
    CeruleanCity CeruleanCity_Gym CeruleanCity_Mart CeruleanCity_PokemonCenter_1F
    Route24 Route25 Route25_SeaCottage
    """.split()
)
TABLE = ROOT / "crates" / "firered-data" / "src" / "story_text.rs"

# The commands whose arguments name a text label.
TEXT_CMDS = ("msgbox", "message", "messageautoscroll", "giveitem_msg")

# The script string buffers: `msgbox gStringVar4` prints what a `special`
# filled (`BufferTowerOpponentSpeech` and friends), not a corpus label.
STRING_VARS = ("gStringVar1", "gStringVar2", "gStringVar3", "gStringVar4")
# ScrCmd_message(NULL) reads context->data[0], not a corpus label. The
# received-item standard script uses this after selecting its actual text.
TEXT_POINTER_MESSAGES = ("message", "messageautoscroll")
NULL_TEXT_POINTERS = ("0", "0x0", "0x00")


def control_targets(cmd, args):
    if cmd in ("call", "goto"):
        return args[:1]
    if cmd.startswith(("goto_if_", "call_if_")):
        return args[-1:]
    return []


def read_game_source():
    """Read the entry point and extracted implementation, excluding test files.

    Label presence is only the legacy-implementation hint used by this audit;
    tests mentioning a label must not count as an implemented story branch.
    """
    modules = [path for path in sorted(GAME.with_suffix("").rglob("*.rs"))
               if "tests" not in path.relative_to(GAME.with_suffix("")).parts
               and path.name != "tests.rs" and not path.stem.endswith("_tests")
               and not path.stem.endswith("_regression")]
    return "\n".join(path.read_text() for path in [GAME, *modules])


def check(scripts=None, texts=None, rows=None, game_src=None):
    """Returns (numbers, problems)."""
    scripts = scripts if scripts is not None else json.loads(SCRIPTS.read_text())
    texts = texts if texts is not None else json.loads(TEXTS.read_text())
    game_src = game_src if game_src is not None else read_game_source()
    supported = set(scripts["supported"])
    lines = texts["lines"]

    problems = []
    runnable = []
    hand_written = 0
    reachable_texts = set()
    missing_texts = set()
    for label, entry in scripts["scripts"].items():
        if not entry["runnable"]:
            continue
        runnable.append(label)
        if re.search(r'"%s"' % re.escape(label), game_src):
            hand_written += 1
        for stmts in entry["stmts"].values():
            for cmd, args in stmts:
                if cmd not in supported:
                    problems.append(f"{label}: unsupported command {cmd} in a runnable script")
                if (cmd in TEXT_CMDS and args and args[0] not in STRING_VARS
                        and not (cmd in TEXT_POINTER_MESSAGES and args[0] in NULL_TEXT_POINTERS)):
                    if args[0] in lines:
                        reachable_texts.add(args[0])
                    else:
                        missing_texts.add(args[0])
    for label in sorted(missing_texts):
        problems.append(f"text label missing from the corpus: {label}")

    # M746: an `applymovement` whose label the movement asset does not carry
    # plays *nothing* — the scene goes on without it. The early maps' own
    # scripts are checked against `movements.json` (the map's own labels plus
    # the shared set), so that silence is audited like the text one above.
    movements = json.loads(MOVEMENTS.read_text()) if MOVEMENTS.exists() else {}
    shared_movements = set(movements.get("common") or {})
    per_map = movements.get("maps") or {}
    all_tables = [scripts, *[json.loads(path.read_text()) for path in (TRIGGERS, MAPS)]]
    missing_moves = set()
    hand_moves = set()
    checked_moves = 0
    early_sites = 0
    for map_name, labels in (refs := json.loads(REFS.read_text())["references"]).items():
        early = map_name in EARLY_MAPS
        for label in labels:
            entry = None
            for table in all_tables:
                entry = (table.get("scripts") or {}).get(label)
                if isinstance(entry, dict):
                    break
            if not entry:
                continue
            for stmts in entry["stmts"].values():
                for cmd, args in stmts:
                    if cmd != "applymovement" or len(args) < 2:
                        continue
                    checked_moves += 1
                    if early:
                        early_sites += 1
                    if args[1] in shared_movements or args[1] in (per_map.get(map_name) or {}):
                        continue
                    if args[1] in HAND_MOVEMENTS:
                        hand_moves.add(f"{map_name}: {args[1]}")
                        continue
                    missing_moves.add(f"{map_name}: {args[1]}")
    for row in sorted(missing_moves):
        problems.append(f"applymovement label missing from the movement asset: {row}")

    rows = rows if rows is not None else parse_rows(TABLE.read_text())
    corpus_rows = 0
    for label, text in rows:
        if label not in lines:
            continue
        corpus_rows += 1
        if lines[label] != text:
            problems.append(f"story_text row {label} differs from the corpus")

    numbers = {
        "early_applymovement_sites": early_sites,
        "applymovement_sites": checked_moves,
        "hand_movements": sorted(hand_moves),
        "objects": scripts["objects"],
        "compiled": scripts["compiled"],
        "runnable": len(runnable),
        "supported_commands": len(supported),
        "text_labels": len(lines),
        "runnable_text_labels": len(reachable_texts),
        "runnable_hand_written": hand_written,
        "story_rows_in_corpus": corpus_rows,
    }
    # The goal's own scope, as an audit: every script the **early-game maps**
    # own has to be runnable (or answered by hand, with the reason recorded).
    # The corpus' remaining gaps are all Sevii / post-game content, so a gap
    # landing inside this list is a regression in the part of the game the port
    # aligns first.
    early_gaps, early_hand = [], []
    other_tables = [json.loads(path.read_text()) for path in (TRIGGERS, MAPS)]
    in_scope = []
    # Two ways a script lands in scope: its own label says it belongs to one of
    # the early maps (their object and trigger scripts), or an early map *names*
    # it as one of its hooks (the `map_script MAP_SCRIPT_*` rows — the shared
    # `CableClub_OnResume` is the one that crosses map families).
    for table in [scripts, *other_tables]:
        for label, entry in (table.get("scripts") or {}).items():
            if not isinstance(entry, dict) or entry.get("runnable"):
                continue
            if label.split("_MapScripts")[0].split("_EventScript")[0] in EARLY_MAPS:
                in_scope.append((label, label, entry.get("gap")))
    map_table = (other_tables[1].get("maps") or {})
    map_scripts = (other_tables[1].get("scripts") or {})
    for map_name in sorted(EARLY_MAPS):
        for tag, label in sorted(map_table.get(map_name, {}).items()):
            entry = map_scripts.get(label)
            if isinstance(entry, dict) and not entry.get("runnable"):
                in_scope.append((f"{map_name} {tag} -> {label}", label, entry.get("gap")))
    # M741: the third source — every label an early map *points at*. A shared
    # `Common_EventScript_*` or `EventScript_*` an early NPC uses is in scope
    # here even though no prefix rule could see it.
    refs = json.loads(REFS.read_text())["references"]
    for map_name in sorted(EARLY_MAPS):
        for label in refs.get(map_name, []):
            entry = None
            for table in [scripts, *other_tables]:
                entry = (table.get("scripts") or {}).get(label)
                if isinstance(entry, dict):
                    break
            if entry is None:
                in_scope.append((f"{map_name} -> {label}", label, "not in the corpus"))
            elif not entry.get("runnable"):
                in_scope.append((f"{map_name} -> {label}", label, entry.get("gap")))
    early_known = []
    seen = set()
    for row, label, gap in in_scope:
        if row in seen:
            continue
        seen.add(row)
        if label in EARLY_KNOWN_GAPS:
            early_known.append(f"{row}: {gap} — waiting on: {EARLY_KNOWN_GAPS[label]}")
        elif (
            label in EARLY_HAND_WRITTEN
            or label in EARLY_OUT_OF_SCOPE
            or re.search(r'"%s"' % re.escape(label), game_src)
        ):
            early_hand.append(f"{row}: {gap}")
        else:
            early_gaps.append(f"{row}: {gap}")
    if early_gaps:
        problems.append(
            "early-game scripts have gaps (%d): %s"
            % (len(early_gaps), "; ".join(sorted(early_gaps)))
        )
    numbers["early_gaps"] = sorted(early_gaps)
    numbers["early_hand"] = sorted(early_hand)
    numbers["early_known"] = sorted(early_known)

    return numbers, problems


def parse_rows(table_src):
    """`story_text.rs`'s rows as (label, text), with the Rust literal's own
    escapes resolved (`\\n` in the source is the two characters the decomp
    writes, which is what the corpus holds too)."""
    rows = []
    for m in re.finditer(
        r'label:\s*"([^"]+)",\s*\n\s*text:\s*"((?:[^"\\]|\\.)*)"', table_src
    ):
        text = re.sub(r'\\([\\"])', r"\1", m.group(2))
        rows.append((m.group(1), text))
    return rows


def main():
    scripts = json.loads(SCRIPTS.read_text())
    texts = json.loads(TEXTS.read_text())
    rows = parse_rows(TABLE.read_text())
    numbers, problems = check(scripts, texts, rows)

    if "--calibrate" in sys.argv:
        hits = 0
        # 1: a runnable script grows a command outside the declared support
        # table. Use a reserved test name: real commands such as seteventmon
        # can become supported as the port advances. This calibrates the
        # coverage checker, not the runtime implementation of those commands.
        fault = "__unsupported_coverage_calibration__"
        assert fault not in set(
            scripts["supported"]
        ), "calibration fault 1 must be an unsupported command"
        bad = json.loads(json.dumps(scripts))
        victim = next(k for k, v in bad["scripts"].items() if v["runnable"])
        first = next(iter(bad["scripts"][victim]["stmts"]))
        bad["scripts"][victim]["stmts"][first].insert(0, [fault, []])
        hits += int(f"{victim}: unsupported command {fault} in a runnable script"
                    in check(bad, texts, rows)[1])
        # 2: a `msgbox` names a label the corpus does not have.
        bad = json.loads(json.dumps(scripts))
        victim = next(
            k
            for k, v in bad["scripts"].items()
            if v["runnable"]
            and any(
                c in TEXT_CMDS
                for st in v["stmts"].values()
                for c, a in st
            )
        )
        for st in bad["scripts"][victim]["stmts"].values():
            for s in st:
                if s[0] in TEXT_CMDS and s[1]:
                    s[1][0] = "No_Such_Text_Label"
                    break
        hits += int("text label missing from the corpus: No_Such_Text_Label"
                    in check(bad, texts, rows)[1])
        # 3: a hand-written row drifts from the corpus.
        victim_index = next(i for i, (label, _) in enumerate(rows) if label in texts["lines"])
        victim_label = rows[victim_index][0]
        bad_rows = [(l, t + "X") if i == victim_index else (l, t) for i, (l, t) in enumerate(rows)]
        hits += int(f"story_text row {victim_label} differs from the corpus"
                    in check(scripts, texts, bad_rows)[1])
        # 4: an early-game script regains a gap (the scope check M739 added):
        # take one the port can run and mark it declined.
        bad = json.loads(json.dumps(scripts))
        game_src = read_game_source()
        victim = next(
            k
            for k, v in bad["scripts"].items()
            if v["runnable"]
            and k.split("_MapScripts")[0].split("_EventScript")[0] in EARLY_MAPS
            and k not in EARLY_HAND_WRITTEN and k not in EARLY_OUT_OF_SCOPE
            and not re.search(r'"%s"' % re.escape(k), game_src)
        )
        bad["scripts"][victim]["runnable"] = False
        bad["scripts"][victim]["gap"] = "calibration"
        hits += int(any(p.startswith("early-game scripts have gaps") and victim in p
                        for p in check(bad, texts, rows)[1]))
        print(f"calibration: {hits}/4 injected faults detected")
        return 0 if hits == 4 else 1

    print(
        "object scripts: %d seen, %d compiled, %d runnable (%d supported commands)"
        % (
            numbers["objects"],
            numbers["compiled"],
            numbers["runnable"],
            numbers["supported_commands"],
        )
    )
    # M586: the third table — every map's own `<Map>_MapScripts::` block
    # (`assets/scripts/map_scripts.json`), compiled with the same rules and run
    # by the same executor at the ROM's own moments.
    maps = json.loads(MAPS.read_text())
    per_tag: dict[str, int] = {}
    for tags in maps["maps"].values():
        for tag in tags:
            per_tag[tag] = per_tag.get(tag, 0) + 1
    print(
        "map scripts: %d maps with a table, %d compiled, %d runnable (%s)"
        % (
            maps["maps_seen"],
            maps["compiled"],
            maps["runnable"],
            ", ".join("%s=%d" % (k, v) for k, v in sorted(per_tag.items())),
        )
    )
    # M579: the second table — the coord-event / bg-event (sign) scripts the
    # extractor compiles alongside the object ones (`assets/scripts/triggers.json`).
    triggers = json.loads(TRIGGERS.read_text())
    tower = [k for k in triggers["scripts"] if "TrainerTower" in k]
    tower_run = sum(1 for k in tower if triggers["scripts"][k]["runnable"])
    print(
        "trigger scripts: %d seen, %d compiled, %d runnable; Trainer Tower %d/%d"
        % (
            triggers["triggers"],
            triggers["compiled"],
            triggers["runnable"],
            tower_run,
            len(tower),
        )
    )
    print("text labels in the corpus: %d" % numbers["text_labels"])
    # The `gSpecialVar_Result` writer table (M772): the specials a *plain*
    # `special` must write VAR_RESULT for, scanned out of the decomp's src/*.c
    # by the extractor.
    specials_path = ROOT / "assets" / "scripts" / "specials.json"
    if specials_path.exists():
        specials = json.loads(specials_path.read_text(encoding="utf-8")).get("specials", [])
        print("specials that write gSpecialVar_Result: %d" % len(specials))
    print(
        "runnable scripts reach %d text labels; %d of the runnable scripts are "
        "already answered by hand in the game modules"
        % (numbers["runnable_text_labels"], numbers["runnable_hand_written"])
    )
    # M566: scripts held back because a `call`/`goto` leaves the table (the
    # runtime stops a run at such a target, so the extractor declines them).
    declined = scripts.get("out_of_table_calls", {})
    print(
        "scripts declined for out-of-table call/goto targets: %d (%d targets)"
        % (len(declined), sum(len(v) for v in declined.values()))
    )
    # M737: every script held out of the runnable set carries its own reason
    # now — the audit names them so the next round can pick by impact instead
    # of hunting through the corpus.
    gaps: dict[str, list[str]] = {}
    for label, entry in (scripts.get("scripts") or {}).items():
        if isinstance(entry, dict) and not entry.get("runnable") and entry.get("gap"):
            gaps.setdefault(entry["gap"], []).append(label)
    if gaps:
        print("non-runnable scripts' own gaps (%d):" % sum(len(v) for v in gaps.values()))
        for gap, labels in sorted(gaps.items(), key=lambda kv: -len(kv[1])):
            head = ", ".join(labels[:3])
            more = "" if len(labels) <= 3 else f", +{len(labels) - 3}"
            print(f"  {len(labels):3d}  {gap}  ({head}{more})")
    # The goal's own scope, as an audit: every script the **early-game maps**
    # own has to be runnable. The corpus' remaining gaps are all Sevii /
    # post-game content (the daycare on Four Island, the Union Room, the event
    # islands, …), so a gap landing inside this list is a regression in the part
    # of the game the port aligns first.
    for row in numbers.get("early_known", []):
        print("early-game script known-gap: %s" % row)
    for row in numbers.get("early_hand", []):
        print("early-game script kept hand-written: %s" % row)
    for row in numbers.get("hand_movements", []):
        print("movement kept to the port's own path: %s" % row)
    if numbers.get("early_gaps"):
        print("EARLY-GAME SCRIPTS WITH GAPS (%d):" % len(numbers["early_gaps"]))
        for row in numbers["early_gaps"]:
            print(f"  {row}")
    else:
        print(
            "early-game scripts: none missing (%d maps in scope, %d hand-written)"
            % (len(EARLY_MAPS), len(numbers.get("early_hand", [])))
        )
        print(
            "early-game applymovement labels: %d sites, %d kept to the port's own path, "
            "0 missing"
            % (
                numbers["early_applymovement_sites"],
                len(numbers.get("hand_movements", [])),
            )
        )
    # The same rule over the whole corpus (M748): every map the port carries
    # now has its own movements extracted, so a miss anywhere is a regression
    # rather than the hand-kept map list's blind spot.
    print(
        "applymovement labels (all maps): %d sites, %d kept to the port's own path, "
        "%d missing"
        % (
            numbers["applymovement_sites"],
            len(numbers.get("hand_movements", [])),
            len([p for p in problems if p.startswith("applymovement label missing")]),
        )
    )
    print(
        "story_text rows reproducible from the corpus: %d (%d problems)"
        % (numbers["story_rows_in_corpus"], len(problems))
    )
    for p in problems[:20]:
        print(f"  {p}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
