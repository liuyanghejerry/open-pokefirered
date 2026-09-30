#!/usr/bin/env python3
"""M1015 —— 招式动画的**逐招扫描**：把"某一招在真机上的第 N 帧"与"端口自己的
第 N 帧"逐帧比像素，一次跑一串招式。

为什么要有它：`visual_oracle.py` 里那八张招式场景（`battle_move_anim*`）每一张
都是**手工收的**——驱动里写死一个"选招那一拍之后第几帧动画开始"的常数
（`MOVE_ANIM3_PRESS_OFFSET = 133` 之类），那个常数是拿 `stinger_probe.lua` 探针
在真机上量出来的，而它随**招式名长度**（"used MOVE!" 每字 4 帧）变，所以每加一招
都要重跑一次探针。这一片要的是"前期剧情会用的几十招"，这条通路改由真机自己的
`gAnimScriptActive`（EWRAM 0x02037EE1）划边界：

* `tools/mgba/visual.lua` 新增两条驱动命令（M1015）：
  - `waitanim <max>`：跑到这一位非零为止（停在动画自己的第一帧上）；
  - `animshots <count> <stem>`：这一位还立着就一帧一张 PNG，倒了就停，
    于是**真机那一串的帧数就是动画的帧数**。
* 端口侧：新开一场战斗，把这一招写进先制怪的招式槽（`give_pokemon … moves`，
  真机侧是 `set_move` fixture），选第 1 格，然后**逐帧**读 `battle.anim`
  （`{label, frame, terrain_x}`）并抓帧——同样是"动画还活着就抓"。

两侧的帧号对齐（`--align`）不是猜的：`--calibrate` 把**已经进过门控**的
POISON STING 场景（`battle_move_anim_sting`，动画自己的第 19 帧）用**老驱动**
（写死的 `133 + 19`）跑一遍，再拿 `waitanim` 那一串去对——对上的那个下标就钉住
"ROM 第 j 张 ↔ 端口第 j - align 帧"。

用法：

    # 1) 先对一次齐（跑完把量到的 align 记进 notes；`--align` 默认就是它）
    python3 scripts/move_anim_sweep.py --calibrate --output /tmp/m1015/calib

    # 2) 扫一串招式
    python3 scripts/move_anim_sweep.py --moves SCRATCH,GROWL,TACKLE \
        --output /tmp/m1015/sweep

    # 3) 从前一次跑出来的 savestate 复用（省约 30 秒的 setup 驱动）
    … --states /tmp/m1015/calib/states

真机（mGBA）一侧是**串行**的：一次 `visual.lua` 进程跑完清单里的每一招
（每招一个 `load` 块，招与招之间由 savestate 复位），端口一侧每招一场新战斗。

退出码：0 = 清单里每一招都逐帧 0 px；1 = 有非零（表照出，`report.json` 里
每一招都有 `worst_frame`/`diff_pixels`）。

证据目录：`--output` 下 `rom/`（真机逐帧）、`ours/`（端口逐帧）、`report.json`、
`rom_move_sweep.txt`（真机脚本）、`rom_move_sweep.log`（真机日志）。
"""

import argparse
import json
import shutil
import sys
import time
from pathlib import Path

from PIL import Image, ImageChops

sys.path.insert(0, str(Path(__file__).resolve().parent))

import visual_oracle as vo                                        # noqa: E402
from frlg import ROOT, ensure_mgba, require                       # noqa: E402

# ── 帧号对齐 ────────────────────────────────────────────────────────────
# 真机 `animshots` 的第 j 张 PNG 对上端口自己的第 `j - ALIGN` 帧（端口那一侧的
# 帧号从 1 起，`MoveAnim::tick` 先加再画；真机那一串从 `gAnimScriptActive`
# 立起来的第一帧起数）。这个数由 `--calibrate` 量出来钉住，不是"挑最小的那个"：
# 三张**已经进过门控**的招式帧（POISON STING 第 19 帧、WATER GUN 第 44 帧、
# STRING SHOT 第 138 帧）各自拿老驱动那一张当参照，去 `waitanim` 那一串里找
# 逐像素相同的那一张——三个都落在 j = 帧号 + 1 上（notes §2.2）。
ALIGN = 1

