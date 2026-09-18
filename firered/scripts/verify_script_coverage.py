#!/usr/bin/env python3
"""M565 coverage audit: how much of the decomp's script/text corpus the port's
new channels actually carry.

Reports (and checks):

  * the object scripts the extractor found, how many compiled, how many are
    `runnable` (every command in the `call`/`goto` closure supported);
  * the text labels the corpus holds, and how many the runnable scripts can
    reach through `msgbox` / `message` / `giveitem_msg`;
  * how many `runnable` object scripts the port *already* answered by hand
    (`game.rs` mentions the label) — those keep their hand-written behaviour,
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
TEXTS = ROOT / "assets" / "text" / "lines.json"
GAME = ROOT / "crates" / "firered-app" / "src" / "game.rs"
TABLE = ROOT / "crates" / "firered-data" / "src" / "story_text.rs"

# The commands whose arguments name a text label.
TEXT_CMDS = ("msgbox", "message", "giveitem_msg")

# The script string buffers: `msgbox gStringVar4` prints what a `special`
# filled (`BufferTowerOpponentSpeech` and friends), not a corpus label.
STRING_VARS = ("gStringVar1", "gStringVar2", "gStringVar3", "gStringVar4")


def control_targets(cmd, args):
    if cmd in ("call", "goto"):
        return args[:1]
    if cmd.startswith(("goto_if_", "call_if_")):
        return args[-1:]
    return []


def check(scripts=None, texts=None, rows=None, game_src=None):
    """Returns (numbers, problems)."""
    scripts = scripts if scripts is not None else json.loads(SCRIPTS.read_text())
    texts = texts if texts is not None else json.loads(TEXTS.read_text())
    game_src = game_src if game_src is not None else GAME.read_text()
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
                if cmd in TEXT_CMDS and args and args[0] not in STRING_VARS:
                    if args[0] in lines:
                        reachable_texts.add(args[0])
                    else:
                        missing_texts.add(args[0])
    for label in sorted(missing_texts):
        problems.append(f"text label missing from the corpus: {label}")

    rows = rows if rows is not None else parse_rows(TABLE.read_text())
    corpus_rows = 0
    for label, text in rows:
        if label not in lines:
            continue
        corpus_rows += 1
        if lines[label] != text:
            problems.append(f"story_text row {label} differs from the corpus")

    numbers = {
        "objects": scripts["objects"],
        "compiled": scripts["compiled"],
        "runnable": len(runnable),
        "supported_commands": len(supported),
        "text_labels": len(lines),
        "runnable_text_labels": len(reachable_texts),
        "runnable_hand_written": hand_written,
        "story_rows_in_corpus": corpus_rows,
    }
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
        # 1: a runnable script grows an unsupported command. The fault has to
        # name one the runtime really does not carry (`hideobjectat` is the
        # standing example since M579 took the tower's `ttower_*`), or the
        # injection proves nothing.
        fault = "hideobjectat"
        assert fault not in set(
            scripts["supported"]
        ), "calibration fault 1 must be an unsupported command"
        bad = json.loads(json.dumps(scripts))
        victim = next(k for k, v in bad["scripts"].items() if v["runnable"])
        first = next(iter(bad["scripts"][victim]["stmts"]))
        bad["scripts"][victim]["stmts"][first].insert(0, [fault, []])
        hits += 1 if check(bad, texts, rows)[1] else 0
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
        hits += 1 if check(bad, texts, rows)[1] else 0
        # 3: a hand-written row drifts from the corpus.
        bad_rows = [(l, t + "X") if i == 0 else (l, t) for i, (l, t) in enumerate(rows)]
        hits += 1 if check(scripts, texts, bad_rows)[1] else 0
        print(f"calibration: {hits}/3 injected faults detected")
        return 0 if hits == 3 else 1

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
    print(
        "runnable scripts reach %d text labels; %d of the runnable scripts are "
        "already answered by hand in game.rs"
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
    print(
        "story_text rows reproducible from the corpus: %d (%d problems)"
        % (numbers["story_rows_in_corpus"], len(problems))
    )
    for p in problems[:20]:
        print(f"  {p}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
