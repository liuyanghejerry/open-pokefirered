#!/usr/bin/env python3
"""Title-screen comparison — the ROM's title vs the Rust TitleScreen.

The port's title runs the ROM's own startup first (`CB2_InitTitleScreen` →
`Task_TitleScreenMain`'s scenes: the sprite flash, the box art's greyed palette
fading in, the two sweeps), and only then the settled screen. Both tiers are
compared against the ROM itself, captured through the headless driver — there
is no checked-in reference frame.

* startup tier — boot frames inside that startup (1465 is the ROM's first
  filled frame, the flash's own; the box art's palette lands its full grey on
  1598). The port is captured with `--boot --frames`, which addresses the whole
  chain by boot frame, and every one of these must match exactly;
* restart tier — **gated**. `Task_TitleScreenTimer` (src/title_screen.c:431-438)
  counts 2700 frames of VBlank and then hands the screen to
  `TITLESCREENSCENE_RESTART` — fade to black, BGM stop, twenty frames, and
  `CB2_InitCopyrightScreenAfterTitleScreen` from the notice again. The ROM is
  captured as one burst from `RESTART_SCAN`, the port one CLI run a frame. The
  ember field is alive until the fade, and the ROM's scan drifts there (M843:
  a repeated index every ~19 frames), so each side finds *its own* X (the fade's
  first step) and W (the copyright's first frame) and the frames from W on are
  compared one by one and must match; the fade's own steps are reported (their
  levels and their five-frame spacing) rather than gated (the embers' phase is
  the settled tier's business);
* settled tier — the drifting ember particles and the slash sprite are a field
  whose phase the port does not reproduce, so single frames are compared as
  medians of nine frames (which is also how the port's baked plate was made)
  and the residue is *reported* rather than gated, as the plate's own milestone
  did. The settled art under it is the plate, unchanged;
* settled_frames tier — **gated**. The ember field itself, frame by frame: the
  ROM's scan index swallows a frame every ~19 (M843's drift; M855's memory
  probe shows the sprite callbacks do not run on it), so each side drops the
  frames identical to their predecessor and the two content timelines are
  compared one for one. The gate is the window's total difference against
  `SETTLED_MAX_PER_FRAME` (the reference is ~9 px a frame; a wrong draw order
  is 28 and a one-frame misalignment 4100), with every non-zero frame listed
  in the report.

  python3 scripts/title_compare.py --output ../tmp/title-cmp
  python3 scripts/title_compare.py --output ../tmp/title-cmp --rom-boot 2200

Exit 1 only when a gated tier differs or a capture fails.
"""
import argparse
import json
import statistics
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ROOT, ensure_mgba, require

