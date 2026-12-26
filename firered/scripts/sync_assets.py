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
    subprocess.run(["git", "config", "core.autocrlf", "false"], cwd=ref, check=True)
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
        p.relative_to(rebuilt).as_posix(): p
        for p in rebuilt.rglob("*")
        if p.is_file()
    }
    tg_files = {
        p.relative_to(target).as_posix(): p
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


def run_extra_extractors(ref: Path, out: Path, env: dict[str, str], missing_only: bool) -> int:
    """Run verified pure-pret extractors that write directly into firered/assets."""
    if out.resolve() != DEFAULT_OUT.resolve():
        print("Skipping extra extractors (they write to firered/assets directly).")
        return 0

    def needs(outputs: list[str]) -> bool:
        if not missing_only:
            return True
        return any(not (out / rel).exists() for rel in outputs)

    r = str(ref)
    scripts = FIRERED_ROOT / "scripts"
    conv = FIRERED_ROOT / "tools" / "firered-asset-converter"

    # Order matters: extract_fronts.py generates battle_fronts.json before
    # extract_backs.py; object_graphics.json must exist before object_* scripts;
    # convert.py outputs (maps/TrainerTower_*F) must exist before extract_tower_layouts.py.
    steps: list[tuple[str, list[str], list[str]]] = [
        ("extract_fronts.py", [sys.executable, str(conv / "extract_fronts.py"), r, "--out", str(out)], [
            "battle_fronts.bin", "battle_fronts.json", "unown_fronts.bin",
        ]),
        ("convert.extract_move_anim_bgs", [
            sys.executable, "-c",
            f"import sys, pathlib; sys.path.insert(0, {str(conv)!r}); import convert; "
            f"convert.extract_move_anim_bgs(pathlib.Path({r!r}), pathlib.Path({str(out)!r}))",
        ], [
            "move_anim_bgs.bin", "move_anim_bgs.json",
            "move_anim_bgs_indexed.bin", "move_anim_bgs_screen.bin",
        ]),
        ("extract_backs.py", [sys.executable, str(conv / "extract_backs.py"), r], [
            "battle_backs.bin", "battle_backs.json", "unown_backs.bin", "unown_backs.json",
        ]),
        ("extract_battle_yes_no_cursor.py", [sys.executable, str(conv / "extract_battle_yes_no_cursor.py"), r], [
            "battle_yes_no_cursor.bin",
        ]),
        ("extract_spinda_spots.py", [sys.executable, str(conv / "extract_spinda_spots.py"), r], [
            "spinda_front_indices.bin", "spinda_palette.bin", "spinda_spots.bin",
        ]),
        ("extract_summary_star.py", [sys.executable, str(conv / "extract_summary_star.py"), r], [
            "summary_shiny_star.bin",
        ]),
        ("extract_mon_markings.py", [sys.executable, str(conv / "extract_mon_markings.py"), "--ref", r, "--out", str(out)], [
            "mon_markings/combo.bin",
        ]),
        ("extract_map_layouts.py", [sys.executable, str(conv / "extract_map_layouts.py"), "--ref", r], [
            "map_layouts/blocks.bin", "map_layouts/table.json",
        ]),
        ("extract_object_graphics.py", [sys.executable, str(scripts / "extract_object_graphics.py"), r], [
            "object_graphics.json",
        ]),
        ("extract_object_animations.py", [sys.executable, str(scripts / "extract_object_animations.py"), r], [
            "object_animations.json",
        ]),
        ("extract_object_inanimate.py", [sys.executable, str(scripts / "extract_object_inanimate.py"), r], [
            "object_inanimate.json",
        ]),
        ("extract_object_subsprites.py", [sys.executable, str(scripts / "extract_object_subsprites.py"), r], [
            "object_subsprites.json", "object_base_oam.json",
        ]),
        ("extract_object_visibility.py", [sys.executable, str(scripts / "extract_object_visibility.py"), "--decomp", r], [
            "object_dimensions.json",
        ]),
        ("extract_object_pictures.py", [sys.executable, str(scripts / "extract_object_pictures.py"), r], [
            "object_pictures.bin", "object_pictures.json",
        ]),
        ("extract_field_shadows.py", [sys.executable, str(scripts / "extract_field_shadows.py"), r], [
            "field_effects/shadow_metadata.json",
            "field_effects/shadow_small.bin",
            "field_effects/shadow_medium.bin",
            "field_effects/shadow_large.bin",
            "field_effects/shadow_extra_large.bin",
        ]),
        ("extract_ground_graphics.py", [sys.executable, str(scripts / "extract_ground_graphics.py"), "--source", r], [
            "field_effects/sand_footprints.bin",
            "field_effects/bike_tire_tracks.bin",
            "field_effects/hot_springs_water.bin",
            "field_effects/tracks_by_graphics.bin",
            "weather/fog_horizontal.bin",
            "weather/default.gbapal",
        ]),
        ("extract_emoticons.py", [sys.executable, str(scripts / "extract_emoticons.py"), r], [
            "field_effects/emoticons.bin", "field_effects/emoticons.json",
        ]),
        ("extract_battle_records.py", [sys.executable, str(scripts / "extract_battle_records.py"), r], [
            "battle_records/palette.gbapal",
            "battle_records/text_palette.gbapal",
            "battle_records/tilemap.bin",
            "battle_records/tiles.4bpp",
        ]),
        ("extract_flags.py", [sys.executable, str(scripts / "extract_flags.py"), r], ["flags.json"]),
        ("extract_vars.py", [sys.executable, str(scripts / "extract_vars.py"), r], ["vars.json"]),
        ("extract_game_stats.py", [sys.executable, str(scripts / "extract_game_stats.py"), r], ["game_stats.json"]),
        ("extract_ingame_trades.py", [sys.executable, str(scripts / "extract_ingame_trades.py"), r], ["ingame_trades.json"]),
        ("extract_local_ids.py", [sys.executable, str(scripts / "extract_local_ids.py"), r], ["local_ids.json"]),
        ("extract_movements.py", [sys.executable, str(scripts / "extract_movements.py"), r], ["movements.json"]),
        ("extract_multichoice.py", [sys.executable, str(scripts / "extract_multichoice.py"), r], ["multichoice.json"]),
        ("extract_std_strings.py", [sys.executable, str(scripts / "extract_std_strings.py"), r], ["std_strings.json"]),
        ("extract_tutor_learnsets.py", [sys.executable, str(scripts / "extract_tutor_learnsets.py"), r], ["tutor_learnsets.json"]),
        ("extract_texts.py", [sys.executable, str(scripts / "extract_texts.py"), r], ["text/lines.json"]),
        ("extract_object_scripts.py", [sys.executable, str(scripts / "extract_object_scripts.py"), r], [
            "scripts/objects.json",
            "scripts/triggers.json",
            "scripts/map_scripts.json",
            "scripts/map_references.json",
            "scripts/specials.json",
        ]),
        ("extract_seagallop.py", [sys.executable, str(scripts / "extract_seagallop.py"), r], [
            "seagallop/destinations.json",
            "seagallop/eb_tilemap.bin",
            "seagallop/ferry.bin",
            "seagallop/ferry_pal.bin",
            "seagallop/wake.bin",
            "seagallop/water.bin",
            "seagallop/water_pal.bin",
            "seagallop/wb_tilemap.bin",
        ]),
        ("extract_tower_data.py", [sys.executable, str(scripts / "extract_tower_data.py"), r], [
            "trainer_tower.json", "trainer_tower_music.json", "trainer_tower_speech.json",
        ]),
        ("extract_tower_graphics.py", [sys.executable, str(scripts / "extract_tower_graphics.py"), r], [
            "trainer_tower_graphics.json",
        ]),
        ("extract_tower_layouts.py", [sys.executable, str(scripts / "extract_tower_layouts.py"), r], [
            "trainer_tower_layouts.json",
        ]),
        ("extract_trainer_common.py", [sys.executable, str(scripts / "extract_trainer_common.py"), r], [
            "trainer_common_native/trainer_battle.inc",
            "trainer_common_native/encounter-music.json",
            "trainer_common_native/provenance.json",
        ]),
        ("extract_native_rematches.py", [sys.executable, str(scripts / "extract_native_rematches.py"), r], [
            "native_rematches.json",
        ]),
        ("gen_battle_transitions.py", [sys.executable, str(scripts / "gen_battle_transitions.py"), r], [
            "battle_transitions/sliding_pokeball.bin",
            "battle_transitions/grid_square.bin",
            "battle_transitions/big_pokeball.bin",
            "battle_transitions/big_pokeball_tilemap.bin",
        ]),
        ("gen_evolution_assets.py", [sys.executable, str(scripts / "gen_evolution_assets.py"), "--ref", r, "--out", str(out)], [
            "evolution/bg_map1.bin",
            "evolution/bg_map2.bin",
            "evolution/bg_pal.bin",
            "evolution/bg_tiles.bin",
            "evolution/black_pal.bin",
            "evolution/sparkle_pal.bin",
            "evolution/sparkle_tile.bin",
        ]),
        ("gen_item_icons.py", [sys.executable, str(scripts / "gen_item_icons.py"), r], [
            "item_icons.bin", "item_icons.json",
        ]),
        ("gen_tmhm_learnsets.py", [sys.executable, str(scripts / "gen_tmhm_learnsets.py"), r], [
            "tmhm_learnsets.json",
        ]),
        ("gen_move_anims.py", [sys.executable, str(scripts / "gen_move_anims.py")], [
            "move_anims.json",
        ]),
    ]

    ran = 0
    for label, cmd, outputs in steps:
        if needs(outputs):
            run_step(label, cmd, env)
            ran += 1
    print(f"Extra pure-pret extractors complete (ran={ran}, skipped_present={len(steps) - ran})")
    return ran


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
    ap.add_argument("--skip-extra", action="store_true", help="Skip extra pure-pret extractors")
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
    env["PYTHONUTF8"] = "1"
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

    if not args.skip_extra and not args.boot_only:
        run_extra_extractors(ref, out, env, args.missing_only)

    if args.verify_against is not None:
        return verify_directories(stage, args.verify_against.resolve(), args.report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
