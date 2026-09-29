#!/usr/bin/env python3
"""Segmented parallel playthrough (M1024) — the 16-milestone reachability gate
without the 27-minute serial walk.

    python3 scripts/playthrough_parallel.py --jobs 4 --output /tmp/frlg-parallel
    python3 scripts/playthrough_parallel.py --plan 4 --jobs 4       # 4 segments
    python3 scripts/playthrough_parallel.py --list                  # print the plan

Each segment is one `playthrough_frlg.py --from <checkpoint> --until <mid>`
child: it boots the *saved* state the previous milestone left behind
(`scripts/playthrough-checkpoints/<mid>.json`, captured by a full linear run
with `--checkpoints`) and plays only its own milestones.  The children run side
by side in their own output directories — their own `play.json`, their own
ephemeral debug port (`frlg.py` picks one per start), their own log — and the
checkpoint directory is opened read-only by all of them (segment runs never
capture).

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
    MILESTONES, RECAPTURE_WHEN, START_MARKER, engine_commit, milestone_ids,
    segment_ids)


def build_plan(spec, ids):
    """`--plan`: `every` (one segment per milestone — the default), an integer
    (that many contiguous groups), or a JSON file of `{"from": …, "until": …}`
    rows.  Returns `[{"name", "from", "until", "milestones"}, …]` in play order,
    which the run then stitches back together."""
    if spec == "every":
        groups = [[mid] for mid in ids]
    elif spec.isdigit() and int(spec) > 0:
        k = min(int(spec), len(ids))
        size = -(-len(ids) // k)
        groups = [ids[i:i + size] for i in range(0, len(ids), size)]
    else:
        path = Path(spec)
        require(path.exists(),
                f"--plan {spec}: no such file (use 'every', a group count, or a "
                f"JSON file of {{'from':…, 'until':…}} rows)")
        groups = [segment_ids(row.get("from"), row.get("until"))
                  for row in json.loads(path.read_text())]

    segments, prev = [], START_MARKER
    for group in groups:
        require(group, "the plan has an empty segment (from == until)")
        # `from` is the milestone *before* the segment's own first one: the
        # checkpoint it boots is "that milestone just finished".
        head = ids[ids.index(group[0]) - 1] if ids.index(group[0]) else START_MARKER
        require(head == prev,
                f"the plan is not a contiguous walk of MILESTONES: the segment "
                f"starting at {group[0]} wants the checkpoint {head}, but the "
                f"previous segment ended at {group[-1] if segments else prev}")
        name = f"seg{len(segments) + 1:02d}_{group[-1]}"
        segments.append({"name": name, "from": head, "until": group[-1],
                         "milestones": group})
        prev = group[-1]
    reached = [mid for seg in segments for mid in seg["milestones"]]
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
        "plan": {"spec": args.plan, "segments": len(segments), "jobs": args.jobs},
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


def print_plan(segments, checkpoint_dir, leg=None):
    total = 0
    for seg in segments:
        ckpt = (checkpoint_dir / f"{seg['from']}.json") if seg["from"] != START_MARKER \
            else None
        have = "new game" if ckpt is None else (
            f"{ckpt.name} ({ckpt.stat().st_size} bytes)" if ckpt.exists()
            else f"MISSING {ckpt}")
        est = segment_estimate(seg, leg)
        print(f"{seg['name']:24s} from {seg['from']:18s} -> {seg['until']:18s} "
              f"{len(seg['milestones'])} milestone(s)  [{have}]"
              + (f"  est {est:.0f}s" if est else ""))
        total += len(seg["milestones"])
    print(f"{len(segments)} segment(s), {total} milestone(s)")


def milestone_leg_seconds(manifest):
    """`{milestone id: seconds}` from the checkpoint manifest: the leg that
    *ends* at that milestone, as the linear capture measured it.  The segment
    that runs that milestone starts from the previous archive, so the leg time is
    its expected cost — used only to *schedule* (largest first), never to judge
    a result."""
    return {c["id"]: c.get("leg_seconds") or 0.0
            for c in (manifest or {}).get("checkpoints", [])}


def segment_estimate(seg, leg):
    if not leg:
        return 0.0
    return sum(leg.get(mid, 0.0) for mid in seg["milestones"])


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--checkpoints", type=Path, default=DEFAULT_CHECKPOINTS,
                    metavar="DIR",
                    help="the checkpoint set the segments boot from "
                         f"(default: {DEFAULT_CHECKPOINTS.relative_to(ROOT)})")
    ap.add_argument("--plan", default="every", metavar="SPEC",
                    help="'every' (one segment per milestone — the default), an "
                         "integer (that many contiguous groups), or a JSON file "
                         "of {'from':…, 'until':…} rows")
    ap.add_argument("--jobs", type=int, default=4, metavar="N",
                    help="segments in flight at once (default 4; 0 = every "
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
    segments = build_plan(args.plan, ids)
    if args.list:
        print(f"checkpoints: {args.checkpoints}")
        manifest_path = args.checkpoints / "manifest.json"
        manifest = json.loads(manifest_path.read_text()) \
            if manifest_path.exists() else None
        print_plan(segments, args.checkpoints, milestone_leg_seconds(manifest))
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

    manifest_path = args.checkpoints / "manifest.json"
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else None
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
        {"plan": args.plan, "jobs": args.jobs,
         "checkpoints": str(args.checkpoints), "segments": segments}, indent=2))

    jobs = args.jobs if args.jobs > 0 else len(segments)
    jobs = max(1, min(jobs, len(segments)))
    # Pre-flight the binary once, in the parent: 16 children that each find a
    # stale build would queue on cargo's lock instead of playing.
    ensure_binary()
    leg = milestone_leg_seconds(manifest)
    print(f"[parallel] {len(segments)} segment(s), {jobs} in flight, "
          f"checkpoints {args.checkpoints}", flush=True)
    print_plan(segments, args.checkpoints, leg)

    # Schedule longest-first off the linear capture's own leg times (a hint, not
    # a gate): the makespan of a `every` plan is the longest *milestone* no
    # matter how many jobs there are, so the long pole has to start in the first
    # wave or the whole run inherits its queueing delay.  The report order stays
    # `MILESTONES`'.
    order = sorted(segments, key=lambda s: -segment_estimate(s, leg)) if leg \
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
