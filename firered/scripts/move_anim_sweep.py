#!/usr/bin/env python3
"""在大木研究所的劲敌战中选择招式，逐帧对照美版火红 ROM 与共享游戏引擎。

原版读取 gAnimScriptActive、出手者和实际招式。复刻读取 battle.anim，保留
启动至结束的全部连续帧。自然之力在此场地实际使用高速星星。两侧完整结束、
帧数相同且同编号的每个 RGB555 像素一致，整招才通过。

从仓库根目录运行，可用 --states 复用 visual_oracle.py --setup-only 生成的 states。

    python3 firered/scripts/move_anim_sweep.py --rom "assets/Pokemon - Fire Red.GBA" \
        --moves SCRATCH,STRING_SHOT,NATURE_POWER --output tmp/move-comparison

--align 控制 report.json 里供诊断的偏移对照，--calibrate 使用历史定点校准它。
--rom-only 和 --port-only 验证单侧采样的完整性。--monprobe 与 --gateprobe 在原版
记录精灵或任务状态。完整对照发现画面差异、缺帧、错招或截断时返回非零。
--screen-and-gates 在同一帧采样画面和任务计数，也可复用含 gates.tsv 的原版录像。
--sync-entry-rng 仅用于隔离随机粒子问题。在第一帧同步一次原版 RNG，随后逐帧检查状态。
"""

import argparse
import csv
import hashlib
import json
import shutil
import sys
import tempfile
import time
from collections import Counter
from contextlib import ExitStack
from dataclasses import asdict, dataclass
from pathlib import Path

from PIL import Image, ImageChops

sys.path.insert(0, str(Path(__file__).resolve().parent))

import visual_oracle as vo                                        # noqa: E402
import frlg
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

# Nature Power prints a second message before Swift in Oak's Lab. Captures
# must reach the animation's falling edge even for long moves such as Eruption.
WAITANIM_MAX = 1200
DEFAULT_MAX_FRAMES = 1200

# 招名 → 招式编号 / 的 PP：都在生成好的资产里（`assets/move_anims.json` 的
# `moves[NAME] = {entry, id}`，`assets/pokedex.json` 的 `moves[].pp`）。真机侧
# `set_move 0 <id> <pp>` 要写 PP，写 0 的话这一格在 FIGHT 表里是用不了的。
_MOVE_ANIMS = json.loads((ROOT / "assets" / "move_anims.json").read_text())
_MOVE_ID = {name: row["id"] for name, row in _MOVE_ANIMS["moves"].items()}
_ITEM_ID = {item["name"]: index for index, item in enumerate(json.loads((ROOT / "assets/items.json").read_text()))}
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


def lab_animation(move, setup_turn=None):
    # sNaturePowerMoves[BATTLE_TERRAIN_BUILDING]
    if move == "MIRROR_MOVE" and setup_turn and setup_turn.get("enemy_animation"):
        return next(n for n, i in _MOVE_ID.items() if i == setup_turn["enemy_animation"])
    return "SWIFT" if move == "NATURE_POWER" else move


LAB_STATUS = {"sleep": (4, {"Sleep": 4}), "poison": (8, "Poison")}


@dataclass(frozen=True)
class LabParty:
    starting_hp: int | None = None
    second_move: str = "GROWL"
    starting_status: str | None = None
    friendship: int | None = None
    use_second_move_first: bool = False
    setup_wait: int = 0
    held_item: str | None = None
    reserve_move: str | None = None
    female_starter: bool = False
    menu_wait: int = 0
    enemy_reserve: bool = False
    enemy_move: str | None = None
    wild_battle: bool = False
    double_battle: bool = False
    setup_enemy_move: str | None = None
    ghost_user: bool = False

    @classmethod
    def from_report(cls, report):
        party = cls(**report.get("lab_party", {}))
        if (party.starting_status is not None or party.friendship is not None
                or party.use_second_move_first or party.held_item or party.reserve_move or party.female_starter
                or party.enemy_reserve or party.enemy_move or party.wild_battle or party.double_battle
                or party.ghost_user):
            require(report.get("rom_move_menu_checked") is True,
                    "re-record this fixture to verify the original party at the move menu")
        return party

    def rom_commands(self):
        commands = []
        if self.reserve_move:
            commands.append(f"set_lab_reserve {_MOVE_ID[self.reserve_move]} {_MOVE_PP[self.reserve_move]}")
        if self.female_starter:
            commands.append("set_lab_starter_female")
        if self.starting_hp is not None:
            commands.append(f"set_hp 0 {self.starting_hp}")
        if self.second_move != "GROWL":
            commands.append(f"set_move 0 {_MOVE_ID[self.second_move]} {_MOVE_PP[self.second_move]} 1")
        if self.starting_status is not None:
            commands.append(f"set_status 0 {LAB_STATUS[self.starting_status][0]}")
        if self.friendship is not None:
            commands.append(f"set_friendship 0 {self.friendship}")
        if self.held_item:
            commands.append(f"set_held_item 0 {_ITEM_ID[self.held_item]}")
        return commands

    @property
    def hp_at_move_menu(self):
        return self.starting_hp if self.starting_hp is not None else 20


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
RETALIATION_MOVES = {"COUNTER", "MIRROR_COAT"}


def rom_waitanim(move, drive_tail, limit, stem):
    prepared = any(line.startswith("prepareturn ") for line in drive_tail)
    target = "lastfoe" if prepared and move == "MIRROR_MOVE" else _MOVE_ID[lab_animation(move)]
    watch = f" {Path(stem).parent}/{_MOVE_ID[move]}.reply.tsv" if move in RETALIATION_MOVES else ""
    return f"waitanim {limit} {target}{watch}"


def rom_prefix_lines(state, move, stem, drive_tail, party=LabParty(), frame_cap=WAITANIM_MAX):
    if party.wild_battle:
        return [
            f"load {state}",
            f"set_move 0 {_MOVE_ID[move]} {_MOVE_PP.get(move, 30)}",
            "wild_move_menu",
            *([f"wait {party.menu_wait}"] if party.menu_wait else []),
            "hold A 4",
            rom_waitanim(move, drive_tail, frame_cap, stem),
        ]
    if party.double_battle:
        return [
            f"load {state}",
            f"double_select_first {_MOVE_ID[move]} {_MOVE_PP.get(move, 30)}",
            *([f"wait {party.menu_wait}"] if party.menu_wait else []),
            "hold A 4",
            rom_waitanim(move, drive_tail, frame_cap, stem),
        ]
    return [
        f"load {state}",
        # fixture 要在 state 之后（savestate 会把 party 一起恢复）、
        # 开战之前（引擎只在开战那一刻把 party 抄进 gBattleMons）。
        f"set_move 0 {_MOVE_ID[move]} {_MOVE_PP.get(move, 30)}",
        *drive_tail,
        "hold A 4",                      # 选第 1 格 = 刚写进去的那一招
        rom_waitanim(move, drive_tail, frame_cap, stem),
    ]


