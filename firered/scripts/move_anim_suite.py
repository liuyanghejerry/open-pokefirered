#!/usr/bin/env python3
"""Compare selected moves using the lab, preparatory turns, wild and double battles.

Run with --rom and a --port-binary built with debug-server. A later run can
reuse the original capture directory with --reference-run, including for a
subset of moves. No savestate, screenshot or executable belongs in the index.

The default follows each game's own RNG. --sync-entry-rng runs a separate
animation-only comparison with identical initial Random state and checks
that state on every frame. --magnitude-wait applies the same menu input
delay on both sides, before either side determines the move's power.
"""
import argparse
import json
import os
import subprocess
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from dataclasses import asdict, fields
from pathlib import Path

import move_anim_sweep as sweep
from move_anim_sweep import LabParty, require


def fixtures(magnitude_wait=0):
    parties = {}

    def add(names, **kwargs):
        for name in names.split():
            require(name not in parties, f"duplicate fixture for {name}")
            parties[name] = LabParty(**kwargs)

    def after(move, names, wait=3, **kwargs):
        add(names, second_move=move, use_second_move_first=True, setup_wait=wait, **kwargs)

    add("RECOVER SOFT_BOILED REST MILK_DRINK MORNING_SUN SYNTHESIS MOONLIGHT SLACK_OFF ENDEAVOR", starting_hp=5)
    add("IMPRISON", second_move="TAIL_WHIP")
    add("SNORE SLEEP_TALK", starting_status="sleep")
    add("REFRESH", starting_status="poison")
    after("STOCKPILE", "SPIT_UP SWALLOW", starting_hp=15)
    after("GROWL", "DISABLE ENCORE MIMIC MIRROR_MOVE SKETCH SPITE CONVERSION_2")
    # Both sides enter the second turn with three sleep turns remaining.
    # The earlier three-frame wait gave two on BPRE and four in the port.
    # Rest followed by its three remaining turns avoids a random sleep duration.
    after("SEISMIC_TOSS", "DREAM_EATER NIGHTMARE", wait=0, setup_enemy_move="REST")
    add("TRICK", held_item="POTION")
    # Consume the berry without adding an unrelated random sleep duration.
    after("STOCKPILE", "RECYCLE", starting_hp=9, held_item="ORAN_BERRY")
    add("ASSIST BATON_PASS", reserve_move="TACKLE")
    add("ATTRACT", female_starter=True)
    # Retaliation requires a physical hit. Keep the first turn and the
    # opponent's HP intact, then request Tackle for the measured turn.
    after("TACKLE", "COUNTER", wait=11, menu_wait=3, enemy_move="TACKLE")
    add("MIRROR_COAT", enemy_move="WATER_GUN")
    require(magnitude_wait >= 0, "negative Magnitude menu delay")
    add("MAGNITUDE", menu_wait=magnitude_wait)
    add("WHIRLWIND ROAR", enemy_reserve=True)
    add("TELEPORT", wild_battle=True)
    add("HELPING_HAND", double_battle=True)
    moves = [name for name, i in sorted(sweep._MOVE_ID.items(), key=lambda pair: pair[1])
             if 0 < i < sweep._MOVE_ID["COUNT"]]
    require(parties.keys() <= set(moves), "unknown conditional move")
    return {move: parties.get(move, LabParty()) for move in moves}


def fixture_args(party):
    args = []
    for field in fields(party):
        name, value = field.name, getattr(party, field.name)
        if name == "use_second_move_first":
            continue
        if name == "second_move" and party.use_second_move_first:
            args.extend(["--setup-move", value])
        elif value != field.default:
            args.append("--" + name.replace("_", "-"))
            if not isinstance(value, bool):
                args.append(str(value))
    return args


def batches(moves, reference, *, magnitude_wait=0):
    parties = fixtures(magnitude_wait)
    sources = {}
    if reference:
        for path in sorted(reference.glob("*/report.json")):
            report = json.loads(path.read_text())
            for move in report["moves"]:
                if move not in moves:
                    continue
                require(move not in sources, f"duplicate reference for {move}")
                require(LabParty.from_report(report) == parties[move], f"{move}: reference fixture differs")
                sources[move] = path.parent
        require(set(moves) == sources.keys(), f"missing references: {sorted(set(moves) - sources.keys())}")
    groups = defaultdict(list)
    for move in moves:
        groups[parties[move], sources.get(move)].append(move)
    for (party, source), names in groups.items():
        for start in range(0, len(names), 8):
            yield party, source, names[start:start + 8]