# 校准用的三个锚：(招名, 老驱动的那张是哪一帧, 生成老驱动脚本的函数)。
CALIBRATION_ANCHORS = [
    ("POISON_STING", vo.MOVE_ANIM3_FRAME, vo.rom_move_anim_sting_scene_lines),
    ("WATER_GUN", vo.MOVE_ANIM4_FRAME, vo.rom_move_anim_watergun_scene_lines),
    ("STRING_SHOT", vo.MOVE_ANIM6_FRAME, vo.rom_move_anim_stringshot_scene_lines),
]

# 真机脚本里 `waitanim` 的上限：一支动画从选招那一拍起要等的最长帧数。选招之后
# 先打一行字（每字 4 帧，最长的一招名十几个字），再建动画，所以 400 很宽裕；
# 真超了就是"这一招这一拍没跑动画"（失手 / 空挥 / 免疫），日志里会写 TIMEOUT。
WAITANIM_MAX = 400

# 每一招最多抓多少帧（`animshots` 与端口两侧同一个上限）。真机最长的那支
# （`Move_WATER_GUN` 123 帧）在这里面。
DEFAULT_MAX_FRAMES = 200

# 招名 → 招式编号 / 的 PP：都在生成好的资产里（`assets/move_anims.json` 的
# `moves[NAME] = {entry, id}`，`assets/pokedex.json` 的 `moves[].pp`）。真机侧
# `set_move 0 <id> <pp>` 要写 PP，写 0 的话这一格在 FIGHT 表里是用不了的。
_MOVE_ANIMS = json.loads((ROOT / "assets" / "move_anims.json").read_text())
_MOVE_ID = {name: row["id"] for name, row in _MOVE_ANIMS["moves"].items()}
_MOVE_PP = {m["name"]: m["pp"] for m in
            json.loads((ROOT / "assets" / "pokedex.json").read_text())["moves"]}

# ── 清单 ────────────────────────────────────────────────────────────────
# 前期剧情（m01 出门 → m11 华蓝道馆拿到徽章）真会用到的招式，按来源分三组
# （每一招的来源场景见 notes §1 的表）：
#   * 初始怪 / 对手的三只初始怪 / 它们在 7–20 级之间学到的招；
#   * 1–4 号路 + 常磐森林 + 月见山 + 24/25 号路野生的怪，按遭遇表的等级上限
#     取等级学招表；
#   * 上面这些地图里的训练家（含尼比/华蓝两个道馆的馆主）队伍。
EARLY_MOVES = [
    # 初始怪与对手（三选一的三条路）
    "SCRATCH", "GROWL", "TACKLE", "TAIL_WHIP",
    "EMBER", "METAL_CLAW", "SMOKESCREEN",
    "BUBBLE", "WITHDRAW", "WATER_GUN", "BITE",
    "LEECH_SEED", "VINE_WHIP", "POISON_POWDER", "SLEEP_POWDER", "RAZOR_LEAF",
    # 1–4 号路 / 常磐森林 / 月见山 / 24–25 号路野生
    "POISON_STING", "STRING_SHOT", "HARDEN", "ABSORB", "SWEET_SCENT",
    "LEECH_LIFE", "ASTONISH", "SUPERSONIC", "BITE",
    "QUICK_ATTACK", "SAND_ATTACK", "GUST", "PECK", "LEER",
    "SING", "POUND", "ENCORE", "DEFENSE_CURL", "TELEPORT",
    "WRAP", "THUNDER_SHOCK", "STUN_SPORE", "MUD_SPORT", "GROWTH",
    "SCRATCH", "LOW_KICK", "KARATE_CHOP", "CONFUSION",
    # 道馆（尼比：BROCK / 训练家 CAMPER LIAM；华蓝：MISTY 与两位训练家）+
    # 路上的训练家（月见山的 SUPER NERD / LASS / HIKER / ROCKET）
    "ROCK_TOMB", "BIND", "SCREECH", "WATER_PULSE", "RECOVER", "RAPID_SPIN",
    "SWIFT", "HORN_ATTACK", "WATER_SPORT", "ICICLE_SPEAR", "HORN_DRILL",
    "METAL_SOUND", "CHARGE", "HYPER_FANG", "DOUBLE_SLAP",
]


def dedupe(seq):
    seen = set()
    out = []
    for x in seq:
        if x not in seen:
            seen.add(x)
            out.append(x)
    return out


