#!/usr/bin/env python3
"""visual_diff.py — 像素级截图对比（M280）。

firered 引擎截图 vs 官方 ROM（mGBA）截图的定位/度量工具：
逐像素容差、16x16 最差块统计、并排图与热力图工件。
全过退出 0，超容差退出 1，用法/IO 错误退出 2（可接脚本与 CI）。

用法:
  python3 visual_diff.py A.png B.png [--tol 0] [--amplify 16] [--artifacts DIR]
  python3 visual_diff.py --scene pallet_smoke    # 配对 tools/compare/out/<scene>/
  python3 visual_diff.py --all                   # 扫描 out/ 下全部场景

配对约定（见 docs/DEBUG_PROTOCOL.md "像素级截图对比"节）：
ours_NNN.png 与 rom_NNN.png 按后缀 NNN 配对。
"""

import argparse
import json
import re
import sys
from pathlib import Path

from PIL import Image

W, H = 240, 160  # GBA 原生分辨率（不符仅警告，不判错）
BLOCK = 16       # 分块统计边长

HERE = Path(__file__).resolve().parent
OUT_ROOT = HERE / "out"


def load_rgb(path):
    img = Image.open(path).convert("RGB")
    if img.size != (W, H):
        print(f"warning: {path.name}: {img.size[0]}x{img.size[1]} != {W}x{H}",
              file=sys.stderr)
    return img


def pair_tag(a_path, b_path):
    """工件命名：同后缀 NNN 用 NNN，否则用双 stem。"""
    ma = re.search(r"(\d+)$", a_path.stem)
    mb = re.search(r"(\d+)$", b_path.stem)
    if ma and mb and ma.group(1) == mb.group(1):
        return ma.group(1).zfill(3)
    return f"{a_path.stem}__{b_path.stem}"