def rom_move_block(state, move, stem, max_frames, drive_tail, frame_cap=WAITANIM_MAX, party=LabParty()):
    """一招的真机块：`load` → `set_move` → 走到招式表 → 选第 1 格 →
    `waitanim` → `animshots`。

    `drive_tail` 沿用八张已校准场景的输入，在不推进帧的情况下设置前置条件，
    并在招式表核对 HP 和状态。"""
    return [
        *rom_prefix_lines(state, move, stem, drive_tail, party=party, frame_cap=frame_cap),
        f"animshots {max_frames} {stem}",
    ]


def run_rom(work, mgba, state, moves, frames, tag="rom_move_sweep", party=LabParty()):
    """一次 mGBA 进程跑完清单（每招一个 `load` 块）。返回每一招抓到的帧数。"""
    rom = work / "rom"
    rom.mkdir(parents=True, exist_ok=True)
    def block(mv):
        # `animshots` 只写文件，不建目录（mGBA 的 screenshot 写不进去是静默
        # 失败），所以每一招的目录在这里就建好。
        (rom / mv).mkdir(parents=True, exist_ok=True)
        return rom_move_block(state, mv, str(rom / mv) + "/", frames, rom_drive_tail(work, tag, party), party=party)
    log = run_move_blocks(work, mgba, tag, moves, block)
    counts = {}
    for mv in moves:
        counts[mv] = len(list(rom.glob(f"{mv}/*.png")))
    return counts, log


def run_move_blocks(work, mgba, tag, moves, block):
    """Bound each emulator invocation. Every move reloads the same rival state."""
    logs = []
    for start in range(0, len(moves), 8):
        batch = moves[start:start + 8]
        lines = [line for move in batch for line in block(move)]
        name = tag if len(moves) <= 8 else f"{tag}_{start + 1}"
        logs.append(vo.run_rom_script(work, lines, name, mgba))
        if len(moves) > 8:
            print(f"[{tag}] {start + len(batch)}/{len(moves)}", flush=True)
    return "\n".join(logs)


def rom_monprobe_block(state, move, path, frames, drive_tail,
                       frame_cap=WAITANIM_MAX, party=LabParty()):
    """`--monprobe` 的真机块：与 `rom_move_block` 逐字相同的驱动，只是把
    `animshots`（逐帧 PNG）换成 `monsprites`（逐帧 sprite 表 TSV）——**同一批帧**
    （两条命令都从 `gAnimScriptActive` 立起来那一帧起、倒了就停）。"""
    return [
        *rom_prefix_lines(state, move, path, drive_tail, party=party, frame_cap=frame_cap),
        f"monsprites {frames} {path}",
    ]


def rom_gateprobe_block(state, move, stem, frames, drive_tail, watches=(),
                        frame_cap=WAITANIM_MAX, compact=False, party=LabParty()):
    """`--gateprobe`（M1023）的真机块：同一个驱动、同一批帧，把 `monsprites`
    换成 `endgates`（`Cmd_end` 四道闸的逐帧读数 + IWRAM/EWRAM 的变化字节）。"""
    tail = " " + " ".join(watches) if watches else ""
    probe = "animcounts" if compact else "endgates"
    return [
        *rom_prefix_lines(state, move, stem, drive_tail, party=party, frame_cap=frame_cap),
        f"{probe} {frames} {stem}{tail}",
    ]


def run_rom_gateprobe(work, mgba, state, moves, frames, watches=(), compact=False, party=LabParty()):
    """每一招：`rom/<MOVE>.gates.tsv` / `.tasks.tsv` / `.delta.tsv`。"""
    (work / "rom").mkdir(parents=True, exist_ok=True)
    log = run_move_blocks(work, mgba, "rom_gateprobe", moves, lambda mv:
        rom_gateprobe_block(state, mv, f"{work}/rom/{mv}", frames,
                            rom_drive_tail(work, "rom_gateprobe", party), watches, compact=compact, party=party))
    out = {}
    for mv in moves:
        gates = work / "rom" / f"{mv}.gates.tsv"
        out[mv] = gates if gates.exists() else None
    return out, log


def run_rom_monprobe(work, mgba, state, moves, frames, party=LabParty()):
    """每一招的 sprite 表：`rom/<MOVE>.sprites.tsv`。"""
    (work / "rom").mkdir(parents=True, exist_ok=True)
    log = run_move_blocks(work, mgba, "rom_monprobe", moves, lambda mv:
        rom_monprobe_block(state, mv, f"{work}/rom/{mv}.sprites.tsv", frames,
                           rom_drive_tail(work, "rom_monprobe", party), party=party))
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


def rom_drive_tail(work, tag, party=LabParty()):
    """沿用既有场景的按键时序走到招式表，核对选招前的队伍资料。

    `rom_moves_scene_lines` 的尾巴是 [wait 60, shot, wait 30, shot] —— 去掉这
    四条之后是"…39 个 A 拍 → hold A 4（FIGHT）→ wait 90"，正是八张招式场景
    在选招之前走的那一段（`rom_move_anim_sting_scene_lines` 用的同一个切片）。"""
    dummy = work / f"{tag}_drive.png"
    drive = vo.rom_moves_scene_lines(dummy, dummy, dummy, before_trigger=party.rom_commands())
    bits = LAB_STATUS[party.starting_status][0] if party.starting_status else 0
    check = f"check_party 0 {party.hp_at_move_menu} {bits}"
    if party.friendship is not None:
        check += f" {party.friendship}"
    tail = drive[1:-4]
    if party.setup_enemy_move:
        require(party.use_second_move_first, "--setup-enemy-move requires a setup turn")
        require(tail[-3:] == ["wait 84", "hold A 4", "wait 90"], "unexpected lab menu timing")
        name = party.setup_enemy_move
        tail.insert(-3, f"set_enemy_move {_MOVE_ID[name]} {_MOVE_PP[name]}")
    if party.enemy_move:
        override = f"set_enemy_move {_MOVE_ID[party.enemy_move]} {_MOVE_PP[party.enemy_move]}"
        if not party.use_second_move_first:
            # The rival chooses a slot before FIGHT opens. Set the move
            # after battle data loads, during the preceding dialogue.
            require(tail[-3:] == ["wait 84", "hold A 4", "wait 90"], "unexpected lab menu timing")
            tail.insert(-3, override)
    tail.append(check)
    if party.reserve_move:
        tail.append(f"check_lab_reserve {_MOVE_ID[party.reserve_move]} {_MOVE_PP[party.reserve_move]}")
    if party.female_starter:
        tail.append("check_lab_genders")
    if party.held_item:
        tail.append(f"check_held_item 0 {_ITEM_ID[party.held_item]} {work}/rom/")
    if party.enemy_reserve:
        tail.append("set_enemy_reserve")
    if party.use_second_move_first:
        if party.setup_wait:
            tail.append(f"wait {party.setup_wait}")
        tail.append(f"prepareturn {_MOVE_ID[party.second_move]} {work}/rom/" + (" items" if party.held_item else ""))
        if party.enemy_move:
            tail.append(override)
    if party.ghost_user:
        tail.append("set_ghost_user")
    if party.menu_wait:
        tail.append(f"wait {party.menu_wait}")
    return tail


