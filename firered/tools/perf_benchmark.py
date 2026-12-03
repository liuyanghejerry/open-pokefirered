#!/usr/bin/env python3
"""Record, summarize, and gate `open-pokefirered` CPU, heap, struct-layout, and GBA-budget benchmarks.

Usage:
  python3 firered/tools/perf_benchmark.py record --output firered/perf-baseline.json --markdown tmp/perf-report.md
  python3 firered/tools/perf_benchmark.py compare --baseline firered/perf-baseline.json --candidate tmp/perf-candidate.json
  python3 firered/tools/perf_benchmark.py report --input firered/perf-baseline.json
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
MANIFEST_PATH = REPO_ROOT / "firered" / "Cargo.toml"

REQUIRED_WORKLOADS = (
    "overworld_idle_pallet",
    "overworld_walk_connection",
    "single_battle_turn_anim",
    "double_battle_turn_anim",
    "ui_pokedex_browse",
    "ui_party_summary_flip",
    "ui_bag_pocket_switch",
    "ui_pc_storage_browse",
)


def validate_report(data: dict[str, Any]) -> None:
    if data.get("schema_version") != 1:
        raise ValueError(f"unexpected schema_version: {data.get('schema_version')!r}")
    for top in ("gba_hardware_reference", "process_memory", "struct_layout", "cold_boot", "workloads", "save_serialization"):
        if top not in data:
            raise ValueError(f"missing top-level key: {top}")
    workloads = data["workloads"]
    for name in REQUIRED_WORKLOADS:
        if name not in workloads:
            raise ValueError(f"missing workload: {name}")
        w = workloads[name]
        if int(w.get("frames", 0)) <= 0:
            raise ValueError(f"workload {name} has non-positive frame count: {w.get('frames')}")
        for phase in ("update", "draw", "combined_frame"):
            if phase not in w or "p50_us" not in w[phase]:
                raise ValueError(f"workload {name} missing {phase}.p50_us")


def render_markdown(data: dict[str, Any]) -> str:
    validate_report(data)
    lines: list[str] = []
    proc = data["process_memory"]
    gba = data["gba_hardware_reference"]

    lines.append("# `open-pokefirered` 性能、内存与 GBA 硬件预算基准报告")
    lines.append("")
    lines.append(
        f"- **全局峰值堆内存**: `{proc['global_peak_heap_bytes']:,} B` (`{proc['global_peak_heap_bytes'] / (1024 * 1024):.2f} MiB`) "
        f"| **常驻堆内存**: `{proc['final_live_heap_bytes']:,} B` (`{proc['final_live_heap_bytes'] / (1024 * 1024):.2f} MiB`) "
        f"| **进程峰值 RSS (`VmHWM`)**: `{proc.get('vm_hwm_kib') or 'N/A'} KiB`"
    )
    lines.append(
        f"- **GBA 硬件红线对照**: CPU `{gba['cycles_per_frame_59_73hz']:,} cycles/frame` (59.73 Hz) | "
        f"EWRAM `256 KiB` | IWRAM `32 KiB` | VRAM `96 KiB` | ROM `<= 32 MiB` | Flash Save `128 KiB`"
    )
    lines.append("")

    lines.append("## 1. 核心结构体尺寸对照（Inline Struct Layout）")
    lines.append("")
    lines.append("| 类型 | 尺寸 (Bytes) | 对齐 | 占 GBA 256 KiB EWRAM 比例 | 可否放入 8 KiB IWRAM 栈 |")
    lines.append("| --- | ---: | ---: | ---: | :---: |")
    for row in data["struct_layout"]:
        fits = "是" if row["fits_gba_iwram_32k_stack"] else "否"
        lines.append(
            f"| `{row['type']}` | `{row['size_bytes']:,}` | `{row['align_bytes']}` | "
            f"`{row['pct_of_gba_ewram_256k']:.1f}%` | {fits} |"
        )
    lines.append("")

    lines.append("## 2. 冷启动与资源表加载拆解（Cold Boot Phases）")
    lines.append("")
    lines.append("| 阶段 | 耗时 (µs) | 分配次数 | 总分配字节 | 峰值净增堆内存 (MiB) | 净常驻堆内存 (MiB) |")
    lines.append("| --- | ---: | ---: | ---: | ---: | ---: |")
    for phase_name, pdata in data["cold_boot"]["phases"].items():
        al = pdata["alloc"]
        lines.append(
            f"| `{phase_name}` | `{pdata['wall_us']:,.1f}` | `{al['alloc_count']:,}` | "
            f"`{al['bytes_allocated_total']:,}` | `{al['peak_delta_bytes'] / (1024 * 1024):.2f}` | "
            f"`{al['net_retained_bytes'] / (1024 * 1024):.2f}` |"
        )
    lines.append("")

    lines.append("## 3. 逐帧逻辑更新与软件渲染基准（60 Hz Frame Workloads）")
    lines.append("")
    lines.append("| 场景 | 帧数 | `update` p50 (µs) | `draw` p50 (µs) | 单帧合计 p50 / p95 (µs) | 单帧分配次数 | 单帧分配字节 | 估算 ARM7 周期/帧 (占预算%) |")
    lines.append("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    for name in REQUIRED_WORKLOADS:
        w = data["workloads"][name]
        u = w["update"]
        d = w["draw"]
        c = w["combined_frame"]
        lines.append(
            f"| `{name}` | `{w['frames']}` | `{u['p50_us']:.1f}` | `{d['p50_us']:.1f}` | "
            f"`{c['p50_us']:.1f}` / `{c['p95_us']:.1f}` | `{c['allocs_per_iter']:.1f}` | "
            f"`{c['bytes_allocated_per_iter']:,}` | "
            f"`{c['est_arm7_cycles_mean']:,}` (`{c['est_gba_frame_budget_pct']:.1f}%`) |"
        )
    lines.append("")

    audio = data.get("audio_mixer", {})
    if "desktop_web_48000hz" in audio:
        lines.append("## 4. 软件 PCM 音频混音器开销（BGM + Cry + 双声道立体声 SE）")
        lines.append("")
        lines.append("| 采样率配置 | 每帧采样点 | 单帧混音 p50 / p95 (µs) | 单帧分配字节 | 估算 ARM7 周期/帧 (占预算%) |")
        lines.append("| --- | ---: | ---: | ---: | ---: |")
        for key in ("desktop_web_48000hz", "gba_native_13379hz"):
            entry = audio[key]
            m = entry["mix_frame"]
            lines.append(
                f"| `{key}` (`{entry['device_rate_hz']} Hz`) | `{entry['samples_per_60hz_frame']}` | "
                f"`{m['p50_us']:.1f}` / `{m['p95_us']:.1f}` | `{m['bytes_allocated_per_iter']:,}` | "
                f"`{m['est_arm7_cycles_mean']:,}` (`{m['est_gba_frame_budget_pct']:.1f}%`) |"
            )
        lines.append("")

    lines.append("## 5. 存档序列化与反序列化对比（JSON vs 原生 128 KiB GBA `.sav`）")
    lines.append("")
    lines.append("| 存档规模 & 格式 | 产物大小 (Bytes) | 序列化 p50 (µs) | 反序列化 p50 (µs) | 序列化分配字节 | 峰值临时堆增量 (KiB) |")
    lines.append("| --- | ---: | ---: | ---: | ---: | ---: |")
    for tier_key, tier_label in (("early_game_1mon", "初期存档 (1 宝可梦)"), ("late_game_300_boxed_mons", "后期满盒 (6 同行 + 300 入盒)")):
        tier = data["save_serialization"][tier_key]
        for fmt_key, fmt_label in (("json", "JSON (`SaveState`)"), ("gba_sav_128k", "原生 GBA `.sav` (`128 KiB`)")):
            f = tier[fmt_key]
            lines.append(
                f"| {tier_label} · {fmt_label} | `{f['payload_bytes']:,}` | "
                f"`{f['serialize']['p50_us']:.1f}` | `{f['deserialize']['p50_us']:.1f}` | "
                f"`{f['serialize']['bytes_allocated_per_iter']:,}` | `{f['peak_heap_delta_bytes'] / 1024.0:.1f}` |"
            )
    lines.append("")
    return "\n".join(lines)


def compare_reports(
    baseline: dict[str, Any],
    candidate: dict[str, Any],
    max_time_pct: float,
    time_floor_us: float,
    max_alloc_pct: float,
    max_struct_pct: float,
) -> tuple[bool, list[str]]:
    validate_report(baseline)
    validate_report(candidate)
    issues: list[str] = []

    base_structs = {r["type"]: int(r["size_bytes"]) for r in baseline["struct_layout"]}
    cand_structs = {r["type"]: int(r["size_bytes"]) for r in candidate["struct_layout"]}
    for ty, b_sz in base_structs.items():
        if ty not in cand_structs or b_sz == 0:
            continue
        c_sz = cand_structs[ty]
        limit = int(round(b_sz * (1.0 + max_struct_pct / 100.0))) + 64
        if c_sz > limit:
            issues.append(f"struct `{ty}` grew beyond budget: {b_sz} B -> {c_sz} B (limit {limit} B)")

    for name in REQUIRED_WORKLOADS:
        bw = baseline["workloads"][name]["combined_frame"]
        cw = candidate["workloads"][name]["combined_frame"]

        b_p50 = float(bw["p50_us"])
        c_p50 = float(cw["p50_us"])
        allowed_p50 = max(b_p50 * (1.0 + max_time_pct / 100.0), b_p50 + time_floor_us)
        if c_p50 > allowed_p50:
            issues.append(
                f"workload `{name}` combined p50_us regressed: {b_p50:.2f} µs -> {c_p50:.2f} µs (allowed <= {allowed_p50:.2f} µs)"
            )

        b_bytes = int(bw["bytes_allocated_per_iter"])
        c_bytes = int(cw["bytes_allocated_per_iter"])
        allowed_bytes = int(round(b_bytes * (1.0 + max_alloc_pct / 100.0))) + 256
        if c_bytes > allowed_bytes:
            issues.append(
                f"workload `{name}` per-frame heap bytes regressed: {b_bytes} B -> {c_bytes} B (allowed <= {allowed_bytes} B)"
            )

        if "ewram_160k_violations" in baseline["workloads"][name] and "ewram_160k_violations" in candidate["workloads"][name]:
            b_viol = int(baseline["workloads"][name]["ewram_160k_violations"])
            c_viol = int(candidate["workloads"][name]["ewram_160k_violations"])
            if c_viol > b_viol:
                issues.append(
                    f"workload `{name}` ewram_160k_violations regressed: {b_viol} -> {c_viol}"
                )

    b_phases = baseline.get("cold_boot", {}).get("phases", {})
    c_phases = candidate.get("cold_boot", {}).get("phases", {})
    for phase_key in ("map_registry_load_all", "firered_game_new"):
        if phase_key in b_phases and phase_key in c_phases:
            b_ret = int(b_phases[phase_key]["alloc"]["net_retained_bytes"])
            c_ret = int(c_phases[phase_key]["alloc"]["net_retained_bytes"])
            allowed_ret = int(round(b_ret * (1.0 + max_alloc_pct / 100.0))) + 16384
            if c_ret > allowed_ret:
                issues.append(
                    f"cold_boot `{phase_key}` net_retained_bytes regressed: {b_ret:,} B -> {c_ret:,} B (allowed <= {allowed_ret:,} B)"
                )

    b_peak = int(baseline["process_memory"]["global_peak_heap_bytes"])
    c_peak = int(candidate["process_memory"]["global_peak_heap_bytes"])
    allowed_peak = int(round(b_peak * (1.0 + max_alloc_pct / 100.0))) + 65536
    if c_peak > allowed_peak:
        issues.append(
            f"global_peak_heap_bytes regressed: {b_peak:,} B -> {c_peak:,} B (allowed <= {allowed_peak:,} B)"
        )

    return (len(issues) == 0, issues)


def cmd_record(args: argparse.Namespace) -> int:
    out_path = Path(args.output).resolve()
    out_path.parent.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.setdefault("SDL_AUDIODRIVER", "dummy")
    cmd = [
        "cargo",
        "run",
        "--manifest-path",
        str(MANIFEST_PATH),
        "--release",
        "-p",
        "firered-app",
        "--features",
        "audio-mixer",
        "--example",
        "perf_bench",
        "--",
        "--pretty",
        "--output",
        str(out_path),
    ]
    subprocess.run(cmd, cwd=REPO_ROOT, env=env, check=True)
    data = json.loads(out_path.read_text(encoding="utf-8"))
    md = render_markdown(data)
    if args.markdown:
        md_path = Path(args.markdown).resolve()
        md_path.parent.mkdir(parents=True, exist_ok=True)
        md_path.write_text(md + "\n", encoding="utf-8")
    print(md)
    return 0


def cmd_report(args: argparse.Namespace) -> int:
    data = json.loads(Path(args.input).read_text(encoding="utf-8"))
    md = render_markdown(data)
    if args.markdown:
        md_path = Path(args.markdown).resolve()
        md_path.parent.mkdir(parents=True, exist_ok=True)
        md_path.write_text(md + "\n", encoding="utf-8")
    print(md)
    return 0


def cmd_compare(args: argparse.Namespace) -> int:
    baseline = json.loads(Path(args.baseline).read_text(encoding="utf-8"))
    candidate = json.loads(Path(args.candidate).read_text(encoding="utf-8"))
    ok, issues = compare_reports(
        baseline=baseline,
        candidate=candidate,
        max_time_pct=args.max_time_regression_pct,
        time_floor_us=args.time_floor_us,
        max_alloc_pct=args.max_alloc_regression_pct,
        max_struct_pct=args.max_struct_regression_pct,
    )
    if ok:
        print("PERF GATE PASS: all struct sizes, heap allocations, and frame timings within budget.")
        return 0
    print(f"PERF GATE FAIL ({len(issues)} regression(s)):", file=sys.stderr)
    for issue in issues:
        print(f"  - {issue}", file=sys.stderr)
    return 1


def build_parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest="subcommand", required=True)

    rec = sub.add_parser("record", help="Build and run release perf_bench and save JSON")
    rec.add_argument("--output", "-o", required=True, help="Output JSON path")
    rec.add_argument("--markdown", help="Optional Markdown summary output path")
    rec.set_defaults(func=cmd_record)

    rep = sub.add_parser("report", help="Render Markdown summary from existing JSON")
    rep.add_argument("--input", "-i", required=True, help="Input JSON path")
    rep.add_argument("--markdown", help="Optional Markdown summary output path")
    rep.set_defaults(func=cmd_report)

    cmp_p = sub.add_parser("compare", help="Compare candidate JSON against baseline JSON")
    cmp_p.add_argument("--baseline", required=True, help="Baseline JSON path")
    cmp_p.add_argument("--candidate", required=True, help="Candidate JSON path")
    cmp_p.add_argument("--max-time-regression-pct", type=float, default=25.0)
    cmp_p.add_argument("--time-floor-us", type=float, default=25.0)
    cmp_p.add_argument("--max-alloc-regression-pct", type=float, default=5.0)
    cmp_p.add_argument("--max-struct-regression-pct", type=float, default=2.0)
    cmp_p.set_defaults(func=cmd_compare)
    return ap


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
