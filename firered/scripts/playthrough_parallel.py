#!/usr/bin/env python3
"""Segmented parallel playthrough (M1024/M1025) — the 16-milestone reachability
gate without the 27-minute serial walk.

    python3 scripts/playthrough_parallel.py --jobs 8 --output /tmp/frlg-parallel
    python3 scripts/playthrough_parallel.py --plan every --jobs 4   # per milestone
    python3 scripts/playthrough_parallel.py --plan auto --budget 240 --list
    python3 scripts/playthrough_parallel.py --plan 4 --jobs 4       # 4 segments

Each segment is one `playthrough_frlg.py --from <checkpoint> --until <boundary>`
child: it boots the *saved* state the previous boundary left behind
(`scripts/playthrough-checkpoints/<boundary>.json`, captured by a full linear run
with `--checkpoints`) and plays only its own milestones.  The children run side
by side in their own output directories — their own `play.json`, their own
ephemeral debug port (`frlg.py` picks one per start), their own log — and the
checkpoint directory is opened read-only by all of them (segment runs never
capture).

**What a cut point can be** (M1025): a milestone, or one of a long leg's own
sub-boundaries (`SUB_BOUNDARIES` in `playthrough_frlg.py`).  A segment that stops
at a sub-boundary claims no milestone — the leg it stopped inside is the *next*
segment's `--from`, and that one finishes it — so the merged report still has
exactly the milestones the table declares, each contributed once, and the report
shape has not moved.  `--plan auto` (the default) is the reason for the finer cuts: the
M1024 plan could only cut per milestone, so its wall clock *was* the longest
milestone (m10: 799 s of an 800 s run).  `auto` walks the boundary list and cuts
where the capture's own leg times say the next segment would pass
`--budget` (default 240 s), so the makespan is the budget plus queueing, not the
longest leg.

The merged report is the same shape as a linear run's
(`first-clear-report.json`): `status` is `pass` only when every segment passed,
`milestones` is the plan's order stitched back together, `battles`/`whiteouts`
are sums over the segments and `wall_seconds` is the *slowest* segment — the
parallel run's own floor, next to `elapsed_seconds`, the whole run's clock.

**RNG phase**: the random stream is not in the save (M1024 §notes), so a segment
does not replay the linear run's dice — its `battles`/`whiteouts` (and money,
levels, bags) differ from the linear gate's 452/17.  Those two numbers are
*reported*, never asserted: the gate is per-milestone reachability, and the
linear run stays the authoritative one (`playthrough_full`).

The mGBA sidecar (`tools/mgba/visual_script.txt`) is one fixed path, so the
parallel segments must not run beside the oracle stage — `scripts/battery.sh`
keeps the emulator stages apart (this runner never touches mGBA itself).
"""
import argparse
import json
import os
import signal
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "scripts"
DRIVER = SCRIPTS / "playthrough_frlg.py"
DEFAULT_CHECKPOINTS = SCRIPTS / "playthrough-checkpoints"
sys.path.insert(0, str(SCRIPTS))

from frlg import ensure_binary, require  # noqa: E402
from playthrough_frlg import (  # noqa: E402
    MILESTONES, RECAPTURE_WHEN, START_MARKER, boundary_desc, boundary_ids,
    engine_commit, milestone_ids, partial_leg, segment_ids)

# `--plan auto`'s own default: the largest a segment is allowed to *estimate*
# (the capture's leg times, so a segment that hits dice trouble still overruns —
# this is the plan's shape, not a gate).
DEFAULT_BUDGET = 240


def auto_cuts(bounds, leg, budget):
    """`--plan auto`'s cut points: walk the boundary list with the capture's own
    leg times and cut at the boundary that would have pushed the segment past
    `budget`.  The cut lands on that boundary, which is exactly where the next
    segment boots — a milestone, or one of a long leg's sub-boundaries; a leg
    whose own time passes the budget with no sub-boundary left to cut at is
    reported by `plan_overruns` (the floor is a single leg, not the plan)."""
    cuts = [START_MARKER]
    cost, prev = 0.0, None
    for b in bounds:
        c = leg.get(b, 0.0)
        if prev is not None and cost + c > budget:
            cuts.append(prev)
            cost = c
        else:
            cost += c
        prev = b
    if cuts[-1] != bounds[-1]:
        cuts.append(bounds[-1])
    return cuts