def rom_gated_frame(work, mgba, state, move, frame, scene_lines, tag):
    """`--calibrate` 的参照：用**老驱动**（写死的 `PRESS_OFFSET + 帧号`）跑一遍
    某招那张已经进门控的帧，返回它的 PNG 路径。"""
    png = work / "rom" / f"gate_{move}_f{frame}.png"
    lines = scene_lines(state, png, frame)
    vo.run_rom_script(work, lines, tag, mgba)
    require(png.exists(), f"calibration: the gated {move} shot is missing")
    return png


# ── 端口一侧 ────────────────────────────────────────────────────────────
def prepare_port_turn(game, initial, move, watch_items=False):
    require(initial["phase"] == "moves" and initial["move_cursor"] == 0 and initial["moves"][1] == move,
            "expected the setup move in the second FIGHT slot")
    initial_pp = initial["pp"][1]
    game.tap("right")
    require(game.battle_state()["move_cursor"] == 1, "could not select the setup move")
    game.d.drive(["a"], frames=1)
    used = False
    enemy = None
    for frame in range(3200):
        battle = game.battle_state()
        require(battle, "battle ended during the setup turn")
        animation = battle.get("anim")
        if animation and animation.get("attacker_is_player") and animation["label"] == _MOVE_ANIMS["moves"][move]["entry"]:
            used = True
        elif animation and animation.get("attacker_is_player") is False:
            enemy = animation["label"]
        if used and battle["phase"] == "menu" and not battle.get("oak_page"):
            break
        game.cmd(cmd="input_frame", buttons=["a"] if frame % 24 == 1 else [])
    else:
        raise AssertionError(f"{move}: setup turn did not return to FIGHT")
    game.step(1)
    game.tap("a")
    battle = game.battle_state()
    require(battle["phase"] == "moves" and battle["move_cursor"] == 1 and battle["pp"][1] == initial_pp - 1,
            "setup turn did not spend one PP and return to its move slot")
    game.tap("left")
    require(game.battle_state()["move_cursor"] == 0, "could not select the measured move")
    details = {"setup_move": _MOVE_ID[move], "setup_pp_before": initial_pp, "setup_pp_after": battle["pp"][1],
            "player_hp": battle["hp"], "enemy_hp": battle["foe_hp"],
            "enemy_animation": next((row["id"] for row in _MOVE_ANIMS["moves"].values() if row["entry"] == enemy), 0)}
    if history := battle.get("turn_history"):
        details["stockpile"] = history["stockpile"]
        if watch_items:
            for key in ("player_item", "enemy_item"):
                details[key] = _ITEM_ID[history[key]] if history[key] is not None else 0
        for key in ("player_status", "enemy_status"):
            status = history[key]
            # BPRE status1 excludes confusion, which lives in status2.
            details[key] = (status.get("Sleep", 0) if isinstance(status, dict)
                            else {"None": 0, "Poison": 8, "Burn": 16, "Freeze": 32, "Paralysis": 64}[status])
    return details