# 默认值；`main()` 里会过一遍 `frlg.ensure_mgba()`（缺了就照
# tools/mgba/headless.c 现编，编不出来报错退出）。
MGBA = MGBA_HEADLESS
ROM_BIN = Path("/Users/liuyanghe02/develop/open-pokefirered/assets/1636 - Pokemon Fire Red (U)(Squirrels).gba")
# Boot frames of the startup the port must match frame for frame: the flash's
# first and last visible rows, the black stretch, one frame either side of each
# of the fade's eleven-frame steps, and the window's whole sweep — the border's
# 24-px reveal (1643-1652), the ten-frame hold, the copyright line's slide
# (1663-1673) and the frames either side of both. The frame the run scene takes
# over on (1726) is the last of them: from there the settled plate and its
# embers are the settled tier's business.
STARTUP_FRAMES = [
    1465, 1470, 1476, 1480, 1484, 1488, 1489, 1500, 1510, 1520, 1521, 1526, 1532, 1537, 1543,
    1548, 1554, 1559, 1565, 1570, 1576, 1581, 1587, 1592, 1598, 1603, 1610, 1620, 1630, 1642,
    1643, 1645, 1648, 1652, 1655, 1660, 1662, 1663, 1664, 1666, 1668, 1670, 1672, 1673, 1674,
    1680, 1690, 1694, 1700, 1710, 1720, 1726,
]
# (restart) 计时到点那一段的扫描窗口：真机的淡黑第一格在 4169、版权页第一帧 4348
# （量出来的），两端各留一截。
RESTART_SCAN = (4090, 4400)
# (restart) 从版权页第一帧起逐帧门控的帧数：那一段没有精灵（`SetUpCopyrightScreen`
# 的 `ResetSpriteData` 把余烬清了），所以可以要求 0 像素。
RESTART_GATED_FRAMES = 24
# (restart) 判"淡黑起跳"的落差：整屏均值掉这么多算一格（真机每格掉 ~10）。
RESTART_STEP_DROP = 4.0
# (settled) 余烬期的扫描窗口与对齐：ROM 的扫描索引每隔 ~19 帧会吞掉一帧（M843 的
# "漂移"；M855 用内存探针证实那一帧里**精灵回调没跑**，是 ROM 自己慢了半拍），所以
# 两端各自把"与上一帧完全相同"的帧去掉，剩下的内容帧逐帧比。锚点是 M851 那条
# 整链的 -2（端口帧 = ROM 标签 - 2），门控的是整段**总差**。
# 窗口挑在**余烬期之内**（第一条焰苗之外）：那里每一帧的内容都在动，所以"与上一帧
# 完全相同"只可能是 ROM 吞掉的那一帧 —— 开机那几拍的静态 dwell 也是完全相同的帧，
# 但它们**照样在工作**，混进来会把两端的内容序号错开。1740 起、1860 止：多抓几拍
# 覆盖两次吞帧。
SETTLED_SCAN = (1740, 1860)
SETTLED_ANCHOR = -2
# 定标（M855，窗口 1740..1860）：对齐之后每帧平均 ~9 px（整段 1074/116），残差集中在
# 每次 ROM 吞帧之后的那两三帧（精灵回调比任务慢一拍，端口只有一个时钟）与闪烁/斩击
# 的单帧事件上；而**画错顺序**（M855 修掉的那个 bug）是 28 px/帧、**错一帧**是
# 4100 px/帧 —— 12 px/帧 这个界把"对"和"错"分开一到两个数量级。单帧残差逐条列在
# report 的 non_zero 里，不藏。
SETTLED_MAX_PER_FRAME = 12
# (restart) "版权页第一帧"的整屏均值下限（版权页起手是整片白）。
RESTART_WHITE_MEAN = 250.0
# (restart) 端口侧"第二遍 == 第一遍"采样的开机帧：版权页（含淡入淡出）、GF 幕、
# 开场电影的头尾、标题屏启动幕的头尾与安定之后的几帧（余烬也在内）。
RESTART_REPLAY_FRAMES = [
    12, 20, 40, 90, 130, 158, 170, 175, 200, 260, 300, 500, 600, 700, 706, 750,
    900, 1100, 1300, 1450, 1466, 1476, 1600, 1726, 1800, 2200,
]
# 开机那一路在版权页之前的那几帧（`BOOTUP_FRAMES`，屏幕上还是 `PLTT[0]` 的白）。
BOOTUP_FRAMES = 11


def q(path):
    return Image.open(path).convert("RGB").point(lambda v: (v >> 3) << 3)


def diff_px(a, b):
    d = ImageChops.difference(a, b)
    return sum(1 for p in d.getdata() if p != (0, 0, 0))


def rom_shot(frame, png):
    """One ROM frame through the headless driver (`wait` + `shot`)."""
    sidecar = ROOT / "tools" / "mgba" / "visual_script.txt"
    script = png.with_suffix(".txt")
    script.write_text(f"wait {frame}\nshot {png}\n")
    sidecar.write_text(f"{script}\n{png.with_suffix('.log')}\n")
    rom = png.parent / "rom.gba"
    if not rom.exists():
        import shutil

        shutil.copy(ROM_BIN, rom)
    subprocess.run(
        [str(MGBA), str(rom), "visual.lua"],
        cwd=str(ROOT / "tools" / "mgba"),
        check=True,
        capture_output=True,
        timeout=300,
    )
    require(png.exists(), f"no ROM frame at {frame}")


def port_shot(frame, png):
    """One port frame, addressed by boot frame (`--boot` runs the whole chain
    and then the title's own startup)."""
    subprocess.run(
        [
            str(ROOT / "target" / "release" / "firered-app"),
            "--screenshot",
            str(png),
            "--boot",
            "--frames",
            str(frame),
        ],
        cwd=str(ROOT),
        check=True,
        capture_output=True,
        timeout=120,
    )
    require(png.exists(), f"no port frame at {frame}")