def build_plan(spec, ids, bounds, leg, budget):
    """`--plan`: `auto` (the default — cut the boundary walk where the capture's
    leg times say a segment would pass `budget`), `every` (one segment per
    milestone: M1024's plan, whose makespan is the longest milestone), an integer
    (that many contiguous groups), or a JSON file of `{"from": …, "until": …}`
    rows (boundaries, first row's `from` = the new game).  Returns
    `[{"name", "from", "until", "milestones"}, …]` in play order, which the run
    then stitches back together; a segment stopping at a sub-boundary has an
    empty `milestones` (the leg it stops inside is the next segment's)."""
    if spec == "auto":
        cuts = auto_cuts(bounds, leg, budget)
    elif spec == "every":
        cuts = [START_MARKER, *ids]
    elif spec.isdigit() and int(spec) > 0:
        k = min(int(spec), len(ids))
        size = -(-len(ids) // k)
        cuts = [START_MARKER,
                *[ids[i] for i in range(size - 1, len(ids), size)]]
        if cuts[-1] != ids[-1]:
            cuts.append(ids[-1])
    else:
        path = Path(spec)
        require(path.exists(),
                f"--plan {spec}: no such file (use 'auto', 'every', a group "
                f"count, or a JSON file of {{'from':…, 'until':…}} rows)")
        rows = json.loads(path.read_text())
        require(all(row.get("until") for row in rows),
                f"--plan {spec}: every row needs an 'until' boundary")
        cuts = [START_MARKER, *[row["until"] for row in rows]]
        require([row.get("from") or START_MARKER
                 for row in rows] == cuts[:-1],
                f"--plan {spec}: the rows are not a contiguous walk "
                f"({' → '.join(str(row.get('from')) for row in rows)})")

    segments, reached = [], []
    for i in range(len(cuts) - 1):
        frm, until = cuts[i], cuts[i + 1]
        # `from` is the boundary whose own checkpoint the segment boots: a
        # milestone is "that one just finished", a sub-boundary is "its leg
        # resumes here".
        milestones = segment_ids(frm, until)
        segments.append({"name": f"seg{len(segments) + 1:02d}_{until}",
                         "from": frm, "until": until,
                         "milestones": milestones,
                         "stops_inside": partial_leg(frm, until)})
        reached += milestones
    require(cuts[-1] == ids[-1],
            f"the plan does not finish the table: it ends at {cuts[-1]}")
    require(reached == ids,
            f"the plan covers {reached} — not the whole milestone table {ids}")
    return segments


def kill_group(proc):
    """SIGKILL the child's whole process group: the driver spawns the game, and
    a segment that runs past its budget has to take both down (an orphaned
    firered-app keeps its debug port and its core busy)."""
    try:
        os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
    except (ProcessLookupError, PermissionError, OSError):
        proc.kill()
    try:
        proc.wait(timeout=30)
    except subprocess.TimeoutExpired:
        pass


def sweep_orphans(output):
    """Kill leftover games whose `--save` points into *this* run's directory.
    `frlg.Game.close()` terminates its own process, but a start that never
    answered (the retry path in `frlg.Game.__init__`) can leave one behind, and
    a stranded firered-app holds a core and a debug port for the rest of the
    battery.  Only our own path is matched — nothing else's processes."""
    out = str(output)
    ps = subprocess.run(["ps", "-axo", "pid=,command="], capture_output=True,
                        text=True)
    killed = []
    for line in ps.stdout.splitlines():
        fields = line.strip().split(None, 1)
        if len(fields) != 2 or "firered-app" not in fields[1]:
            continue
        if f"--save {out}" not in fields[1]:
            continue
        try:
            os.kill(int(fields[0]), signal.SIGKILL)
            killed.append(int(fields[0]))
        except (ProcessLookupError, PermissionError, ValueError):
            pass
    return killed


def run_segment(seg, args, total):
    """One child process, one segment directory, one log.  Returns the
    segment's record for the merged report — its status is the *driver's own*
    exit code plus the report it wrote (the M859 rule: never judge a stage by
    anything but its own exit code)."""
    seg_dir = args.output / "segments" / seg["name"]
    seg_dir.mkdir(parents=True, exist_ok=True)
    # The log lives *beside* the segment directory, not in it: the driver
    # refuses a non-empty --output (it never overwrites evidence), and a log
    # file opened in there first would trip that check.
    log_path = args.output / "segments" / f"{seg['name']}.log"
    cmd = [sys.executable, str(DRIVER), "--output", str(seg_dir),
           "--until", seg["until"]]
    if seg["from"] != START_MARKER:
        cmd += ["--from", seg["from"], "--checkpoints", str(args.checkpoints)]
    print(f"[{seg['name']}] start ({len(seg['milestones'])}/{total} milestones "
          f"from {seg['from']})", flush=True)
    started = time.monotonic()
    with open(log_path, "w") as log:
        proc = subprocess.Popen(cmd, cwd=str(ROOT), stdout=log,
                                stderr=subprocess.STDOUT, start_new_session=True)
        timed_out = False
        try:
            rc = proc.wait(timeout=args.segment_timeout or None)
        except subprocess.TimeoutExpired:
            timed_out = True
            kill_group(proc)
            rc = -1
    elapsed = round(time.monotonic() - started, 1)

    report_path = seg_dir / "first-clear-report.json"
    report = None
    if report_path.exists():
        try:
            report = json.loads(report_path.read_text())
        except json.JSONDecodeError:
            report = None
    record = {
        "name": seg["name"], "from": seg["from"], "until": seg["until"],
        "milestones": seg["milestones"], "dir": str(seg_dir),
        "log": str(log_path), "exit_code": rc, "elapsed_seconds": elapsed,
        "wall_seconds": (report or {}).get("wall_seconds", elapsed),
        "battles": (report or {}).get("battles"),
        "whiteouts": (report or {}).get("whiteouts"),
        "status": "fail", "error": None,
    }
    if timed_out:
        record["error"] = (f"the segment ran past --segment-timeout "
                           f"{args.segment_timeout}s and was killed")
    elif report is None:
        record["error"] = (f"the driver wrote no first-clear-report.json "
                           f"(exit {rc}); tail of {log_path}")
    elif report.get("status") != "pass" or rc != 0:
        record["error"] = report.get("error") or f"exit {rc}"
    else:
        record["status"] = "pass"
    return record


def tail(path, lines=15):
    try:
        return Path(path).read_text(errors="replace").splitlines()[-lines:]
    except OSError:
        return []


def merge(reports, segments, args, manifest, checkpoint_commit):
    """The plan stitched back into one report (see the module docstring for the
    field semantics)."""
    ordered = {seg["name"]: i for i, seg in enumerate(segments)}
    records = sorted(reports, key=lambda r: ordered[r["name"]])
    bounds, leg = boundary_ids(), milestone_leg_seconds(manifest)
    milestones = [m for r in records
                  for m in _segment_milestones(r, args)]
    failed = [r["name"] for r in records if r["status"] != "pass"]
    elapsed = round(time.monotonic() - args._started, 1)
    report = {
        "status": "pass" if not failed else "fail",
        "mode": "segmented-parallel",
        "engine_commit": engine_commit(),
        "checkpoints": str(args.checkpoints),
        "checkpoint_commit": checkpoint_commit,
        "checkpoint_manifest": (str(args.checkpoints / "manifest.json")
                                if manifest else None),
        "plan": {"spec": args.plan, "segments": len(segments), "jobs": args.jobs,
                 "budget_seconds": args.budget,
                 "segments_without_milestone":
                     [r["name"] for r in records if not r["milestones"]],
                 "slowest_estimate": max(
                     (segment_estimate(seg["from"], seg["until"], bounds, leg)
                      for seg in segments), default=0.0)},
        "elapsed_seconds": elapsed,
        "wall_seconds": max((r["wall_seconds"] for r in records), default=0),
        "sum_segment_seconds": round(sum(r["elapsed_seconds"] for r in records), 1),
        "battles": sum(r["battles"] or 0 for r in records),
        "whiteouts": sum(r["whiteouts"] or 0 for r in records),
        "milestones_reached": len(milestones),
        "milestones_total": len(milestone_ids()),
        "milestones": milestones,
        "segments": records,
        "failed": failed,
        "rng_note": ("the random stream is not in the save: these battles/"
                     "whiteouts are the segments' own dice, not the linear "
                     "run's 452/17 — the gate is per-milestone reachability"),
    }
    if failed:
        report["error"] = "; ".join(f"{r['name']}: {r['error']}"
                                    for r in records if r["status"] != "pass")
    return report


def _segment_milestones(record, args):
    """The milestone rows one segment contributed, tagged with the segment they
    came from (the merged report's provenance)."""
    path = Path(record["dir"]) / "first-clear-report.json"
    try:
        rows = json.loads(path.read_text()).get("milestones", [])
    except (OSError, json.JSONDecodeError):
        rows = []
    for row in rows:
        row["segment"] = record["name"]
    return rows


def print_plan(segments, checkpoint_dir, bounds, leg, budget=None):
    total = 0
    for seg in segments:
        ckpt = (checkpoint_dir / f"{seg['from']}.json") if seg["from"] != START_MARKER \
            else None
        have = "new game" if ckpt is None else (
            f"{ckpt.name} ({ckpt.stat().st_size} bytes)" if ckpt.exists()
            else f"MISSING {ckpt}")
        est = segment_estimate(seg["from"], seg["until"], bounds, leg)
        stop = (f"  [stops inside {seg['stops_inside']}]"
                if seg.get("stops_inside") else "")
        print(f"{seg['name']:24s} from {seg['from']:18s} -> {seg['until']:18s} "
              f"{len(seg['milestones'])} milestone(s)  [{have}]"
              + (f"  est {est:.0f}s" if est else "") + stop)
        total += len(seg["milestones"])
    print(f"{len(segments)} segment(s), {total} milestone(s)")
    for seg in plan_overruns(segments, bounds, leg, budget):
        print(f"  [warn] {seg['name']} estimates "
              f"{segment_estimate(seg['from'], seg['until'], bounds, leg):.0f}s, "
              f"past the {budget:.0f}s budget: the step "
              f"{seg['from']} → {seg['until']} has no sub-boundary left to cut "
              f"at ({boundary_desc(seg['until'])})")


def milestone_leg_seconds(manifest):
    """`{boundary id: seconds}` from the checkpoint manifest: the time from the
    *previous* archive to that one as the linear capture measured it — for a
    milestone that is its own last stretch, with the sub-boundaries before it
    carrying the rest of the leg (M1025), so a segment's cost is the sum over
    the boundaries it crosses.  Used only to schedule (largest first) and to
    shape `--plan auto` — never to judge a result."""
    return {c["id"]: c.get("leg_seconds") or 0.0
            for c in (manifest or {}).get("checkpoints", [])}


def segment_estimate(frm, until, bounds, leg):
    """A segment's expected cost from the capture's own leg times: the
    boundaries it crosses, `from` exclusive through `until` inclusive."""
    if not leg:
        return 0.0
    lo = -1 if frm == START_MARKER else bounds.index(frm)
    return round(sum(leg.get(b, 0.0)
                     for b in bounds[lo + 1:bounds.index(until) + 1]), 1)


def plan_overruns(segments, bounds, leg, budget):
    """The segments a plan could not fit inside `budget`: the floor is one
    boundary-to-boundary step (a leg with no sub-boundary left to cut at)."""
    if not leg or not budget:
        return []
    return [seg for seg in segments
            if segment_estimate(seg["from"], seg["until"], bounds, leg) > budget]


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--checkpoints", type=Path, default=DEFAULT_CHECKPOINTS,
                    metavar="DIR",
                    help="the checkpoint set the segments boot from "
                         f"(default: {DEFAULT_CHECKPOINTS.relative_to(ROOT)})")
    ap.add_argument("--plan", default="auto", metavar="SPEC",
                    help="'auto' (the default: cut the boundary walk so no "
                         "segment's own estimate passes --budget), 'every' (one "
                         "segment per milestone — M1024's plan, whose wall clock "
                         "is the longest milestone), an integer (that many "
                         "contiguous groups), or a JSON file of {'from':…, "
                         "'until':…} rows")
    ap.add_argument("--budget", type=float, default=DEFAULT_BUDGET, metavar="SEC",
                    help=f"the largest a segment may *estimate* under --plan auto "
                         f"(default {DEFAULT_BUDGET} s; the estimate is the "
                         f"capture's own leg times, so a hard leg still overruns)")
    ap.add_argument("--jobs", type=int, default=8, metavar="N",
                    help="segments in flight at once (default 8; 0 = every "
                         "segment at once)")
    ap.add_argument("--output", type=Path,
                    help="new evidence directory (default: a /tmp tempdir)")
    ap.add_argument("--segment-timeout", type=int, default=1800, metavar="SEC",
                    help="kill a segment that runs longer (default 1800 s, 0 = "
                         "no limit)")
    ap.add_argument("--list", action="store_true",
                    help="print the plan and exit (no games started)")
    args = ap.parse_args()
    args._started = time.monotonic()

    ids = milestone_ids()
    bounds = boundary_ids()
    # The plan is shaped by the set's own leg times (a hint, not a gate), so the
    # manifest is read before the plan is built.
    manifest_path = args.checkpoints / "manifest.json"
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else None
    leg = milestone_leg_seconds(manifest)
    if args.plan == "auto" and not leg:
        require(manifest is not None,
                f"--plan auto needs {manifest_path}: the leg times are where the "
                f"cuts are placed (a set captures it — see --checkpoints)")
    segments = build_plan(args.plan, ids, bounds, leg, args.budget)
    if args.list:
        print(f"checkpoints: {args.checkpoints}   plan: {args.plan}"
              + (f" (budget {args.budget:.0f}s)" if args.plan == "auto" else ""))
        print_plan(segments, args.checkpoints, bounds, leg, args.budget)
        return 0

    ckpt_display = (args.checkpoints.relative_to(ROOT)
                    if args.checkpoints.is_relative_to(ROOT) else args.checkpoints)
    require(args.checkpoints.exists(),
            f"the checkpoint directory {args.checkpoints} does not exist — "
            f"capture it with: python3 scripts/playthrough_frlg.py "
            f"--checkpoints {ckpt_display} --output <empty dir>")
    missing = [str(args.checkpoints / f"{seg['from']}.json")
               for seg in segments if seg["from"] != START_MARKER
               and not (args.checkpoints / f"{seg['from']}.json").exists()]
    require(not missing, f"the checkpoint set is incomplete: {missing}")

    if manifest is None:
        print(f"[ckpt] {manifest_path} is missing: the set's origin (commit, "
              f"capture clock) is unknown", flush=True)
    checkpoint_commit = (manifest or {}).get("engine_commit")
    commit = engine_commit()
    if checkpoint_commit and commit and checkpoint_commit != commit:
        print(f"[ckpt] the set was captured at {checkpoint_commit}, this tree is "
              f"{commit} — the archives may predate the legs that read them "
              f"(recapture: {'; '.join(RECAPTURE_WHEN[:1])})", flush=True)

    output = args.output
    if output is None:
        import tempfile
        output = Path(tempfile.mkdtemp(prefix="frlg-parallel-"))
    require(not output.exists() or not any(output.iterdir()),
            "use an empty output directory")
    output.mkdir(parents=True, exist_ok=True)
    args.output = output
    (output / "segments").mkdir(exist_ok=True)
    if manifest is not None:
        (output / "checkpoints-manifest.json").write_text(
            json.dumps(manifest, indent=2))
    (output / "plan.json").write_text(json.dumps(
        {"plan": args.plan, "jobs": args.jobs, "budget_seconds": args.budget,
         "boundaries": bounds, "checkpoints": str(args.checkpoints),
         "segments": segments}, indent=2))

    jobs = args.jobs if args.jobs > 0 else len(segments)
    jobs = max(1, min(jobs, len(segments)))
    # Pre-flight the binary once, in the parent: 16 children that each find a
    # stale build would queue on cargo's lock instead of playing.
    ensure_binary()
    print(f"[parallel] {len(segments)} segment(s), {jobs} in flight, "
          f"checkpoints {args.checkpoints}", flush=True)
    print_plan(segments, args.checkpoints, bounds, leg, args.budget)

    # Schedule longest-first off the capture's own leg times (a hint, not a
    # gate): the long pole has to start in the first wave or the whole run
    # inherits its queueing delay.  The report order stays `MILESTONES`'.
    order = sorted(segments,
                   key=lambda s: -segment_estimate(s["from"], s["until"],
                                                   bounds, leg)) if leg \
        else segments
    reports = []
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        futures = {pool.submit(run_segment, seg, args, len(ids)): seg
                   for seg in order}
        for fut in as_completed(futures):
            record = fut.result()
            reports.append(record)
            print(f"[{record['name']}] {record['status'].upper():4s} "
                  f"{record['wall_seconds']}s  battles {record['battles']}  "
                  f"whiteouts {record['whiteouts']}  "
                  f"exit {record['exit_code']}", flush=True)
            if record["status"] != "pass":
                print(f"[{record['name']}] {record['error']}", flush=True)
                for line in tail(record["log"]):
                    print(f"     {line}", flush=True)

    report = merge(reports, segments, args, manifest, checkpoint_commit)
    report["orphans_killed"] = sweep_orphans(output)
    if report["orphans_killed"]:
        print(f"[parallel] swept leftover game process(es) "
              f"{report['orphans_killed']}", flush=True)
    (output / "first-clear-report.json").write_text(json.dumps(report, indent=2))
    (output / "segments.json").write_text(json.dumps(
        {"segments": report["segments"]}, indent=2))

    print(f"\nstatus {report['status']}  milestones "
          f"{report['milestones_reached']}/{report['milestones_total']}  "
          f"battles {report['battles']}  whiteouts {report['whiteouts']}")
    print(f"wall: slowest segment {report['wall_seconds']}s, segments summed "
          f"{report['sum_segment_seconds']}s, this run {report['elapsed_seconds']}s")
    print(f"(RNG: {report['rng_note']})")
    return int(report["status"] != "pass")


if __name__ == "__main__":
    raise SystemExit(main())