def capture_port_move(work, move, frames, states=None, capture=None, capture_pixels=True, binary=None,
                      party=LabParty(), entry_rng=None):
    """Follow the player's selected animation from frame zero to its falling edge."""
    from frlg import Game
    shots = work / "ours"
    shots.mkdir(parents=True, exist_ok=True)
    pngs = {}
    labels = {}
    g = Game(cwd=work, binary=binary)
    try:
        if party.double_battle:
            vo.m01_boot(g)
            g.step(60)
            g.cmd(cmd="reset_party")
            g.cmd(cmd="warp", map="Route12", x=18, y=64)
            g.step(40)
            for idx in range(2):
                g.cmd(cmd="give_pokemon", species="CHARMANDER", level=6,
                      ivs=[22, 13, 14, 20, 6, 22], exp=205,
                      ot_name="AAAAAAA", met_place="PALLET TOWN", met_level=5,
                      ot_id=11291,
                      moves=[move, party.second_move] if idx == 0 else ["SCRATCH", "GROWL"])
            g.step(6)
            g.face("right")
            g.tap("a")
            for _ in range(40):
                s = g.st()
                if s["mode"] in ("battle", "dbattle"):
                    break
                if s["mode"] == "dialog":
                    g.tap("a")
                else:
                    g.step(10)
            g.wait("battle", 600)
            for frame in range(2400):
                if (g.st().get("dbattle") or {}).get("phase") == "choose0":
                    break
                g.cmd(cmd="input_frame", buttons=["a"] if frame % 12 == 1 else [])
            else:
                raise AssertionError(f"{move}: double battle did not reach choose0 (st={(g.st().get('dbattle') or {}).get('phase')})")
            g.step(4)
            g.tap("a")
            g.step(12)
            g.tap("a")
            g.step(12)
            if (g.st().get("dbattle") or {}).get("phase") == "target":
                g.tap("a")
            for _ in range(120):
                if (g.st().get("dbattle") or {}).get("phase") == "choose1":
                    break
                g.step(1)
            require((g.st().get("dbattle") or {}).get("phase") == "choose1",
                    "double battle did not reach choose1")
            g.tap("a")
            g.step(12)
            g.tap("a")
            g.step(12)
            capture = {} if capture is None else capture
            if party.menu_wait:
                g.step(party.menu_wait)
            retaliating = False
        elif party.wild_battle:
            vo.m01_boot(g)
            g.step(60)
            g.cmd(cmd="reset_party")
            g.cmd(cmd="give_pokemon", species="CHARMANDER", level=10, ivs=[31] * 6,
                  exp=560, moves=[move, party.second_move], hp=20)
            g.face("down")
            g.cmd(cmd="warp", map="Route1", x=12, y=7)
            g.step(vo.SCENE_TRANS_SETTLE)
            direction = "right"
            for attempt in range(40):
                if g.st()["mode"] in ("battle", "encounter"):
                    break
                x = g.st()["x"]
                if x >= 16:
                    direction = "left"
                elif x <= 12:
                    direction = "right"
                g.d.press_sequence([direction])
                g.d.step(1)
                g.step(15)
            g.wait("battle", 400)
            g.cmd(cmd="set_battle_fixture", wild_route1=True)
            for frame in range(900):
                st = g.st()
                if (st.get("battle") or {}).get("phase") == "menu":
                    break
                g.cmd(cmd="input_frame", buttons=["a"] if frame % 24 == 1 else [])
            else:
                raise AssertionError(f"{move}: wild battle did not reach FIGHT")
            g.step(1)
            g.tap("a")
            g.step(30)
            capture = {} if capture is None else capture
            if party.menu_wait:
                g.step(party.menu_wait)
            retaliating = False
        else:
            # 与既有的招式场景同一条入场（同一份 savestate 的剧情状态、同一只
            # Lv5 CHARMANDER、同样的 IV —— 让逐帧差量的是渲染不是骰子）。
            status = LAB_STATUS[party.starting_status][1] if party.starting_status else None
            vo.rust_enter_rival_battle(g, shots, pngs, False, moves=[move, party.second_move],
                                       hp=party.starting_hp, status=status, friendship=party.friendship,
                                       held_item=party.held_item, reserve_move=party.reserve_move,
                                       female_starter=party.female_starter)
            g.tap("a")               # FIGHT
            g.step(81)               # 真机的 94 帧表间隙
            if party.enemy_reserve:
                g.cmd(cmd="set_battle_fixture", enemy_reserve=True)
            menu = g.st()
            if party.female_starter:
                require(menu["battle"]["genders"] == ["Female", "Male"], "battler genders differ at move selection")
            if party.reserve_move:
                require(len(menu["party"]) == 2, "expected one reserve at move selection")
                reserve = menu["party"][1]
                require((reserve["sp"], reserve["lv"], reserve["hp"], reserve["moves"], reserve["pp"])
                        == ("CHARMANDER", 5, 20, [party.reserve_move], [_MOVE_PP[party.reserve_move]]),
                        "reserve species, level, HP, moves or PP differ at move selection")
            if party.held_item:
                require(menu["party"][0]["item"] == party.held_item and
                        menu["battle"]["turn_history"]["player_item"] == party.held_item, "held item differs at move selection")
            if party.friendship is not None:
                require(menu["party"][0]["friendship"] == party.friendship,
                        f"{move}: move-menu friendship differs from the original fixture")
            shown_status = menu["party"][0]["status"] or "None"
            expected_status = f"Sleep({status['Sleep']})" if isinstance(status, dict) else status or "None"
            require(menu["battle"]["hp"] == party.hp_at_move_menu and shown_status == expected_status,
                    f"{move}: move-menu fixture has HP {menu['battle']['hp']} and status {shown_status!r}, "
                    f"expected {party.hp_at_move_menu} and {expected_status!r}")
            capture = {} if capture is None else capture
            if party.use_second_move_first:
                if party.setup_enemy_move:
                    g.cmd(cmd="set_battle_fixture", enemy_move=party.setup_enemy_move)
                if party.setup_wait:
                    g.step(party.setup_wait)
                capture["setup_turn"] = prepare_port_turn(g, menu["battle"], party.second_move, party.held_item is not None)
            if party.enemy_move:
                g.cmd(cmd="set_battle_fixture", enemy_move=party.enemy_move)
            if party.ghost_user:
                g.cmd(cmd="set_battle_fixture", ghost_user=True)
            if party.menu_wait:
                g.step(party.menu_wait)
            retaliating = move in RETALIATION_MOVES
            if retaliating:
                hp_before = g.battle_state()["hp"]
                enemy_move = 0
        g.d.drive(["a"], frames=1)   # 选第 1 格，后面不留 idle 帧
        # 先等动画**建起来**（端口是"这一行字打完"才建，M1014），再逐帧读。
        expected = _MOVE_ANIMS["moves"][lab_animation(move, capture.get("setup_turn"))]["entry"]
        capture.update(status="missing", expected_entry=expected, frames=0)
        battle_key = "dbattle" if party.double_battle else "battle"
        def current():
            return (g.st().get(battle_key) or {}).get("anim")
        for _ in range(WAITANIM_MAX):
            anim = current()
            if retaliating and anim and anim.get("attacker_is_player") is False:
                enemy_move = next((row["id"] for row in _MOVE_ANIMS["moves"].values() if row["entry"] == anim["label"]), 0)
            if (anim and anim.get("label") == expected
                    and anim.get("attacker_is_player") is True):
                break
            g.step(1)
        else:
            return pngs, labels, f"missing {expected} for player"
        first = anim["frame"]
        if retaliating:
            battle = g.battle_state()
            capture["retaliation"] = dict(player_hp_before=hp_before, player_hp=battle["hp"],
                                          enemy_hp=battle["foe_hp"], enemy_move=enemy_move)
        if party.held_item:
            history = g.battle_state()["turn_history"]
            capture["animation_items"] = {key: _ITEM_ID[history[key]] if history[key] is not None else 0
                                          for key in ("player_item", "enemy_item")}
        capture["first_internal_frame"] = first
        # Native CB2 can run on the launch frame. Preserve its sampled frame 1
        # at index zero, then require contiguous callbacks through disappearance.
        if first not in (0, 1):
            capture["status"] = "missed_start"
            return pngs, labels, f"first observed internal frame {first}"
        if entry_rng is not None:
            # One boundary condition, never a per-frame correction. Keep
            # the unmodified state for diagnosis and validate the handoff.
            capture["rng_before_sync"] = anim["rng_state"]
            g.cmd(cmd="set_rng", seed=entry_rng)
            anim = current()
            require(anim and anim["frame"] == first and anim["rng_state"] == entry_rng,
                    f"{move}: setting the initial RNG advanced the animation or failed")
        while len(pngs) < frames:
            number = len(pngs)
            png = shots / f"{move}_f{number:03d}.png"
            if capture_pixels:
                g.cmd(cmd="capture_frame", path=str(png))
            pngs[number], labels[number] = (png if capture_pixels else None), anim.get("label")
            if states is not None:
                states[number] = anim
            g.step(1)
            anim = current()
            if anim is None or anim["frame"] == 0:
                capture["status"] = "complete"
                break
            if anim["frame"] != first + number + 1 or anim.get("attacker_is_player") is not True:
                capture["status"] = "discontinuous"
                break
        else:
            capture["status"] = "capped"
        capture["frames"] = len(pngs)
        return pngs, labels, capture["status"]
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


def entry_rng_state(path):
    with path.open() as stream:
        header = stream.readline().lstrip("# ").split()
        row = stream.readline().split()
    require("rng_state" in header and len(row) == len(header) and row[:2] == ["0", "1"],
            "missing original entry RNG, re-record with --screen-and-gates")
    return int(row[header.index("rng_state")])


def compare_gate_counts(path, states, *, check_rng=False):
    """Compare the two live counters after the same indexed callback on each side."""
    lines = path.read_text().splitlines()
    rows = [line.split() for line in lines if line and not line.startswith("#")]
    header = next((line.lstrip("# ").split() for line in lines if line.startswith("#")), [])
    clock = {}
    if "vblank" in header and "play_ticks" in header and rows:
        vblank = [int(row[header.index("vblank")]) for row in rows]
        require(all((b - a) % 2**32 == 1 for a, b in zip(vblank, vblank[1:])),
                "missed a hardware VBlank in the original gate sample")
        ticks = [int(row[header.index("play_ticks")]) for row in rows]
        if min(ticks) >= 0 and ticks[0] != ticks[-1]:
            clock["unchanged_play_clock_frames"] = [
                i for i in range(1, len(ticks)) if ticks[i] == ticks[i-1]]
    require(rows and all(int(row[0]) == i and int(row[1]) == 1 for i, row in enumerate(rows)),
            "missing or discontinuous original gate sample")
    require(set(states) == set(range(len(states))), "discontinuous port gate sample")
    if check_rng:
        require("rng_state" in header, "missing original RNG trace")
        column = header.index("rng_state")
        clock["rng_differences"] = [
            i for i in range(min(len(rows), len(states))) if int(rows[i][column]) != states[i]["rng_state"]]
    different = []
    for frame in range(min(len(rows), len(states))):
        native = [int(v) for v in rows[frame][2:4]]
        port = [states[frame]["visual_count"], states[frame]["sound_count"]]
        if port != native:
            different.append({"frame": frame, "rom": native, "port": port})
    return {**clock, "rom_frames": len(rows), "port_frames": len(states), "differences": different,
            "passed": len(rows) == len(states) and not different and not clock.get("rng_differences")}