# ── `--task-coverage`：脚本点名的 visualtask，端口认得几个 ───────────────
# 「三层自检」只问脚本那一半（命令流 / SFX / decomp 一致性）与解释器的帧数，
# **没有一处**问过"这一招点名的 `createvisualtask` 端口到底有没有实现"。
# 静默丢一个 task 不会有任何报错：脚本照跑、帧数照对，只是画面上少一整块效果。
# 这一层把 `move_anim.rs` 里 `cmd_createvisualtask` 那张 dispatch 表抠出来
# （`name == "…"` 与 `name.starts_with("…")` 两种），与每一招的命令流求差。
#
# M1019：这份审计现在是**共用件** `scripts/move_anim_tasks.py`（同一份逻辑也是
# `move_animation_differential.py --selftest` 第 4 层的实现），这里只留转发，
# 好让 `--task-coverage` 这个手工入口与它原来的输出一字不变。
from move_anim_tasks import INTERPRETER, interpreter_tasks, task_coverage  # noqa: E402


# ── 真机一侧 ────────────────────────────────────────────────────────────
def rom_move_block(state, move, stem, max_frames, drive_tail, frame_cap=WAITANIM_MAX):
    """一招的真机块：`load` → `set_move` → 走到招式表 → 选第 1 格 →
    `waitanim` → `animshots`。

    `drive_tail` 是"走到招式表并选第一格"的那一串命令（`rom_moves_scene_lines
    (…)[:-4][1:]` 去掉头一行 `load`）—— 与**已经进过门控**的那八张招式场景
    逐字相同，所以这台上量到的帧号与它们可比。"""
    return [
        f"load {state}",
        # fixture 要在 state 之后（savestate 会把 party 一起恢复）、
        # 开战之前（引擎只在开战那一刻把 party 抄进 gBattleMons）。
        f"set_move 0 {_MOVE_ID[move]} {_MOVE_PP.get(move, 30)}",
        *drive_tail,
        "hold A 4",                      # 选第 1 格 = 刚写进去的那一招
        f"waitanim {frame_cap}",
        f"animshots {max_frames} {stem}",
    ]


def run_rom(work, mgba, state, moves, frames, tag="rom_move_sweep"):
    """一次 mGBA 进程跑完清单（每招一个 `load` 块）。返回每一招抓到的帧数。"""
    rom = work / "rom"
    rom.mkdir(parents=True, exist_ok=True)
    lines = []
    for mv in moves:
        # `animshots` 只写文件，不建目录（mGBA 的 screenshot 写不进去是静默
        # 失败），所以每一招的目录在这里就建好。
        (rom / mv).mkdir(parents=True, exist_ok=True)
        lines += rom_move_block(state, mv, str(rom / mv) + "/", frames,
                                rom_drive_tail(work, tag))
    log = vo.run_rom_script(work, lines, tag, mgba)
    counts = {}
    for mv in moves:
        counts[mv] = len(list(rom.glob(f"{mv}/*.png")))
    return counts, log


def rom_monprobe_block(state, move, path, frames, drive_tail,
                       frame_cap=WAITANIM_MAX):
    """`--monprobe` 的真机块：与 `rom_move_block` 逐字相同的驱动，只是把
    `animshots`（逐帧 PNG）换成 `monsprites`（逐帧 sprite 表 TSV）——**同一批帧**
    （两条命令都从 `gAnimScriptActive` 立起来那一帧起、倒了就停）。"""
    return [
        f"load {state}",
        f"set_move 0 {_MOVE_ID[move]} {_MOVE_PP.get(move, 30)}",
        *drive_tail,
        "hold A 4",
        f"waitanim {frame_cap}",
        f"monsprites {frames} {path}",
    ]


def rom_gateprobe_block(state, move, stem, frames, drive_tail, watches=(),
                        frame_cap=WAITANIM_MAX):
    """`--gateprobe`（M1023）的真机块：同一个驱动、同一批帧，把 `monsprites`
    换成 `endgates`（`Cmd_end` 四道闸的逐帧读数 + IWRAM/EWRAM 的变化字节）。"""
    tail = " " + " ".join(watches) if watches else ""
    return [
        f"load {state}",
        f"set_move 0 {_MOVE_ID[move]} {_MOVE_PP.get(move, 30)}",
        *drive_tail,
        "hold A 4",
        f"waitanim {frame_cap}",
        f"endgates {frames} {stem}{tail}",
    ]