def diff_pair(a_path, b_path, tol, amplify, artifacts_dir=None):
    a, b = load_rgb(a_path), load_rgb(b_path)
    if a.size != b.size:
        print(f"error: size mismatch {a_path} {a.size} vs {b_path} {b.size}",
              file=sys.stderr)
        return None
    pa, pb = a.load(), b.load()
    w, h = a.size
    npx = w * h
    mismatch = 0
    total_delta = 0
    max_delta = 0
    heat = Image.new("L", (w, h))
    ph = heat.load()
    bw, bh = (w + BLOCK - 1) // BLOCK, (h + BLOCK - 1) // BLOCK
    block_bad = [[0] * bw for _ in range(bh)]
    for y in range(h):
        for x in range(w):
            ra, ga, ba = pa[x, y]
            rb, gb, bb = pb[x, y]
            d = max(abs(ra - rb), abs(ga - gb), abs(ba - bb))
            total_delta += d
            if d > max_delta:
                max_delta = d
            if d > tol:
                mismatch += 1
                block_bad[y // BLOCK][x // BLOCK] += 1
                ph[x, y] = min(255, d * amplify)
    worst_bx, worst_by, worst_n = 0, 0, -1
    for by in range(bh):
        for bx in range(bw):
            if block_bad[by][bx] > worst_n:
                worst_bx, worst_by, worst_n = bx, by, block_bad[by][bx]
    result = {
        "pair": f"{a_path.name} vs {b_path.name}",
        "match_pct": round(100.0 * (npx - mismatch) / npx, 3),
        "mean_delta": round(total_delta / npx, 3),
        "max_delta": max_delta,
        "mismatch_px": mismatch,
        "worst_block": {"x": worst_bx * BLOCK, "y": worst_by * BLOCK,
                        "bad_px": worst_n},
        "pass": mismatch == 0,
    }
    if artifacts_dir is not None and mismatch:
        tag = pair_tag(a_path, b_path)
        # 并排图：A | 2px 分隔 | B
        sbs = Image.new("RGB", (w * 2 + 2, h), (64, 64, 64))
        sbs.paste(a, (0, 0))
        sbs.paste(b, (w + 2, 0))
        sbs_path = artifacts_dir / f"diff_{tag}_sbs.png"
        sbs.save(sbs_path)
        heat_path = artifacts_dir / f"diff_{tag}_heat.png"
        heat.save(heat_path)
        result["artifacts"] = [str(sbs_path), str(heat_path)]
    return result


def pairs_in_dir(d):
    """收集 (ours, rom) 配对；返回 pairs, missing(缺 rom), orphans(缺 ours)。"""
    pairs, missing, orphans = [], [], []
    for o in sorted(d.glob("ours_*.png")):
        r = d / o.name.replace("ours_", "rom_", 1)
        if r.exists():
            pairs.append((o, r))
        else:
            missing.append(r.name)
    for r in sorted(d.glob("rom_*.png")):
        o = d / r.name.replace("rom_", "ours_", 1)
        if not o.exists():
            orphans.append(r.name)
    return pairs, missing, orphans


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("images", nargs="*", help="两张 PNG（单对模式）")
    ap.add_argument("--scene", help="场景名（tools/compare/out/<scene>/）")
    ap.add_argument("--all", action="store_true", help="扫描 out/ 全部场景")
    ap.add_argument("--tol", type=int, default=0, help="逐像素通道容差（默认 0）")
    ap.add_argument("--amplify", type=int, default=16,
                    help="热力图放大系数（默认 16）")
    ap.add_argument("--artifacts", type=Path, default=None,
                    help="工件输出目录（默认与第一张图同目录）")
    ap.add_argument("--json", action="store_true", help="仅输出 JSON")
    args = ap.parse_args()

    pairs = []
    errors = []
    if len(args.images) == 2:
        pairs = [(Path(args.images[0]), Path(args.images[1]))]
    elif len(args.images) != 0:
        errors.append("单对模式需要恰好两张 PNG")
    elif args.scene:
        d = OUT_ROOT / args.scene
        if not d.is_dir():
            errors.append(f"场景目录不存在: {d}")
        else:
            pairs, missing, orphans = pairs_in_dir(d)
            errors += [f"缺 ROM 侧截图: {m}" for m in missing]
            errors += [f"ROM 侧多余截图(无 ours 配对): {o}" for o in orphans]
    elif args.all:
        for d in sorted(OUT_ROOT.iterdir()) if OUT_ROOT.is_dir() else []:
            if not d.is_dir():
                continue
            pairs_d, missing, orphans = pairs_in_dir(d)
            if not pairs_d and not missing:
                continue
            pairs += pairs_d
            errors += [f"[{d.name}] 缺 ROM 侧截图: {m}" for m in missing]
            errors += [f"[{d.name}] ROM 侧多余截图: {o}" for o in orphans]
    else:
        errors.append("需要两张 PNG、--scene NAME 或 --all 之一")

    if errors:
        for e in errors:
            print(f"error: {e}", file=sys.stderr)
        sys.exit(2)

    results, any_fail = [], False
    for a_path, b_path in pairs:
        art = args.artifacts if args.artifacts is not None else a_path.parent
        r = diff_pair(a_path, b_path, args.tol, args.amplify, art)
        if r is None:
            sys.exit(2)
        results.append(r)
        if not r["pass"]:
            any_fail = True

    if args.json:
        print(json.dumps(results, ensure_ascii=False, indent=2))
    else:
        for r in results:
            wb = r["worst_block"]
            if r["pass"]:
                print(f"PASS {r['pair']}: 100% match (tol {args.tol})")
            else:
                print(f"FAIL {r['pair']}: {r['match_pct']}% match, "
                      f"max d{r['max_delta']}, mean {r['mean_delta']}, "
                      f"worst block @({wb['x']},{wb['y']}) {wb['bad_px']}px bad"
                      + (f" -> {' '.join(r['artifacts'])}" if "artifacts" in r else ""))
        total = len(results)
        print(f"{total - sum(1 for r in results if not r['pass'])}/{total} "
              f"pairs pass (tol {args.tol})")

    sys.exit(1 if any_fail else 0)


if __name__ == "__main__":
    main()