# ── 主流程 ──────────────────────────────────────────────────────────────
def read_capture_status(path, move):
    with path.open() as handle:
        row, = csv.DictReader(handle, delimiter="\t")
    status = row["status"]
    count = int(row["frames"])
    require(status in ("complete", "capped", "missing") and count >= 0,
            f"{move}: invalid ROM capture status")
    require(count > 0 or status == "missing", f"{move}: empty ROM capture marked {status}")
    result = {"status": status, "frames": count, "move_id": int(row["move_id"]),
              "attacker": int(row["attacker"])}
    folder = path.parent.parent if path.name == "capture.tsv" else path.parent
    reply = folder / f"{_MOVE_ID[move]}.reply.tsv"
    if reply.is_file():
        with reply.open() as handle:
            snapshot, = csv.DictReader(handle, delimiter="\t")
        result["retaliation"] = {key: int(value) for key, value in snapshot.items()}
    items = folder / f"{_MOVE_ID[move]}.items.tsv"
    if items.is_file():
        with items.open() as handle:
            held, = csv.DictReader(handle, delimiter="\t")
        result["animation_items"] = {key: int(value) for key, value in held.items()}
    preparation = folder / f"{_MOVE_ID[move]}.turn.tsv"
    if preparation.is_file():
        with preparation.open() as handle:
            turn, = csv.DictReader(handle, delimiter="\t")
        require(int(turn["move"]) == _MOVE_ID[move], "retail setup turn belongs to a different move")
        result["setup_turn"] = {k: int(v) for k, v in turn.items() if k != "move"}
    if result["move_id"] != _MOVE_ID[lab_animation(move, result.get("setup_turn"))] or result["attacker"] != 0:
        result["status"] = "missing"
    return result


def read_rom_capture(directory, move):
    result = read_capture_status(directory / "capture.tsv", move)
    have = {p.name for p in directory.glob("*.png")}
    require(have == {f"{i:03d}.png" for i in range(result["frames"])}, f"{move}: missing or stale ROM frames")
    return result


def compare_setup_turn(rom, port):
    retail, candidate = rom.get("setup_turn"), port.get("setup_turn")
    if retail is None and candidate is None:
        return None
    retail, candidate = retail or {}, candidate or {}
    fields = ("setup_move", "setup_pp_before", "setup_pp_after", "player_hp",
              "enemy_hp", "player_status", "enemy_status", "stockpile", "enemy_animation")
    if "player_item" in retail or "player_item" in candidate:
        fields += ("player_item", "enemy_item")
    differences = {key: [retail.get(key), candidate.get(key)] for key in fields
                   if key not in retail or key not in candidate or retail[key] != candidate[key]}
    return {"matches": not differences, "differences": differences}


def animation_items_match(rom, port):
    original = rom.get("animation_items")
    return (isinstance(original, dict) and original.keys() == {"player_item", "enemy_item"}
            and original == port.get("animation_items"))


def retaliation_matches(rom, port):
    reply = rom.get("retaliation") or {}
    return (reply.keys() == {"player_hp_before", "player_hp", "enemy_hp", "enemy_move"}
            and reply["enemy_move"] > 0 and reply["player_hp_before"] > reply["player_hp"]
            and reply == port.get("retaliation"))


def frame_exact(rom, port, compared, total_px, party=LabParty()):
    frames = rom["frames"]
    if rom.get("move_id") in (_MOVE_ID["COUNTER"], _MOVE_ID["MIRROR_COAT"]):
        if not retaliation_matches(rom, port):
            return False
        if party.enemy_move and rom["retaliation"]["enemy_move"] != _MOVE_ID[party.enemy_move]:
            return False
    setup = compare_setup_turn(rom, port)
    if party.use_second_move_first and setup is None:
        return False
    if party.held_item or "animation_items" in rom or "animation_items" in port:
        if not animation_items_match(rom, port):
            return False
    return (rom["status"] == port["status"] == "complete" and frames == port["frames"]
            and compared > 0 and compared == frames and total_px == 0 and (setup is None or setup["matches"]))


def screen_index(paths):
    """Compact the full same-index comparisons; reject mixed builds and fixtures."""
    runs = {}
    counts = Counter()
    signature = None
    for path in paths:
        report = json.loads(path.read_text())
        party = LabParty.from_report(report)
        key = (report["rom_sha1"], report["port_binary_sha256"], report["frames_cap"], party)
        require(signature is None or signature == key, "different ROM, executable, frame cap or lab party")
        signature = key
        for move in report["moves"]:
            require(move not in runs, f"duplicate result for {move}")
            retail = report["rom_captures"][move]
            result = report["results"][move]
            port, diff = result["port_capture"], result["same_index"]
            exact = frame_exact(retail, port, diff["compared"], diff["total_px"], party)
            require(exact == result["frame_exact"], f"inconsistent verdict for {move}")
            if retail["status"] == port["status"] == "complete":
                verdict = "exact" if exact else "different"
            elif retail["status"] == port["status"] == "missing":
                verdict = "unobserved"
            else:
                verdict = "incomplete"
            counts[verdict] += 1
            different = diff["different"]
            runs[move] = [_MOVE_ID[move], move, verdict, retail["status"], port["status"],
                          retail["frames"], port["frames"], diff["compared"], len(different),
                          diff["total_px"], different[0] if different else None]
    sha1, binary, cap, party = signature
    selection = ("player's second turn after the recorded setup" if party.use_second_move_first
                 else "player first move")
    return {"rom_sha1": sha1, "port_binary_sha256": binary, "frames_cap": cap, "lab_party": asdict(party),
            "comparison": f"Oak's Lab, {selection}. Entire 240x160 RGB555 picture at equal active-frame indices. "
                          "Exact requires both edges. Unobserved means neither side played the selected animation.",
            "moves": len(runs), "counts": dict(sorted(counts.items())),
            "columns": ["move_id", "selected", "verdict", "rom_status", "port_status", "rom_frames",
                        "port_frames", "compared", "different_frames", "different_pixels", "first_different_frame"],
            "rows": sorted(runs.values())}


def main():
    with ExitStack() as files:
        return run(files)