def suite_index(paths, moves, *, sync_entry_rng=False, magnitude_wait=0):
    """Validate fixtures and both comparisons independently of each worker's exit status."""
    expected = fixtures(magnitude_wait)
    signature = None
    rows = {}
    parties = []
    for path in paths:
        report = json.loads(path.read_text())
        require(report.get("sync_entry_rng", False) is sync_entry_rng,
                "diagnostic RNG runs must be kept separate from independent runs")
        key = (report["rom_sha1"], report["port_binary_sha256"], report["frames_cap"])
        require(signature is None or key == signature, "different ROM, executable or frame cap")
        signature = key
        party = LabParty.from_report(report)
        require(report["rom_move_menu_checked"], "original move menu was not checked")
        if party not in parties:
            parties.append(party)
        for move in report["moves"]:
            require(move not in rows and move in moves, f"unexpected or duplicate result for {move}")
            require(party == expected[move], f"{move}: wrong battle conditions")
            rom = report["rom_captures"][move]
            result = report["results"][move]
            port, diff = result["port_capture"], result["same_index"]
            gate = report["gate_comparisons"].get(move)
            if sync_entry_rng and rom["frames"]:
                require(gate and isinstance(gate.get("rng_differences"), list),
                        f"{move}: missing per-frame RNG comparison")
                require(not gate["passed"] or not gate["rng_differences"],
                        f"{move}: different RNG states reported as equal")
                if port["status"] == "complete":
                    require("rng_before_sync" in port, f"{move}: missing port RNG handoff")
            pixels = sweep.frame_exact(rom, port, diff["compared"], diff["total_px"], party)
            complete = rom["status"] == port["status"] == "complete"
            counters = (complete and bool(gate) and gate["passed"] and not gate["differences"]
                        and gate["rom_frames"] == gate["port_frames"] == rom["frames"] == port["frames"])
            passed = pixels and counters
            require(pixels == result["frame_exact"] and passed == result["aligned"],
                    f"{move}: inconsistent verdict")
            changed = diff["different"]
            rows[move] = [sweep._MOVE_ID[move], move, parties.index(party), rom.get("move_id"),
                          "aligned" if passed else "different" if complete else "incomplete",
                          rom["frames"], port["frames"], len(changed), diff["total_px"],
                          changed[0] if changed else None, len(gate["differences"]) if gate else None]
            if sync_entry_rng:
                rows[move].append(len(gate["rng_differences"]) if gate else None)
    require(signature and set(moves) == rows.keys(), "missing suite results")
    return dict(rom_sha1=signature[0], port_binary_sha256=signature[1], frames_cap=signature[2],
                sync_entry_rng=sync_entry_rng, moves=len(rows),
                aligned=sum(row[4] == "aligned" for row in rows.values()),
                incomplete=sum(row[4] == "incomplete" for row in rows.values()),
                fixtures=[{k: v for k, v in asdict(p).items() if v != getattr(LabParty(), k)} for p in parties],
                columns=["id", "selected", "fixture", "played_id", "verdict", "rom_frames", "port_frames",
                         "different_frames", "different_pixels", "first_different_frame", "counter_differences"]
                        + (["rng_differences"] if sync_entry_rng else []),
                rows=sorted(rows.values()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--rom", type=Path)
    source.add_argument("--reference-run", type=Path)
    parser.add_argument("--states", type=Path)
    parser.add_argument("--port-binary", type=Path, required=True)
    parser.add_argument("--moves", default="all")
    parser.add_argument("--sync-entry-rng", action="store_true",
                        help="compare animations with a common initial RNG and check it on every frame")
    parser.add_argument("--magnitude-wait", type=int, default=0, metavar="FRAMES",
                        help="wait on both move menus before selecting Magnitude")
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    require(args.jobs > 0, "positive job count required")
    require(not (args.reference_run and args.states), "reference captures already contain the original frames")
    all_moves = fixtures()
    moves = list(all_moves) if args.moves.lower() == "all" else [s.strip() for s in args.moves.split(",")]
    require(len(set(moves)) == len(moves) and set(moves) <= all_moves.keys(), "unknown or repeated move")
    work = list(batches(moves, args.reference_run, magnitude_wait=args.magnitude_wait))
    root = args.output.resolve()
    require(not root.exists() or not any(root.iterdir()), "--output must be empty")
    root.mkdir(parents=True, exist_ok=True)
    states = args.states
    if args.rom:
        sweep.ensure_mgba()

    def compare(batch):
        party, reference, names = batch
        folder = root / f"{sweep._MOVE_ID[names[0]]:03d}"
        cmd = [sys.executable, "-B", "-u", str(Path(sweep.__file__).resolve()), "--screen-and-gates",
               "--moves", ",".join(names), "--align", "0", "--port-binary", str(args.port_binary),
               "--output", str(folder)]
        if args.sync_entry_rng:
            cmd.append("--sync-entry-rng")
        if reference:
            cmd += ["--reference-run", str(reference)]
        else:
            cmd += ["--rom", str(args.rom), *fixture_args(party)]
            if states:
                cmd += ["--states", str(states)]
        log = folder.with_suffix(".log")
        with log.open("w") as stream:
            result = subprocess.run(cmd, stdout=stream, stderr=subprocess.STDOUT,
                                    env={**os.environ, "SDL_AUDIODRIVER": "dummy"})
        report = folder / "report.json"
        require(result.returncode in (0, 1) and report.is_file(), f"capture failed, see {log}")
        print(f"{folder.name} {' '.join(names)}", flush=True)
        return report

    reports = []
    if args.rom and not states:
        # Build the shared starting states once before launching more workers.
        reports.append(compare(work.pop(0)))
        states = reports[0].parent / "states"
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        reports.extend(pool.map(compare, work))
    index = suite_index(reports, moves, sync_entry_rng=args.sync_entry_rng,
                        magnitude_wait=args.magnitude_wait)
    rows = index.pop("rows")
    with (root / "index.json").open("w") as out:
        out.write(json.dumps(index, indent=2)[:-2] + ',\n  "rows": [\n')
        out.write(",\n".join("    " + json.dumps(row) for row in rows))
        out.write("\n  ]\n}\n")
    mode = "shared entry RNG" if args.sync_entry_rng else "independent RNG"
    print(f"{index['aligned']}/{index['moves']} aligned, {index['incomplete']} incomplete ({mode})")
    return int(index["aligned"] != index["moves"])


if __name__ == "__main__":
    sys.exit(main())