def run_rom_gateprobe(work, mgba, state, moves, frames, watches=()):
    """每一招：`rom/<MOVE>.gates.tsv` / `.tasks.tsv` / `.delta.tsv`。"""
    (work / "rom").mkdir(parents=True, exist_ok=True)
    lines = []
    for mv in moves:
        lines += rom_gateprobe_block(state, mv, f"{work}/rom/{mv}", frames,
                                     rom_drive_tail(work, "rom_gateprobe"), watches)
    log = vo.run_rom_script(work, lines, "rom_gateprobe", mgba)
    out = {}
    for mv in moves:
        gates = work / "rom" / f"{mv}.gates.tsv"
        out[mv] = gates if gates.exists() else None
    return out, log


def run_rom_monprobe(work, mgba, state, moves, frames):
    """每一招的 sprite 表：`rom/<MOVE>.sprites.tsv`。"""
    (work / "rom").mkdir(parents=True, exist_ok=True)
    lines = []
    for mv in moves:
        lines += rom_monprobe_block(state, mv, f"{work}/rom/{mv}.sprites.tsv",
                                    frames, rom_drive_tail(work, "rom_monprobe"))
    log = vo.run_rom_script(work, lines, "rom_monprobe", mgba)
    out = {}
    for mv in moves:
        tsv = work / "rom" / f"{mv}.sprites.tsv"
        out[mv] = tsv if tsv.exists() else None
    return out, log


def read_monprobe(path):
    """一份 `monsprites` TSV → {base: {frame: {slot: row}}}，只留 x2/y2 非零或
    x/y 在场地内的行会丢掉信息，所以整表都留着。

    行尾的 `affine matrixNum pa pb pc pd`（M1029）是 sprite 自己的 OAM 旋转/缩放
    状态：`matrixNum` 指向 BIOS 写下的矩阵，四个 8.8 的数就是硬件真正采样的那个
    —— `SetSpriteRotScale` 留下的唯一痕迹。

    再往后的 `d4 d5 d6 d7`（M1032）是 `struct Sprite` 里那份 `s16 data[8]` 的
    第二半（+0x36…+0x3C），`AnimSlidingKick` 的正弦三兄弟就在这里：
    `data[5]` 是幅度、`data[6]` 是相位步进、`data[7]` 是运行的相位。

    最后两列 `subpriority` / `oamPriority`（M1040）是 `SortSprites` 排序用的那两个
    键（`gSpritePriorities[i] = subpriority | (oam.priority << 8)`），老 TSV 没有
    这两列，所以按实际列数收。"""
    import collections
    rows = collections.defaultdict(lambda: collections.defaultdict(dict))
    cols = ("frame base slot x y x2 y2 inuse invisible animCmdIndex "
            "d0 d1 d2 d3 anims affine matrixNum pa pb pc pd "
            "d4 d5 d6 d7 subpriority oamPriority").split()
    for line in Path(path).read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        vals = line.split("\t")
        head = ([int(vals[0])] + [int(vals[1], 16)]
                + [int(v) for v in vals[2:14]] + [int(vals[14], 16)])
        tail = [int(v) for v in vals[15:len(cols)]] if len(vals) > 15 else []
        rec = dict(zip(cols, head + tail))
        rows[f"{rec['base']:08X}"][rec["frame"]][rec["slot"]] = rec
    return rows


def rom_drive_tail(work, tag):
    """走到招式表并选中第 1 格的那些命令，与既有招式场景逐字相同。

    `rom_moves_scene_lines` 的尾巴是 [wait 60, shot, wait 30, shot] —— 去掉这
    四条之后是"…39 个 A 拍 → hold A 4（FIGHT）→ wait 90"，正是八张招式场景
    在选招之前走的那一段（`rom_move_anim_sting_scene_lines` 用的同一个切片）。"""
    dummy = work / f"{tag}_drive.png"
    return vo.rom_moves_scene_lines(dummy, dummy, dummy)[:-4][1:]


def rom_gated_frame(work, mgba, state, move, frame, scene_lines, tag):
    """`--calibrate` 的参照：用**老驱动**（写死的 `PRESS_OFFSET + 帧号`）跑一遍
    某招那张已经进门控的帧，返回它的 PNG 路径。"""
    png = work / "rom" / f"gate_{move}_f{frame}.png"
    lines = scene_lines(state, png, frame)
    vo.run_rom_script(work, lines, tag, mgba)
    require(png.exists(), f"calibration: the gated {move} shot is missing")
    return png