def run(files):
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--moves", default=",".join(dedupe(EARLY_MOVES)),
                    help="逗号分隔的招名，或 all 录制全部 354 个有效招式")
    ap.add_argument("--index", type=Path, nargs="+", metavar="REPORT",
                    help="print a compact JSON index of screen comparisons for one build and lab party")
    ap.add_argument("--output", type=Path,
                    help="证据目录（必须是空的）")
    ap.add_argument("--states", type=Path,
                    help="复用一个已有跑的 states/ 目录（跳过约 30 秒的 setup）")
    ap.add_argument("--rom", type=Path, default=vo.ROM_SRC, help="FireRed USA BPRE v1.0")
    ap.add_argument("--mgba", type=Path, default=vo.MGBA_HEADLESS)
    ap.add_argument("--reference-run", type=Path,
                    help="reuse the untouched retail ROM and per-move frames from an earlier capture")
    ap.add_argument("--port-binary", type=Path, help="use this prebuilt debug-server executable")
    ap.add_argument("--starting-hp", type=int, choices=range(1, 21), metavar="1..20",
                    help="current HP of the level 5 Charmander before the battle (default: full)")
    ap.add_argument("--held-item", choices=sorted(_ITEM_ID), metavar="ITEM", help="starter's held item, verified at FIGHT")
    ap.add_argument("--starting-status", choices=sorted(LAB_STATUS),
                    help="prebattle status of Charmander; sleep starts with four turns")
    ap.add_argument("--friendship", type=int, choices=range(256), metavar="0..255",
                    help="friendship before crossing the lab battle trigger")
    real_moves = sorted(n for n in _MOVE_PP if 0 < _MOVE_ID.get(n, 0) < _MOVE_ID["COUNT"])
    ap.add_argument("--reserve-move", choices=real_moves, metavar="MOVE",
                    help="add a healthy second Charmander with this single move before the lab battle")
    ap.add_argument("--female-starter", action="store_true", help="use a female Charmander against the male Squirtle")
    ap.add_argument("--ghost-user", action="store_true",
                    help="give the lab starter the Ghost type at the move menu, e.g. for Curse")
    ap.add_argument("--enemy-reserve", action="store_true", help="add a healthy reserve Squirtle to the rival party")
    ap.add_argument("--enemy-move", choices=real_moves, metavar="MOVE", help="override active enemy move 0 at FIGHT")
    ap.add_argument("--setup-enemy-move", choices=real_moves, metavar="MOVE",
                    help="give the opposing battler a single move before the setup turn")
    battle_mode = ap.add_mutually_exclusive_group()
    battle_mode.add_argument("--wild-battle", action="store_true", help="run in Route 1 wild battle instead of Oak's Lab")
    battle_mode.add_argument("--double-battle", action="store_true", help="run in Route 12 double battle instead of Oak's Lab")
    ap.add_argument("--menu-wait", type=int, metavar="FRAMES",
                    help="idle at FIGHT immediately before selecting the measured move")
    slot_two = ap.add_mutually_exclusive_group()
    slot_two.add_argument("--second-move", choices=real_moves, metavar="MOVE",
                    help="Charmander's second move (default: GROWL); TAIL_WHIP is shared with Squirtle")
    slot_two.add_argument("--setup-move", choices=real_moves, metavar="MOVE",
                    help="play a first turn with this move in slot 2, then select the measured move in slot 1")
    ap.add_argument("--setup-wait", type=int, metavar="FRAMES",
                    help="idle on the first FIGHT menu before playing the setup turn")
    ap.add_argument("--frames", type=int, default=DEFAULT_MAX_FRAMES,
                    help="每一招最多抓多少帧")
    ap.add_argument("--align", type=int, default=ALIGN,
                    help="真机第 j 张 PNG ↔ 端口第 j-align 帧")
    ap.add_argument("--calibrate", action="store_true",
                    help="只跑三个校准锚（POISON STING / WATER GUN / STRING SHOT）："
                         "老驱动的门控帧 vs waitanim 那一串")
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--rom-only", action="store_true", help="record original captures only")
    mode.add_argument("--port-only", action="store_true", help="record port captures only")
    ap.add_argument("--task-coverage", action="store_true",
                    help="列出招式使用的视觉任务。配合 --moves all 扫描全表，无需 ROM 或输出目录")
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
    ap.add_argument("--compare-gates", action="store_true",
                    help="compare the ROM gate probe against live visual and sound counters in the port")
    ap.add_argument("--screen-and-gates", action="store_true",
                    help="require both same-frame screen pixels and matching visual and sound task counters")
    ap.add_argument("--sync-entry-rng", action="store_true",
                    help="diagnostic only: initialize the port RNG once at animation entry and check every subsequent state")
    args = ap.parse_args()
    if args.index:
        index = screen_index(args.index)
        rows = index.pop("rows")
        print(json.dumps(index, indent=2)[:-2] + ',\n  "rows": [')
        print(",\n".join("    " + json.dumps(row) for row in rows))
        print("  ]\n}")
        return 0

    moves = dedupe([m.strip() for m in args.moves.split(",") if m.strip()])
    if args.moves.strip().lower() == "all":
        moves = [name for name, number in sorted(_MOVE_ID.items(), key=lambda pair: pair[1])
                 if args.task_coverage or 0 < number < _MOVE_ID["COUNT"]]
    require(moves, "select at least one move")
    for mv in moves:
        require(mv in _MOVE_ID, f"unknown move {mv}")
    if args.task_coverage:
        covered, missing = task_coverage(set(moves))
        print(f"清单里用到的 visualtask：实现 {covered} 处，缺失 "
              f"{sum(len(v) for v in missing.values())} 处 / "
              f"{len(missing)} 个名字（影响 "
              f"{len({m for v in missing.values() for m in v})} 招）")
        for t in sorted(missing):
            print(f"  {t:42} {','.join(sorted(set(missing[t])))}")
        return 0

    require(args.frames > 0, "--frames must be positive")
    require(not args.sync_entry_rng or args.screen_and_gates, "--sync-entry-rng needs --screen-and-gates")
    require(not args.screen_and_gates or not any((args.rom_only, args.port_only, args.calibrate,
                args.monprobe, args.gateprobe, args.compare_gates)),
            "--screen-and-gates requires a two-sided screen comparison")
    require(not (args.port_only and (args.calibrate or args.gateprobe or args.compare_gates or args.monprobe)),
            "these ROM probes require the original game")
    require(not (args.rom_only and args.compare_gates), "--compare-gates needs both sides")
    require(not args.reference_run or not any((args.rom_only, args.port_only, args.calibrate,
                args.monprobe, args.gateprobe, args.compare_gates, args.states)),
            "--reference-run supplies the original frames for a screen comparison")
    require(args.setup_wait is None or args.setup_wait >= 0 and (args.setup_move or args.reference_run),
            "--setup-wait requires a setup turn and a nonnegative frame count")
    require(args.menu_wait is None or args.menu_wait >= 0, "--menu-wait must be nonnegative")
    party = LabParty(args.starting_hp, args.setup_move or args.second_move or "GROWL", args.starting_status,
                     args.friendship, args.setup_move is not None, args.setup_wait or 0, args.held_item,
                     args.reserve_move, args.female_starter, args.menu_wait or 0,
                     args.enemy_reserve, args.enemy_move, args.wild_battle, args.double_battle, args.setup_enemy_move,
                     args.ghost_user)
    require(not args.ghost_user or not (args.double_battle or args.wild_battle),
            "--ghost-user is for the lab battle")
    require(not args.setup_enemy_move or args.setup_move or args.reference_run,
            "--setup-enemy-move requires a setup turn")
    if args.reference_run:
        source = json.loads((args.reference_run / "report.json").read_text())
        saved = LabParty.from_report(source)
        require(not args.female_starter or saved.female_starter, "--female-starter differs from the recorded party")
        require(not args.ghost_user or saved.ghost_user, "--ghost-user differs from the recorded party")
        require(not args.enemy_reserve or saved.enemy_reserve, "--enemy-reserve differs from the recorded party")
        require(args.enemy_move is None or args.enemy_move == saved.enemy_move, "--enemy-move differs from the recorded party")
        require(args.setup_enemy_move is None or args.setup_enemy_move == saved.setup_enemy_move,
                "--setup-enemy-move differs from the recorded party")
        require(not args.wild_battle or saved.wild_battle, "--wild-battle differs from the recorded party")
        require(not args.double_battle or saved.double_battle, "--double-battle differs from the recorded party")
        require(args.menu_wait is None or args.menu_wait == saved.menu_wait, "--menu-wait differs from the recorded turn")
        require(args.reserve_move is None or args.reserve_move == saved.reserve_move,
                "--reserve-move differs from the recorded party")
        require(args.held_item is None or args.held_item == saved.held_item, "--held-item differs from the recorded party")
        require(args.friendship is None or args.friendship == saved.friendship,
                "--friendship differs from the recorded ROM party")
        require(args.starting_hp is None or args.starting_hp == saved.starting_hp,
                "--starting-hp differs from the recorded ROM party")
        require(args.second_move is None or args.second_move == saved.second_move,
                "--second-move differs from the recorded ROM party")
        require(args.setup_move is None or (args.setup_move == saved.second_move and saved.use_second_move_first),
                "--setup-move differs from the recorded turn")
        require(args.setup_wait is None or saved.use_second_move_first and args.setup_wait == saved.setup_wait,
                "--setup-wait differs from the recorded turn")
        require(args.starting_status is None or args.starting_status == saved.starting_status,
                "--starting-status differs from the recorded ROM party")
        party = saved
    require(not args.calibrate or party == LabParty(), "the calibration pictures use the original lab party")
    if args.output is None:
        ap.error("--output is required when capturing frames or probes")
    output = args.output.resolve()
    require(not output.exists() or not any(output.iterdir()), "--output must be empty")
    output.mkdir(parents=True, exist_ok=True)
    if args.calibrate:
        moves = [mv for mv, _, _ in CALIBRATION_ANCHORS]
    rom_sha1 = None
    reference = args.reference_run.resolve() if args.reference_run else output
    if not args.port_only:
        vo.ROM_SRC = reference / "rom.gba" if args.reference_run else args.rom.resolve()
        rom_sha1 = hashlib.sha1(vo.ROM_SRC.read_bytes()).hexdigest()
        require(rom_sha1 == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc",
                "expected FireRed USA BPRE v1.0")
    if not args.port_only and not args.reference_run:
        mgba = ensure_mgba(args.mgba)
        if args.states:
            states = args.states.resolve()
            shutil.copyfile(vo.ROM_SRC, output / "rom.gba")
        else:
            states = output / "states"
            vo.build_rom_states(output, mgba, log=print)
        state_name = ("route1_slice.ss1" if party.wild_battle
                      else "double.ss1" if party.double_battle
                      else "battle_oaks_lab_rival.ss1")
        state = states / state_name
        require(state.is_file(), f"missing battle state at {state}")

    report = {"moves": moves, "rom_sha1": rom_sha1, "align": args.align, "frames_cap": args.frames,
              "lab_party": asdict(party), "started": time.strftime("%Y-%m-%d %H:%M:%S")}
    if not args.port_only:
        report["rom_move_menu_checked"] = source.get("rom_move_menu_checked", False) if args.reference_run else True
    binary = None
    if not (args.rom_only or args.calibrate or args.gateprobe and not args.compare_gates):
        if not args.port_binary:
            frlg.ensure_binary()
        folder = files.enter_context(tempfile.TemporaryDirectory(prefix="runner-", dir=output))
        binary = Path(folder) / "firered-app"
        shutil.copy2(args.port_binary or frlg.BIN, binary)
        with binary.open("rb") as handle:
            report["port_binary_sha256"] = hashlib.file_digest(handle, "sha256").hexdigest()
    started = time.monotonic()

    # ── 真机闸门探针（M1023）：Cmd_end 四道闸 + gTasks + 变化字节 ──
    if args.gateprobe or args.compare_gates:
        watches = [w.strip() for w in args.watch.split(",") if w.strip()]
        print(f"[gateprobe] dumping {len(moves)} move(s)…", flush=True)
        paths, log = run_rom_gateprobe(output, mgba, state, moves, args.frames,
                                       watches, compact=args.compare_gates and not args.gateprobe, party=party)
        report["rom_captures"] = {mv: read_capture_status(output / "rom" / f"{mv}.capture.tsv", mv) for mv in moves}
        report["gateprobe"] = {mv: (str(p) if p else None)
                               for mv, p in sorted(paths.items())}
        if args.compare_gates:
            report["gate_comparisons"] = {}
        for mv in moves:
            p = paths[mv]
            if p is None:
                print(f"{mv}: no dump")
                continue
            if args.compare_gates:
                states, capture = {}, {}
                capture_port_move(output, mv, args.frames, states, capture, capture_pixels=False, binary=binary, party=party)
                comparison = compare_gate_counts(Path(p), states)
                comparison["passed"] &= capture["status"] == "complete" and report["rom_captures"][mv]["status"] == "complete"
                if mv in RETALIATION_MOVES:
                    comparison["retaliation_matches"] = retaliation_matches(report["rom_captures"][mv], capture)
                    comparison["passed"] &= comparison["retaliation_matches"]
                if party.held_item:
                    comparison["animation_items_match"] = animation_items_match(report["rom_captures"][mv], capture)
                    comparison["passed"] &= comparison["animation_items_match"]
                if setup := compare_setup_turn(report["rom_captures"][mv], capture):
                    comparison["setup_turn"] = setup
                    comparison["passed"] &= setup["matches"]
                elif party.use_second_move_first:
                    comparison["passed"] = False
                report["gate_comparisons"][mv] = comparison
                print(f"{mv}: {len(comparison['differences'])} differing counter frames, "
                      f"ROM/port {comparison['rom_frames']}/{comparison['port_frames']}")
            else:
                for line in Path(p).read_text().splitlines():
                    print(f"{mv} {line}")
        report["finished"] = time.strftime("%Y-%m-%d %H:%M:%S")
        report["elapsed_s"] = round(time.monotonic() - started, 1)
        (output / "report.json").write_text(
            json.dumps(report, indent=2, sort_keys=True) + "\n")
        print(f"[gateprobe] done in {report['elapsed_s']}s", flush=True)
        failed = any(row["status"] != "complete" for row in report["rom_captures"].values())
        if args.compare_gates:
            failed |= len(report["gate_comparisons"]) != len(moves) or any(
                not row["passed"] for row in report["gate_comparisons"].values())
        return int(failed)

    # ── 真机内存探针（M1017）：只读 sprite 表，不抓帧 ──
    if args.monprobe:
        print(f"[monprobe] dumping {len(moves)} move(s)…", flush=True)
        paths, log = run_rom_monprobe(output, mgba, state, moves, args.frames, party=party)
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
        report["rom_captures"] = {mv: read_capture_status(output / "rom" / f"{mv}.sprites.tsv.capture.tsv", mv)
                                  for mv in moves}
        port_probe = {}
        report["port_captures"] = {}
        if not args.rom_only:
            for mv in moves:
                print(f"[monprobe/port] {mv}…", flush=True)
                states = {}
                pngs, labels, note = capture_port_move(output, mv, args.frames,
                                                       states=states, capture=report["port_captures"].setdefault(mv, {}), binary=binary, party=party)
                port_probe[mv] = {str(k): v for k, v in sorted(states.items())}
        report["monprobe"] = probe
        report["monprobe_rot"] = probe_rot
        report["monprobe_port"] = port_probe
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(f"Report: {output / 'report.json'}")
        return int(any(row["status"] != "complete" for group in ("rom_captures", "port_captures")
                       for row in report[group].values()))


    # ── 真机 ──
    if not args.port_only:
        t0 = time.monotonic()
        if not args.reference_run:
            print(f"[rom] driving {len(moves)} move(s)…", flush=True)
            run_rom(output, mgba, state, moves, args.frames, party=party)
        rom_captures = {mv: read_rom_capture(reference / "rom" / mv, mv) for mv in moves}
        counts = {mv: row["frames"] for mv, row in rom_captures.items()}
        report["rom_seconds"] = round(time.monotonic() - t0, 1)
        report["rom_frames"] = counts
        (output / "rom_frames.json").write_text(json.dumps(counts, indent=2))
        print(f"[rom] done in {report['rom_seconds']}s: "
              + ", ".join(f"{m}={counts[m]}" for m in moves), flush=True)
        report["rom_captures"] = rom_captures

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
        return int(any(rom_captures[mv]["status"] != "complete" or args.align not in calib[mv]["implied_align"] for mv in moves))

    # ── 端口 + 差分 ──
    results = {}
    if args.screen_and_gates:
        report["gate_comparisons"] = {}
        report["sync_entry_rng"] = args.sync_entry_rng
    for mv in moves:
        entry = {}
        results[mv] = entry
        if not args.port_only:
            entry["rom_frames"] = counts[mv]
        if args.rom_only:
            entry["complete"] = rom_captures[mv]["status"] == "complete"
            continue
        print(f"[port] {mv}…", flush=True)
        captured = {}
        states = {} if args.screen_and_gates else None
        seed = entry_rng_state(reference / "rom" / mv / "gates.tsv") if args.sync_entry_rng else None
        pngs, labels, note = capture_port_move(output, mv, args.frames, states=states,
                                               capture=captured, binary=binary, party=party, entry_rng=seed)
        entry.update(port_frames=len(pngs), port_capture=captured, port_note=note,
                     port_labels=sorted({v for v in labels.values() if v}))
        if args.port_only:
            entry["complete"] = captured["status"] == "complete"
            continue
        if setup := compare_setup_turn(rom_captures[mv], captured):
            entry["setup_turn"] = setup
        if party.held_item:
            entry["animation_items_match"] = animation_items_match(rom_captures[mv], captured)
        # 端口那一串的最后一张（`rom_frames` 比它长的尾巴都拿它当参照：
        # "尾部这 6 帧是不是与端口最后那张同一幅画"——是的话就是脚本长度的
        # 记账差，不是画面差）。
        last_port = pngs[max(pngs)] if pngs else None
        last_img = vo.load(last_port) if last_port else None
        frames = []
        for j in range(entry["rom_frames"]):
            rp = reference / "rom" / mv / f"{j:03d}.png"
            if not rp.exists():
                break
            port_frame = j - args.align
            if port_frame < 0:
                frames.append({"rom": j, "port": None, "px": None,
                               "bbox": None, "note": "before the port series"})
                continue
            op = pngs.get(port_frame)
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
        # Retain the historically calibrated shifted comparison for diagnosis.
        # Acceptance includes both edge frames at the original active indices.
        raw = []
        for number in range(min(counts[mv], len(pngs))):
            px = frames[number]["px"] if args.align == 0 else diff_px(
                vo.load(reference / "rom" / mv / f"{number:03d}.png"), vo.load(pngs[number]))[0]
            raw.append(px)
        entry["same_index"] = {"compared": len(raw), "different": [i for i, px in enumerate(raw) if px],
                               "total_px": sum(raw)}
        entry["frame_exact"] = frame_exact(rom_captures[mv], captured, len(raw), sum(raw), party)
        if args.screen_and_gates:
            entry["aligned"] = False
            if entry["rom_frames"]:
                path = reference / "rom" / mv / "gates.tsv"
                require(path.is_file(), f"{mv}: missing original counters, re-record the reference")
                gates = compare_gate_counts(path, states, check_rng=args.sync_entry_rng)
                require(gates["rom_frames"] == entry["rom_frames"], f"{mv}: incomplete counter sample")
                gates["passed"] &= rom_captures[mv]["status"] == captured["status"] == "complete"
                report["gate_comparisons"][mv] = gates
                entry["aligned"] = entry["frame_exact"] and gates["passed"]
    report["results"] = results
    report["wall_seconds"] = round(time.monotonic() - started, 1)
    (output / "report.json").write_text(json.dumps(report, indent=2))

    if args.rom_only or args.port_only:
        for mv, row in results.items():
            print(f"{mv}: {row.get('rom_frames', row.get('port_frames'))} frames, complete={row['complete']}")
        return int(any(not row["complete"] for row in results.values()))

    print(f"Full-screen RGB555 at equal frame numbers. Diagnostic offset {args.align} is in report.json.")
    print(f"{'move':16} {'ROM':>5} {'port':>5} {'compared':>8} {'different':>9} {'pixels':>10}   result")
    for mv, entry in results.items():
        raw = entry["same_index"]
        rom_status = rom_captures[mv]["status"]
        port_status = entry["port_capture"]["status"]
        if rom_status != "complete" or port_status != "complete":
            outcome = f"ROM {rom_status}, port {port_status}"
        else:
            outcome = "exact" if entry["frame_exact"] else "different"
            if args.screen_and_gates:
                gates = report["gate_comparisons"][mv]
                outcome += f", counters {'exact' if gates['passed'] else 'different'}"
        print(f"{mv:16} {entry['rom_frames']:5} {entry['port_frames']:5} {raw['compared']:8} "
              f"{len(raw['different']):9} {raw['total_px']:10}   {outcome}")
    check = "aligned" if args.screen_and_gates else "frame_exact"
    bad = [mv for mv in moves if not results[mv][check]]
    print(f"\n{len(moves) - len(bad)}/{len(moves)} moves {check.replace('_', '-')}; "
          f"incomplete or different: {','.join(bad) if bad else '-'}")
    print(f"Report: {output / 'report.json'}  ({report['wall_seconds']}s)")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