def rom_burst(lo, hi, out, tag, rom):
    """`wait lo` then one `wait 0; shot` a frame to `hi` — one mGBA run for a
    whole window (`shot` walks a frame itself, so each shot is the label after
    the last)."""
    pngs = [out / f"rom_{tag}_{L}.png" for L in range(lo, hi + 1)]
    if all(p.exists() for p in pngs):
        return pngs
    if not rom.exists():
        import shutil

        shutil.copy(ROM_BIN, rom)
    sidecar = ROOT / "tools" / "mgba" / "visual_script.txt"
    script = out / f"{tag}.txt"
    log = out / f"{tag}.log"
    lines = [f"wait {lo}"]
    for p in pngs:
        lines += ["wait 0", f"shot {p}"]
    script.write_text("\n".join(lines) + "\n")
    sidecar.write_text(f"{script}\n{log}\n")
    subprocess.run(
        [str(MGBA), str(rom), "visual.lua"],
        cwd=str(ROOT / "tools" / "mgba"),
        check=True,
        capture_output=True,
        timeout=900,
    )
    require(all(p.exists() for p in pngs), f"the {tag} burst is incomplete")
    return pngs


def frame_mean(png):
    """The frame's whole-screen mean luma: enough to see a fade step land."""
    im = Image.open(png).convert("RGB")
    px = im.get_flattened_data()
    return sum(sum(c) for c in px) / (len(px) * 3)


def fade_start(means):
    """The first label whose screen dimmed: `RESTART` 的淡黑第一格
    (`BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 0x10, RGB_BLACK)`)."""
    labels = sorted(means)
    for L in labels:
        if L - 1 in means and means[L - 1] - means[L] >= RESTART_STEP_DROP:
            return L
    return None


def first_white(means, after):
    """The copyright's first frame: the screen comes up as a flat white
    (`PLTT[0] = RGB_WHITE` until `LoadCopyrightGraphics`' palette lands)."""
    for L in sorted(means):
        if L > after and means[L] >= RESTART_WHITE_MEAN:
            return L
    return None


def fade_steps(means, start):
    """淡黑的八格：从 `start`（第一格）起、到整屏全黑为止，每帧落差 ≥ 4 的那些帧，
    连同落地后的均值 —— `BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 0x10, RGB_BLACK)`
    （每格 5 帧：`delay = 3` 的 `delayCounter` 三帧 + `objPaletteToggle` 的两趟）。
    版权页那一头的白→灰不在这里（它在全黑之后）。"""
    steps = []
    for L in sorted(means):
        if L < start:
            continue
        if L - 1 in means and means[L - 1] - means[L] >= RESTART_STEP_DROP:
            steps.append((L, round(means[L], 1)))
            if means[L] < 2.0:
                break
    return steps