# ── 端口一侧 ────────────────────────────────────────────────────────────
def capture_port_move(work, move, frames, states=None):
    """端口侧一招：新开一场战斗 → 招式表 → 选第 1 格 → 逐帧抓 `battle.anim`。

    返回 `(帧号 → PNG, 每一帧的 label, 说明)`。帧号是端口自己的 `anim.frame`，
    与真机 `animshots` 的下标靠 `ALIGN` 对齐。

    `states` 非空时把每一帧的 `battle.anim` 整份（含 `off`/`shake`/`drawn`）
    也收进去 —— 那正是 `--monprobe` 要的"端口这一帧画在什么位移上"。"""
    from frlg import Game
    shots = work / "ours"
    shots.mkdir(parents=True, exist_ok=True)
    pngs = {}
    labels = {}
    g = Game()
    try:
        # 与既有的招式场景同一条入场（同一份 savestate 的剧情状态、同一只
        # Lv5 CHARMANDER、同样的 IV —— 让逐帧差量的是渲染不是骰子）。
        vo.rust_enter_rival_battle(g, shots, pngs, False, moves=[move, "GROWL"])
        g.tap("a")               # FIGHT
        g.step(81)               # 真机的 94 帧表间隙
        g.d.drive(["a"], frames=1)   # 选第 1 格，后面不留 idle 帧
        # 先等动画**建起来**（端口是"这一行字打完"才建，M1014），再逐帧读。
        anim = None
        for _ in range(600):
            anim = (g.st().get("battle") or {}).get("anim")
            if anim:
                break
            g.step(1)
        else:
            return pngs, labels, "no animation started"
        first = anim["frame"]
        for i in range(frames):
            st = g.st()
            anim = (st.get("battle") or {}).get("anim")
            if not anim:
                break
            if anim["frame"] != first + i:
                # 动画换了（上一支结束、下一支起来）—— 这一串到此为止。
                break
            png = shots / f"{move}_f{anim['frame']:03d}.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs[anim["frame"]] = png
            labels[anim["frame"]] = anim.get("label")
            if states is not None:
                states[anim["frame"]] = anim
            g.step(1)
        # 端口这一串从 `anim.frame == 0` 起（动画刚建起来那一帧），所以
        # first 不是 0 就说明有开头的帧没看到，如实写出来。
        note = f"first frame {first}"
        if first != 0:
            note += f" (MISSED {first} leading frame(s))"
        return pngs, labels, note
    finally:
        g.close()


# ── 逐帧差分 ────────────────────────────────────────────────────────────
def diff_px(a, b):
    """两帧的差：像素个数 + bbox（0 = 逐像素相同）。与 oracle 同一条口径
    （`vo.load` 的 5 bit/通道量化），但不做平移搜索 —— 招式动画要的就是同一
    坐标上的同一帧，允许平移会把"精灵位移"这类真差别吃掉。"""
    d = ImageChops.difference(a, b)
    r, g, bl = d.split()
    m = ImageChops.lighter(ImageChops.lighter(r, g), bl)
    hist = m.histogram()
    return sum(hist[1:]), m.getbbox()


