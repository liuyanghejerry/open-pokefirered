#!/usr/bin/env python3
"""Sync FireRed assets from a local pret/pokefirered checkout.

This script is the single entry point for regenerating official game assets
locally (or in CI) from a user-supplied pret/pokefirered checkout so that this
repository does not need to host Nintendo/GAME FREAK copyrighted assets.

Examples:
  # Clone pinned pret/pokefirered into tmp/pokefirered and extract into tmp/assets-rebuilt
  python3 firered/scripts/sync_assets.py --clone --out tmp/assets-rebuilt

  # Reuse an existing checkout and verify against firered/assets
  python3 firered/scripts/sync_assets.py --ref /path/to/pokefirered \\
      --out tmp/assets-rebuilt --verify-against firered/assets

  # Show remaining assets that still need ROM input or dedicated extractors
  python3 firered/scripts/sync_assets.py --print-gaps
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
FIRERED_ROOT = REPO_ROOT / "firered"
CONVERTER = FIRERED_ROOT / "tools" / "firered-asset-converter" / "convert.py"
MAPS_LIST = FIRERED_ROOT / "tools" / "firered-asset-converter" / "maps.json"
DEFAULT_REF = REPO_ROOT / "tmp" / "pokefirered"
DEFAULT_OUT = FIRERED_ROOT / "assets"

POKEFIRERED_REPO = "https://github.com/pret/pokefirered.git"
POKEFIRERED_COMMIT = "037335f4c725d7c9aecdac87066f2002b4bd7e14"

# Scripts that still read a retail BPRE v1.0 .gba ROM directly and are only
# invoked when the caller explicitly provides --rom.
ROM_ONLY_SCRIPTS = [
    ("firered/tools/extract_m4a_soundbank.py", "m4a_soundbank.bin (firered-gba m4a-soundbank feature)"),
    ("firered/scripts/gen_move_anim_sprites.py", "move_anim_gfx.bin / move_anim_sprites.json"),
    ("firered/scripts/extract_mail_read_assets.py", "mail_native/ read assets"),
    ("firered/scripts/extract_teachy_tm_descriptions.py", "teachy_tv_native/ TM descriptions"),
    ("firered/scripts/extract_trade_animation.py", "trade_animation.bin"),
]

# Non-official / repository-owned assets kept in git.
OWNED_PATHS = [
    "editor",
]


def ensure_pokefirered(ref: Path, allow_clone: bool) -> Path:
    if (ref / "data" / "layouts" / "layouts.json").is_file():
        return ref
    if not allow_clone:
        raise SystemExit(
            f"error: pret/pokefirered checkout not found at {ref}.\n"
            f"Pass --ref /path/to/pokefirered, set POKEFIRERED_DIR, or pass --clone "
            f"to shallow-clone commit {POKEFIRERED_COMMIT}."
        )
    ref.mkdir(parents=True, exist_ok=True)
    if not (ref / ".git").exists():
        subprocess.run(["git", "init", "-q"], cwd=ref, check=True)
        subprocess.run(["git", "remote", "add", "origin", POKEFIRERED_REPO], cwd=ref, check=True)
    print(f"Cloning {POKEFIRERED_REPO}@{POKEFIRERED_COMMIT} into {ref} ...")
    subprocess.run(
        ["git", "fetch", "--depth", "1", "origin", POKEFIRERED_COMMIT],
        cwd=ref,
        check=True,
    )
    subprocess.run(["git", "checkout", "-q", "FETCH_HEAD"], cwd=ref, check=True)
    return ref


def run_step(label: str, cmd: list[str], env: dict[str, str]) -> None:
    print(f"==> {label}")
    subprocess.run(cmd, cwd=REPO_ROOT, env=env, check=True)


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def verify_directories(rebuilt: Path, target: Path, report_path: Path | None) -> int:
    rb_files = {
        str(p.relative_to(rebuilt)): p
        for p in rebuilt.rglob("*")
        if p.is_file()
    }
    tg_files = {
        str(p.relative_to(target)): p
        for p in target.rglob("*")
        if p.is_file() and p.name != ".gitattributes"
    }

    exact: list[str] = []
    json_equiv: list[str] = []
    diff: list[str] = []
    for rel, rp in sorted(rb_files.items()):
        tp = tg_files.get(rel)
        if tp is None:
            continue
        if sha256_file(rp) == sha256_file(tp):
            exact.append(rel)
            continue
        if rp.suffix == ".json":
            try:
                if json.loads(rp.read_text()) == json.loads(tp.read_text()):
                    json_equiv.append(rel)
                    continue
            except Exception:
                pass
        diff.append(rel)

    only_rebuilt = sorted(set(rb_files) - set(tg_files))
    missing = sorted(set(tg_files) - set(rb_files))

    missing_by_top: dict[str, dict[str, float | int]] = {}
    for rel in missing:
        top = rel.split("/")[0]
        entry = missing_by_top.setdefault(top, {"files": 0, "bytes": 0})
        entry["files"] = int(entry["files"]) + 1
        entry["bytes"] = int(entry["bytes"]) + tg_files[rel].stat().st_size

    summary = {
        "rebuilt_files": len(rb_files),
        "target_files": len(tg_files),
        "exact_match": len(exact),
        "json_equivalent": len(json_equiv),
        "different": len(diff),
        "only_rebuilt": len(only_rebuilt),
        "missing_from_rebuilt": len(missing),
        "different_files": diff,
        "missing_by_top_level": dict(
            sorted(missing_by_top.items(), key=lambda kv: -int(kv[1]["bytes"]))
        ),
    }

    print(
        f"Verify summary: rebuilt={len(rb_files)} target={len(tg_files)} "
        f"exact={len(exact)} json_equiv={len(json_equiv)} "
        f"diff={len(diff)} only_rebuilt={len(only_rebuilt)} missing={len(missing)}"
    )
    if diff:
        print("Different files (up to 30):")
        for rel in diff[:30]:
            print(f"  DIFF: {rel}")
    if report_path is not None:
        report_path.parent.mkdir(parents=True, exist_ok=True)
        report_path.write_text(json.dumps(summary, indent=2) + "\n")
        print(f"Wrote verification report -> {report_path}")
    return 0 if not diff else 1


def print_gaps() -> None:
    print("Pinned upstream:")
    print(f"  {POKEFIRERED_REPO}@{POKEFIRERED_COMMIT}")
    print("\nRepository-owned paths (keep in git):")
    for p in OWNED_PATHS:
        print(f"  firered/assets/{p}/")
    print("\nScripts still requiring a retail BPRE v1.0 .gba ROM:")
    for script, desc in ROM_ONLY_SCRIPTS:
        print(f"  {script} — {desc}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument(
        "--ref",
        type=Path,
        default=Path(os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or DEFAULT_REF),
        help="Path to pret/pokefirered checkout (default: $POKEFIRERED_DIR or tmp/pokefirered)",
    )
    ap.add_argument(
        "--clone",
        action="store_true",
        help=f"Shallow-clone pret/pokefirered@{POKEFIRERED_COMMIT[:12]} into --ref if missing",
    )
    ap.add_argument(
        "--out",
        type=Path,
        default=DEFAULT_OUT,
        help="Output assets directory (default: firered/assets)",
    )
    ap.add_argument(
        "--gen-src",
        type=Path,
        help="Optional output path for generated Rust table (e.g. firered/crates/firered-data/src/maps_gen.rs)",
    )
    ap.add_argument("--boot-only", action="store_true", help="Only extract boot/ screens")
    ap.add_argument("--skip-convert", action="store_true", help="Skip running convert.py")
    ap.add_argument(
        "--missing-only",
        action="store_true",
        help="Stage into tmp/assets-rebuilt and copy only files missing from --out (never overwrite tracked files)",
    )
    ap.add_argument("--verify-against", type=Path, help="Compare --out against an existing assets dir")
    ap.add_argument("--report", type=Path, help="Optional JSON path for --verify-against report")
    ap.add_argument("--print-gaps", action="store_true", help="Print upstream pin and remaining ROM gaps")
    args = ap.parse_args()

    if args.print_gaps:
        print_gaps()
        return 0

    ref = ensure_pokefirered(args.ref.resolve(), args.clone)
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    stage = (REPO_ROOT / "tmp" / "assets-rebuilt") if args.missing_only else out
    if args.missing_only:
        stage.mkdir(parents=True, exist_ok=True)

    env = os.environ.copy()
    env["POKEFIRERED_DIR"] = str(ref)
    env["POKEFIRERED_DECOMP"] = str(ref)

    if not args.skip_convert:
        boot_cmd = [sys.executable, str(CONVERTER), "--ref", str(ref), "--out", str(stage), "--boot-only"]
        run_step("convert.py --boot-only", boot_cmd, env)
        if not args.boot_only:
            maps = json.loads(MAPS_LIST.read_text())
            cmd = [sys.executable, str(CONVERTER), "--ref", str(ref), "--out", str(stage)]
            if args.gen_src is not None:
                cmd.extend(["--gen-src", str(args.gen_src.resolve())])
            cmd.extend(maps)
            run_step(f"convert.py ({len(maps)} maps)", cmd, env)

    if args.missing_only:
        copied = 0
        skipped = 0
        for src in sorted(stage.rglob("*")):
            if not src.is_file():
                continue
            rel = src.relative_to(stage)
            dst = out / rel
            if dst.exists():
                skipped += 1
                continue
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dst)
            copied += 1
        print(f"Populated missing assets -> {out} (copied={copied}, kept_existing={skipped})")

    if args.verify_against is not None:
        return verify_directories(stage, args.verify_against.resolve(), args.report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