def median_image(paths):
    """Per-pixel median of same-sized RGB frames (the ember field cancels)."""
    ims = [q(p) for p in paths]
    w, h = ims[0].size
    data = [im.tobytes() for im in ims]
    out = bytearray(w * h * 3)
    n = len(data)
    for i in range(w * h * 3):
        out[i] = statistics.median(data[k][i] for k in range(n))
    return Image.frombytes("RGB", (w, h), bytes(out))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path, default=SCRATCH_ROOT / "title-cmp")
    ap.add_argument("--rom-boot", type=int, default=2200,
                    help="boot frame of the settled title (the median's centre)")
    ap.add_argument("--span", type=int, default=4,
                    help="frames either side of --rom-boot in the median")
    ap.add_argument("--startup-frames", default=",".join(str(f) for f in STARTUP_FRAMES),
                    help="boot frames of the startup to compare frame for frame")
    ap.add_argument("--skip-startup", action="store_true")
    ap.add_argument("--skip-settled", action="store_true")
    ap.add_argument("--skip-settled-frames", action="store_true",
                    help="跳过余烬期的逐帧门控（那一段要抓 130 帧两边）")
    ap.add_argument("--skip-restart", action="store_true")
    args = ap.parse_args()
    # M871: /tmp 里的 mGBA 驱动缺失就现编（`frlg.ensure_mgba`）。
    global MGBA
    MGBA = ensure_mgba()
    out = args.output
    out.mkdir(parents=True, exist_ok=True)

    report = {"tiers": {}, "verdict": "pass"}
    failures = 0

    if not args.skip_startup:
        startup = {}
        for frame in [int(f) for f in str(args.startup_frames).split(",") if f.strip()]:
            rom_png = out / f"rom_boot_{frame}.png"
            ours_png = out / f"ours_boot_{frame}.png"
            if not rom_png.exists():
                rom_shot(frame, rom_png)
            port_shot(frame, ours_png)
            n = diff_px(q(rom_png), q(ours_png))
            startup[str(frame)] = n
            if n:
                failures += 1
            panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
            panel.paste(Image.open(rom_png).convert("RGB"), (0, 0))
            panel.paste(Image.open(ours_png).convert("RGB"), (250, 0))
            heat = ImageChops.difference(q(rom_png), q(ours_png)).convert("L")
            panel.paste(
                Image.merge("RGB", (heat, Image.new("L", heat.size, 0), Image.new("L", heat.size, 0))),
                (500, 0),
            )
            panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST).save(
                out / f"cmp_boot_{frame}.png"
            )
        report["tiers"]["startup"] = startup
        print(json.dumps({"startup": startup}))

    if not args.skip_restart:
        # 标题屏静置 2700 帧之后的"演示循环"（`TITLESCREENSCENE_RESTART` →
        # `CB2_InitCopyrightScreenAfterTitleScreen`）。这一段要横跨余烬期，ROM 的
        # 扫描索引在那儿会漂（M843），所以两侧各自找自己的 X（淡黑第一格）与
        # W（版权页第一帧），从 W 起逐帧门控；淡黑那八格只报数。
        lo, hi = RESTART_SCAN
        rom_pngs = rom_burst(lo, hi, out, "restart", out / "rom.gba")
        rom_means = {L: frame_mean(p) for L, p in zip(range(lo, hi + 1), rom_pngs)}
        port_dir = out / "port_restart"
        port_dir.mkdir(parents=True, exist_ok=True)
        port_means = {}
        for L in range(lo, hi + 1):
            png = port_dir / f"ours_{L}.png"
            if not png.exists():
                port_shot(L, png)
            port_means[L] = frame_mean(png)

        rom_x = fade_start(rom_means)
        ours_x = fade_start(port_means)
        require(rom_x is not None, "ROM 侧没找到淡黑的第一格（看看 rom_restart.log）")
        require(ours_x is not None, "端口侧没找到淡黑的第一格")
        rom_w = first_white(rom_means, rom_x)
        ours_w = first_white(port_means, ours_x)
        require(
            rom_w is not None and ours_w is not None,
            "两端没找到版权页的白屏（淡黑之后整屏转白的那一帧）",
        )
        rom_steps = fade_steps(rom_means, rom_x)
        ours_steps = fade_steps(port_means, ours_x)
        tier = {
            "rom_x": rom_x,
            "ours_x": ours_x,
            "rom_white": rom_w,
            "ours_white": ours_w,
            "label_drift": rom_w - ours_w,
            "rom_fade_to_white": rom_w - rom_x,
            "ours_fade_to_white": ours_w - ours_x,
            "rom_steps": rom_steps,
            "ours_steps": ours_steps,
            "note": "ROM 的扫描索引在余烬期会漂（M843：每 ~19 帧吞一帧），"
            "所以淡黑第一格/版权页首帧两端各记各的；`label_drift` = 版权页那一头的"
            "标号差，也就是这一段累计的重复索引数",
        }
        # 淡黑那八格：两边的**帧距**都该是 5（`delay = 3` 的 4 帧 + `objPaletteToggle`
        # 的另一半），谁多一帧就是相位错。电平（均值）逐格报出来。
        rom_gaps = [b[0] - a[0] for a, b in zip(rom_steps, rom_steps[1:])]
        ours_gaps = [b[0] - a[0] for a, b in zip(ours_steps, ours_steps[1:])]
        tier["rom_step_gaps"] = rom_gaps
        tier["ours_step_gaps"] = ours_gaps
        require(
            len(rom_steps) == len(ours_steps) == 8,
            f"淡黑的格子数不对：ROM {len(rom_steps)}、端口 {len(ours_steps)}",
        )
        require(
            all(g == 5 for g in ours_gaps),
            f"端口那八格不是每 5 帧一格：{ours_gaps}",
        )
        require(
            all(5 <= g <= 7 for g in rom_gaps),
            f"ROM 那八格的帧距超出 5..7（漂移之外的差）：{rom_gaps}",
        )
        # 从版权页第一帧起逐帧门控 —— 这一段没有精灵（`ResetSpriteData`）。
        for k in range(RESTART_GATED_FRAMES):
            rom_png = out / f"rom_restart_{rom_w + k}.png"
            ours_png = port_dir / f"ours_{ours_w + k}.png"
            require(rom_png.exists() and ours_png.exists(), f"第 {k} 帧的两边截图缺一张")
            n = diff_px(q(rom_png), q(ours_png))
            tier[str(k)] = {"rom_label": rom_w + k, "ours_frame": ours_w + k, "diff_px": n}
            if n:
                failures += 1
            if k < 4:
                panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
                panel.paste(Image.open(rom_png).convert("RGB"), (0, 0))
                panel.paste(Image.open(ours_png).convert("RGB"), (250, 0))
                heat = ImageChops.difference(q(rom_png), q(ours_png)).convert("L")
                panel.paste(
                    Image.merge("RGB", (heat, Image.new("L", heat.size, 0), Image.new("L", heat.size, 0))),
                    (500, 0),
                )
                panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST).save(
                    out / f"cmp_restart_{k:02d}.png"
                )
        # 第二遍 == 第一遍（端口侧）：`SetMainCallback2` 会把 `gMain.state` 归零，
        # 每一屏都从自己的状态 0 重来 —— 版权页、GF 幕、开场电影、标题屏的启动幕
        # 与安定的标题（含余烬：`TitleScreen_srand(…, 30840)` 也是新造的）都该和
        # 开机那一路一模一样。位移 = 两侧版权页第一帧之差：开机那一路版权页自己
        # 的第 1 帧是第 12 帧（前面 `BOOTUP_FRAMES` = 11 帧开机初始化）。
        shift = ours_w - (BOOTUP_FRAMES + 1)
        replay = {}
        for f in RESTART_REPLAY_FRAMES:
            a = out / f"ours_boot_{f}.png"
            if not a.exists():
                port_shot(f, a)
            b = port_dir / f"ours_{f + shift}.png"
            if not b.exists():
                port_shot(f + shift, b)
            n = diff_px(q(a), q(b))
            replay[str(f)] = n
            if n:
                failures += 1
        tier["replay"] = replay
        tier["replay_shift"] = shift
        report["tiers"]["restart"] = tier
        print(
            json.dumps(
                {
                    "restart": {
                        "rom_x": rom_x,
                        "ours_x": ours_x,
                        "rom_white": rom_w,
                        "ours_white": ours_w,
                        "label_drift": rom_w - ours_w,
                        "fade_to_white": [rom_w - rom_x, ours_w - ours_x],
                        "steps": [len(rom_steps), len(ours_steps)],
                        "step_gaps": [rom_gaps, ours_gaps],
                        "step_means": [[s[1] for s in rom_steps], [s[1] for s in ours_steps]],
                        "worst_frame_diff": max(
                            tier[str(k)]["diff_px"] for k in range(RESTART_GATED_FRAMES)
                        ),
                        "replay_shift": shift,
                        "replay_worst": max(replay.values()),
                    }
                }
            )
        )

    if not args.skip_settled_frames:
        # 余烬期逐帧门控：先把两端的"重复帧"去掉（ROM 的漂移帧 + 两边的静态段），
        # 再逐帧比。ROM 一发连拍、端口一帧一次 CLI。
        lo, hi = SETTLED_SCAN
        rom_pngs = rom_burst(lo, hi, out, "settled_frames", out / "rom.gba")
        port_dir = out / "port_settled"
        port_dir.mkdir(parents=True, exist_ok=True)

        def distinct(pngs):
            seq, prev = [], None
            for p in pngs:
                im = Image.open(p).convert("RGB")
                if prev is None or ImageChops.difference(im, prev).getbbox() is not None:
                    seq.append(p)
                prev = im
            return seq

        rom_seq = distinct(rom_pngs)
        # 端口帧 = ROM 标签 + 某个常数（M851 那条整链的 -2），但"哪一帧是内容帧"
        # 两端各数各的，所以锚点由**内容**定：在 SETTLED_ANCHOR 附近找那一帧，谁的
        # 差是 0 谁就是 X（只许找 ±3，找不到就报错 —— 这一层不吞相位错）。
        anchor, first = None, None
        for off in range(SETTLED_ANCHOR - 1, SETTLED_ANCHOR + 4):
            cand = port_dir / f"ours_{lo + off}.png"
            if not cand.exists():
                port_shot(lo + off, cand)
            d = diff_px(q(rom_seq[0]), q(cand))
            if d == 0:
                anchor, first = off, cand
                break
        require(
            anchor is not None,
            "锚点那一帧两边找不到同一张图（±3 内没有 0 像素的端口帧）—— "
            "这一段的对齐假设不成立了",
        )
        for L in range(lo, hi + 1):
            png = port_dir / f"ours_{L + anchor}.png"
            if not png.exists():
                port_shot(L + anchor, png)
        port_seq = distinct(
            [port_dir / f"ours_{L + anchor}.png" for L in range(lo, hi + 1)]
        )
        n = min(len(rom_seq), len(port_seq))
        require(n >= 60, f"内容帧太少：ROM {len(rom_seq)}、端口 {len(port_seq)}")
        total, worst, bad = 0, 0, []
        for i in range(n):
            d = diff_px(q(rom_seq[i]), q(port_seq[i]))
            total += d
            worst = max(worst, d)
            if d:
                bad.append(
                    {
                        "rom": rom_seq[i].stem.split("_")[-1],
                        "ours": port_seq[i].stem.split("_")[-1],
                        "diff_px": d,
                    }
                )
        report["tiers"]["settled_frames"] = {
            "rom_scan": [lo, hi],
            "anchor_offset": anchor,
            "rom_dupes": len(rom_pngs) - len(rom_seq),
            "ours_dupes": (hi - lo + 1) - len(port_seq),
            "frames_compared": n,
            "total_diff_px": total,
            "worst_frame_px": worst,
            "non_zero": bad,
            "note": "两端的重复帧（ROM 的漂移帧与静态段）先去掉再逐帧比；"
            "门控的是整段总差，单帧残差逐条列在 non_zero 里",
        }
        if total > SETTLED_MAX_PER_FRAME * n:
            failures += 1
        print(json.dumps({"settled_frames": report["tiers"]["settled_frames"]}))

    if not args.skip_settled:
        # The settled title, embers and all: nine frames a side, medianed.
        rom_frames, ours_frames = [], []
        for k in range(9):
            frame = args.rom_boot - args.span * 4 + k * args.span
            rom_png = out / f"rom_settled_{frame}.png"
            ours_png = out / f"ours_settled_{frame}.png"
            if not rom_png.exists():
                rom_shot(frame, rom_png)
            port_shot(frame, ours_png)
            rom_frames.append(rom_png)
            ours_frames.append(ours_png)
        rom_med = median_image(rom_frames)
        ours_med = median_image(ours_frames)
        rom_med.save(out / "rom_title.png")
        ours_med.save(out / "ours_title.png")
        n = diff_px(rom_med, ours_med)
        report["tiers"]["settled"] = {
            "median_frames": len(rom_frames), "diff_px": n,
            "note": "the settling frames' own ember/slash phase; reported, not gated",
        }
        # A single pair, for the record: the ember phase differs by design.
        single = diff_px(q(out / f"rom_settled_{args.rom_boot}.png"),
                         q(out / f"ours_settled_{args.rom_boot}.png"))
        report["tiers"]["settled_single_frame"] = {
            "boot": args.rom_boot, "diff_px": single,
            "note": "the ember field's own phase; reported, not gated",
        }
        panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
        panel.paste(rom_med, (0, 0))
        panel.paste(ours_med, (250, 0))
        heat = ImageChops.difference(rom_med, ours_med).convert("L")
        panel.paste(
            Image.merge("RGB", (heat, Image.new("L", heat.size, 0), Image.new("L", heat.size, 0))),
            (500, 0),
        )
        panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST).save(out / "cmp_title.png")
        print(json.dumps({"settled": report["tiers"]["settled"],
                          "settled_single_frame": report["tiers"]["settled_single_frame"]}))

    report["verdict"] = "pass" if failures == 0 else "fail"
    (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"verdict: {report['verdict']}")
    return int(report["verdict"] != "pass")


if __name__ == "__main__":
    sys.exit(main())