# ── 主流程 ──────────────────────────────────────────────────────────────
def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--moves", default=",".join(dedupe(EARLY_MOVES)),
                    help="逗号分隔的招名（默认：前期剧情那一串）")
    ap.add_argument("--output", type=Path, required=True,
                    help="证据目录（必须是空的）")
    ap.add_argument("--states", type=Path,
                    help="复用一个已有跑的 states/ 目录（跳过约 30 秒的 setup）")
    ap.add_argument("--mgba", type=Path, default=vo.MGBA_HEADLESS)
    ap.add_argument("--frames", type=int, default=DEFAULT_MAX_FRAMES,
                    help="每一招最多抓多少帧")
    ap.add_argument("--align", type=int, default=ALIGN,
                    help="真机第 j 张 PNG ↔ 端口第 j-align 帧")
    ap.add_argument("--calibrate", action="store_true",
                    help="只跑三个校准锚（POISON STING / WATER GUN / STRING SHOT）："
                         "老驱动的门控帧 vs waitanim 那一串")
    ap.add_argument("--rom-only", action="store_true")
    ap.add_argument("--port-only", action="store_true")
    ap.add_argument("--task-coverage", action="store_true",
                    help="只列「清单里的招式点名的 visualtask，端口实现了几个」")
    ap.add_argument("--monprobe", action="store_true",
                    help="真机逐帧 sprite 表（`monsprites`：gSprites 的 x2/y2 与"
                         "邻居字段，外加 sprite 自己的 OAM 旋转矩阵"
                         "`affine/matrixNum/pa..pd`，M1029），把抖动与"
                         "`SetSpriteRotScale` 那几帧的**数字**读出来（M1017）")
    ap.add_argument("--gateprobe", action="store_true",
                    help="真机逐帧闸门表（`endgates`：Cmd_end 四道闸 + gTasks + "
                         "IWRAM/EWRAM 变化字节），把 monbg 任务链与 SE 播放器状态"
                         "读出来（M1023）")
    ap.add_argument("--watch", default="",
                    help="`--gateprobe` 每帧额外读的 u32 地址（逗号分隔的十六进制）")
    args = ap.parse_args()

    if args.task_coverage:
        want = dedupe([m.strip() for m in args.moves.split(",") if m.strip()])
        for mv in want:
            require(mv in _MOVE_ID, f"unknown move {mv}")
        covered, missing = task_coverage(set(want))
        print(f"清单里用到的 visualtask：实现 {covered} 处，缺失 "
              f"{sum(len(v) for v in missing.values())} 处 / "
              f"{len(missing)} 个名字（影响 "
              f"{len({m for v in missing.values() for m in v})} 招）")
        for t in sorted(missing):
            print(f"  {t:42} {','.join(sorted(set(missing[t])))}")
        return 0

    output = args.output
    require(not output.exists() or not any(output.iterdir()),
            "--output 必须是一个空目录（证据不覆盖）")
    output.mkdir(parents=True, exist_ok=True)
    mgba = ensure_mgba(args.mgba)

    moves = dedupe([m.strip() for m in args.moves.split(",") if m.strip()])
    for mv in moves:
        require(mv in _MOVE_ID, f"unknown move {mv}")
    if args.calibrate:
        moves = [mv for mv, _, _ in CALIBRATION_ANCHORS]

    # savestate：优先用 --states 指的（同一份指纹下的产物），否则现造。
    states = output / "states"
    if args.states is not None:
        states.mkdir(parents=True, exist_ok=True)
        for p in Path(args.states).glob("*.ss1"):
            shutil.copy(p, states / p.name)
        require((states / "battle_oaks_lab_rival.ss1").exists(),
                f"{args.states} 里没有 battle_oaks_lab_rival.ss1")
    if not (output / "rom.gba").exists():
        shutil.copy(vo.ROM_SRC, output / "rom.gba")
    if not (states / "bedroom.ss1").exists():
        vo.build_rom_states(output, mgba, log=print)
    state = states / "battle_oaks_lab_rival.ss1"

    report = {"moves": moves, "align": args.align, "frames_cap": args.frames,
              "started": time.strftime("%Y-%m-%d %H:%M:%S")}
    started = time.monotonic()

    # ── 真机闸门探针（M1023）：Cmd_end 四道闸 + gTasks + 变化字节 ──
    if args.gateprobe:
        watches = [w.strip() for w in args.watch.split(",") if w.strip()]
        print(f"[gateprobe] dumping {len(moves)} move(s)…", flush=True)
        paths, log = run_rom_gateprobe(output, mgba, state, moves, args.frames,
                                       watches)
        report["gateprobe"] = {mv: (str(p) if p else None)
                               for mv, p in sorted(paths.items())}
        for mv in moves:
            p = paths[mv]
            if p is None:
                print(f"{mv}: no dump")
                continue
            for line in Path(p).read_text().splitlines():
                print(f"{mv} {line}")
        report["finished"] = time.strftime("%Y-%m-%d %H:%M:%S")
        report["elapsed_s"] = round(time.monotonic() - started, 1)
        (output / "report.json").write_text(
            json.dumps(report, indent=2, sort_keys=True) + "\n")
        print(f"[gateprobe] done in {report['elapsed_s']}s", flush=True)
        return 0

    # ── 真机内存探针（M1017）：只读 sprite 表，不抓帧 ──
    if args.monprobe:
        print(f"[monprobe] dumping {len(moves)} move(s)…", flush=True)
        paths, log = run_rom_monprobe(output, mgba, state, moves, args.frames)
        probe = {}
        probe_rot = {}
        for mv in moves:
            p = paths[mv]
            if p is None:
                print(f"{mv}: no dump")
                continue
            tbl = read_monprobe(p)
            probe[mv] = {}
            probe_rot[mv] = {}
            for base, frames in sorted(tbl.items()):
                moving = {}
                for f, slots in frames.items():
                    for slot, rec in slots.items():
                        if rec["x2"] or rec["y2"]:
                            moving.setdefault(slot, {})[f] = (rec["x2"], rec["y2"],
                                                              rec["x"], rec["y"])
                # 只打印真的在动的槽（x2/y2 变过）
                for slot, series in sorted(moving.items()):
                    vals = {v[:2] for v in series.values()}
                    if len(vals) < 2:
                        continue
                    print(f"{mv} base {base} slot {slot}: "
                          f"x={list(series.values())[0][2]} "
                          f"y={list(series.values())[0][3]}")
                    for f in sorted(series):
                        print(f"    f{f:>3}  x2={series[f][0]:>4} y2={series[f][1]:>4}")
                    probe.setdefault(mv, {}).setdefault(base, {})[str(slot)] = {
                        str(f): list(series[f][:2]) for f in sorted(series)}
                # 旋转通道（M1029）：凡是 sprite 的 OAM 矩阵不是单位阵的帧都打出来
                # —— `pa..pd` 就是硬件采样的那个矩阵，`matrixNum` 是它借的号。
                rotated = {}
                for f, slots in frames.items():
                    for slot, rec in slots.items():
                        if not rec.get("affine"):
                            continue
                        if (rec["pa"], rec["pb"], rec["pc"], rec["pd"]) == (0, 0, 0, 0):
                            continue
                        if (rec["pa"], rec["pb"], rec["pc"], rec["pd"]) == (256, 0, 0, 256):
                            continue
                        rotated.setdefault(slot, {})[f] = (rec["matrixNum"], rec["pa"],
                                                           rec["pb"], rec["pc"],
                                                           rec["pd"])
                for slot, series in sorted(rotated.items()):
                    print(f"{mv} base {base} slot {slot} OAM matrix (rot/scale):")
                    for f in sorted(series):
                        mn, pa, pb, pc, pd = series[f]
                        print(f"    f{f:>3}  matrixNum={mn:>2} pa={pa:>5} pb={pb:>5} "
                              f"pc={pc:>5} pd={pd:>5}  (c>>3={pc >> 3 if pc >= 0 else -((-pc) >> 3)})")
                    probe_rot.setdefault(mv, {}).setdefault(base, {})[str(slot)] = {
                        str(f): list(series[f]) for f in sorted(series)}
        # 端口那一侧：同一批帧上**渲染器实际用的位移**（`battle.anim.off`），
        # 以及它的两个分量（脚本的 ShakeMon 家族 / Lunge 的 lag 值）。
        port_probe = {}
        if not args.rom_only:
            for mv in moves:
                print(f"[monprobe/port] {mv}…", flush=True)
                states = {}
                pngs, labels, note = capture_port_move(output, mv, args.frames,
                                                       states=states)
                port_probe[mv] = {str(k): v for k, v in sorted(states.items())}
        report["monprobe"] = probe
        report["monprobe_rot"] = probe_rot
        report["monprobe_port"] = port_probe
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(f"Report: {output / 'report.json'}")
        return 0


    # ── 真机 ──
    if not args.port_only:
        print(f"[rom] driving {len(moves)} move(s)…", flush=True)
        t0 = time.monotonic()
        counts, log = run_rom(output, mgba, state, moves, args.frames)
        report["rom_seconds"] = round(time.monotonic() - t0, 1)
        report["rom_frames"] = counts
        (output / "rom_frames.json").write_text(json.dumps(counts, indent=2))
        print(f"[rom] done in {report['rom_seconds']}s: "
              + ", ".join(f"{m}={counts[m]}" for m in moves), flush=True)
    else:
        counts = json.loads((output / "rom_frames.json").read_text())

    # ── 校准 ──
    if args.calibrate:
        calib = {}
        for idx, (mv, frame, scene_lines) in enumerate(CALIBRATION_ANCHORS):
            gate = rom_gated_frame(output, mgba, state, mv, frame, scene_lines,
                                   f"rom_calib_gated_{idx}")
            gimg = vo.load(gate)
            rows = [(int(p.stem), *diff_px(gimg, vo.load(p)))
                    for p in sorted((output / "rom" / mv).glob("*.png"))]
            zero = [j for j, px, _ in rows if px == 0]
            calib[mv] = {"gated_frame": str(gate), "gated_is_port_frame": frame,
                         "zero_indices": zero,
                         "implied_align": sorted({j - frame for j in zero}),
                         "series": [{"rom_index": j, "px": px,
                                     "bbox": list(bbox) if bbox else None}
                                    for j, px, bbox in rows]}
            print(f"[calib] {mv}: the gated frame (port frame {frame}) is at "
                  f"rom index {zero} -> align {sorted({j - frame for j in zero})}")
            for j, px, bbox in rows:
                if px == 0 or abs(j - frame) <= 2:
                    print(f"    rom #{j:>3}  {px:>6} px  bbox={bbox}")
        report["calibration"] = calib
        report["align"] = sorted({a for c in calib.values()
                                  for a in c["implied_align"]})
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(f"Report: {output / 'report.json'}")
        return 0

    # ── 端口 + 差分 ──
    results = {}
    for mv in moves:
        entry = {"rom_frames": counts.get(mv, 0)}
        if not args.rom_only:
            print(f"[port] {mv}…", flush=True)
            pngs, labels, note = capture_port_move(output, mv, args.frames)
            entry["port_frames"] = len(pngs)
            entry["port_note"] = note
            entry["port_labels"] = sorted({v for v in labels.values() if v})
        # 端口那一串的最后一张（`rom_frames` 比它长的尾巴都拿它当参照：
        # "尾部这 6 帧是不是与端口最后那张同一幅画"——是的话就是脚本长度的
        # 记账差，不是画面差）。
        last_port = pngs[max(pngs)] if pngs else None
        last_img = vo.load(last_port) if last_port else None
        frames = []
        for j in range(entry["rom_frames"]):
            rp = output / "rom" / mv / f"{j:03d}.png"
            if not rp.exists():
                break
            port_frame = j - args.align
            if port_frame < 0:
                frames.append({"rom": j, "port": None, "px": None,
                               "bbox": None, "note": "before the port series"})
                continue
            op = pngs.get(port_frame) if not args.rom_only else None
            if op is None or not Path(op).exists():
                row = {"rom": j, "port": None, "px": None, "bbox": None,
                       "note": "after the port's last frame"}
                if last_img is not None:
                    px, bbox = diff_px(vo.load(rp), last_img)
                    row["px_vs_port_last"] = px
                    row["bbox_vs_port_last"] = list(bbox) if bbox else None
                frames.append(row)
                continue
            px, bbox = diff_px(vo.load(rp), vo.load(op))
            frames.append({"rom": j, "port": port_frame, "px": px,
                           "bbox": list(bbox) if bbox else None,
                           "label": labels.get(port_frame)})
        entry["frames"] = frames
        gated = [f for f in frames if f["px"] is not None]
        entry["worst_frame"] = max(gated, key=lambda f: f["px"], default=None)
        entry["total_px"] = sum(f["px"] for f in gated)
        entry["n_compared"] = len(gated)
        results[mv] = entry
    report["results"] = results
    report["wall_seconds"] = round(time.monotonic() - started, 1)
    (output / "report.json").write_text(json.dumps(report, indent=2))

    # ── 表 ──
    print(f"\n{'move':16}{'rom':>5}{'port':>6}{'cmp':>5}{'worst':>7}{'at':>5}"
          f"{'total':>8}  bbox / note")
    for mv in moves:
        e = results[mv]
        w = e["worst_frame"] or {}
        bbox = w.get("bbox")
        print(f"{mv:16}{e['rom_frames']:>5}{e.get('port_frames', 0):>6}"
              f"{e['n_compared']:>5}{w.get('px', '-'):>7}{w.get('rom', '-'):>5}"
              f"{e['total_px']:>8}  {bbox} {e.get('port_note', '')}")
    bad = [mv for mv in moves if (results[mv]["worst_frame"] or {}).get("px")]
    print(f"\n{len(moves) - len(bad)}/{len(moves)} moves frame-exact; "
          f"non-zero: {','.join(bad) if bad else '-'}")
    print(f"Report: {output / 'report.json'}  ({report['wall_seconds']}s)")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
