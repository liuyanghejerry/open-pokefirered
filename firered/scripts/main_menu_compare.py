#!/usr/bin/env python3
"""主菜单对照（M851-B）—— 标题屏按 A 之后那一拍递过去的 `CB2_InitMainMenu`，
逐像素对着真机比。

M851-A 落地了 CRY 那一拍与真正的主菜单，当时的对照是在 `/private/tmp` 里一次性做
的（`rom.sav` 手驱出来、端口侧手写一份 `save.json`）。这个脚本把那套实验变成可复
跑的三层：

(a) setup   —— 造 ROM 侧的存档固定装置。在 `--output` 里放一份**隔离的 ROM 拷
   贝**（`shutil.copy`，`assets/` 那份只读，`.sav` 也只落在拷贝旁边），用
   `tools/mgba/visual.lua` 驱一遍"开机 → 开场 → 卧室 → START → SAVE → YES"，
   把 mGBA 写出的 `<rom>.sav` 缓存成 `--output/rom_fixture.sav`。`--rom-sav PATH`
   给了就直接用那份（跳过驱动），同一目录重跑也会直接吃缓存。
(b) menu    —— **门控**。ROM 侧用 (a) 的 `.sav` 抓两态（CONTINUE 与光标移到
   NEW GAME），端口侧把 `.sav` 里读出来的存档字段（名字 / 时间 / 图鉴 / 徽章 /
   性别 / 窗口框类型）写成一份端口格式的 `save.json`，在临时 cwd 里跑 CLI 抓同
   样两态，量化到 5bit 后逐像素比，**要求 0 像素**。
(c) no_save —— **报告，不门控**。另用一份没有 `.sav` 的 ROM 拷贝，2 帧栅格扫出
   白淡出的每一格，端口同样扫一遍；报告两边的起跳差与每格的间隔。

`--rom-sav` 的意思：拿你自己那份 .sav（比如 M851-A 复核时用的
`/private/tmp/m851b/rom.sav`），跳过 (a) 的驱动。

  python3 scripts/main_menu_compare.py --output ../tmp/m851-menu
  python3 scripts/main_menu_compare.py --output ../tmp/m851-menu \\
      --rom-sav /private/tmp/m851b/rom.sav
  python3 scripts/main_menu_compare.py --output ../tmp/m851-menu --skip-no-save

注意：`tools/mgba/visual_script.txt` 是**全局共享**的 sidecar，任何两条 mGBA 驱动
都不能并行（本脚本自己是串行的；跟 `boot_compare.py` / `title_compare.py`
别同时跑）。同一份 mGBA 用同一个 `--rom-sav` 时结果可复现。

退出码：门控层（setup 拿不到有效存档、或 (b) 两态有任何一个像素不同）失败就 1。
"""
import argparse
import collections
import json
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ROOT, ensure_mgba, require

ROM_FILE = ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
# 默认值；`main()` 里会过一遍 `frlg.ensure_mgba()`（缺了就照
# tools/mgba/headless.c 现编，编不出来报错退出）。
MGBA = MGBA_HEADLESS
PORT_BIN = ROOT / "target" / "release" / "firered-app"
# 端口侧 `save.json` 的模板（仓库里跟踪着的那份，测试跑出来的完整存档）。
SAVE_TEMPLATE = ROOT / "crates" / "firered-app" / "save.json"
POKEDEX_JSON = ROOT / "assets" / "pokedex.json"
FLAGS_JSON = ROOT / "assets" / "flags.json"
# 玩家的名字在存档里是**游戏自己的字符码**（'A' = 0xBB，不是 ASCII），转换器从
# `charmap.txt` 生成的那张码表就是解码器。
CHARMAP_JSON = ROOT / "assets" / "font" / "charmap.json"

# 开机帧：A 是 `Task_TitleScreenMain` 那一下（`--boot --frames` 与 `wait` 是同一个
# 时钟，端口那边 1750 就是 `--boot-input "1750:A"`）。
TAP_FRAME = 1750
# ROM 侧第一态：`wait 1750; tap A; wait 200; shot`（shot 自己走一帧，所以标签
# = 累计帧数 - 2）。第二态再加 `tap DOWN; wait 40; shot`。
ROM_WAIT_AFTER_TAP = 200
ROM_WAIT_AFTER_DOWN = 40
# 端口侧光标那一格：菜单的淡入在 ~1918 结束，1950 落在安定期里。
PORT_DOWN_FRAME = 1950

# (c) 那条路：白淡出的 2 帧栅格。`wait W; shot` 抓到的标签是 W + 1753，所以
# W = 87 时采到的是偶数帧 —— 淡出每一格正落在偶数帧上（端口 1844/1846/…，
# ROM 1846/1848/…），栅格不跟它错开。
NOSAVE_WAIT_AFTER_TAP = 87
NOSAVE_SAMPLES = 45
# M856: the white fade's steps are gated, not just reported. The port's *work*
# frames line up with the ROM's frame for frame (that is what this file's (d)
# layer and title_compare's tiers show), but the ROM's scan index skips a frame
# every ~19 (M855: the sprite callbacks do not run on it) — five of them fall
# between the tap and the fade, so every step lands 5 labels earlier in the
# port. Measure: the first step is ROM 1849 / port 1844 and all eight keep the
# same -5 (`--rom-sav` runs reproducibly; the skips are deterministic).
NOSAVE_STEP_OFFSET = -5
# The burst the gated comparison runs on: the first step sits at ~1844-1850,
# the last at ~1858-1864.
NOSAVE_BURST = (1838, 1872)
# 白淡出每一格的主色（`BlendPalette(0, RGB_WHITE, y)` 的 8bit 展开，y = 2,4,…,16）。
FADE_STEPS = [24, 57, 90, 123, 156, 189, 222, 255]
# 菜单第一帧的整屏色：CRY 留在 PAL RAM 里的陈旧白（0x7FFF）被 `BLDY = 7` 压暗，
# 白 → (144,143,143)（src/title.rs 的 `darken`：R 走 a - a*7/16、G/B 走
# floor(a*9/16)）。
MENU_GREY = (144, 143, 143)
# 逐帧细化扫描的窗口宽度：栅格只能把起点定位到 ±1 格，起点前后各扫这么多帧。
REFINE_BACK = 8
REFINE_FORWARD = 2
# "菜单第一帧"那个扫描窗口（挂在淡出起点上：ROM 的 init 在淡出起点后约 40 帧）。
GREY_WINDOW = (34, 56)
# (d) 交棒那一段：`Task_NewGameScene` 的 11 格 + Controls Guide 的入场淡入。
# 两端各自找自己的 X（白屏第一帧 - 4：case 2 的 `BLDCNT = 0` 写在 X+3、下一帧
# 才是白，所以白屏的第一帧是 X+4），再从 X 起逐帧比 35 帧。
HANDOVER_SCAN = (1885, 1932)
HANDOVER_FRAMES = 35

# flash 存档：4KiB 一扇区，页脚里 id/checksum/signature/counter。
SECTOR_SIZE = 0x1000
SECTOR_DATA_SIZE = 3968
SECTOR_SIGNATURE = 0x08012025
SECTOR_ID_SAVEBLOCK2 = 0
SECTOR_ID_SAVEBLOCK1 = (1, 2, 3, 4)

# `struct SaveBlock2`（include/global.h:327-359）。
SB2_PLAYER_NAME = 0x00
SB2_PLAYER_GENDER = 0x08
SB2_PLAY_TIME_HOURS = 0x0E  # u16
SB2_PLAY_TIME_MINUTES = 0x10  # u8（后面 0x11 是秒，所以只读 u8）
SB2_OPTIONS = 0x14  # u16：textSpeed:3 | windowFrameType:5 | …
SB2_POKEDEX_OWNED = 0x18 + 0x10  # `struct Pokedex.owned[52]`
# `struct SaveBlock1`：旗标区在 +0xEE0，一位一个旗标（`FlagGet`）。
SB1_FLAGS = 0xEE0
KANTO_DEX_COUNT = 151


# ── ROM 侧 ──────────────────────────────────────────────────────────────

def run_rom(work: Path, rom: Path, script_lines, tag: str) -> str:
    """跑一次 headless mGBA（`visual.lua` 的行命令），返回日志文本。

    sidecar 是全局共享的，所以调用方必须串行（本脚本内部全串行）。
    """
    script = work / f"{tag}.txt"
    log = work / f"{tag}.log"
    script.write_text("\n".join(script_lines) + "\n")
    sidecar = ROOT / "tools" / "mgba" / "visual_script.txt"
    sidecar.write_text(f"{script}\n{log}\n")
    proc = subprocess.run(
        [str(MGBA), str(rom), "visual.lua"],
        cwd=str(ROOT / "tools" / "mgba"),
        capture_output=True,
        text=True,
        timeout=900,
    )
    require(
        "script finished" in proc.stdout + proc.stderr,
        f"mGBA 驱动 {tag} 挂了：{(proc.stderr or proc.stdout)[-400:]}",
    )
    require(log.exists(), f"mGBA 驱动 {tag} 没写出日志")
    return log.read_text()


def shot_label(log_text: str, png: Path) -> int:
    """一条 `shot` 的**标签**：`wait N; shot` 抓到的帧就是标签 N。

    `shot` 自己走一帧（`run_frames(1)` 然后截图），而 `wait N` 之后计数器是
    N+1，所以截图那一帧的计数器是 N+2 —— 标签 = 计数器 - 2。
    """
    counter = None
    for line in log_text.splitlines():
        parts = line.split()
        if len(parts) >= 3 and parts[1] == "shot" and parts[2] == str(png):
            counter = int(parts[0].split("=")[1])
    require(counter is not None, f"日志里找不到 {png} 的 shot 行")
    return counter - 2


def rom_single_shot(work: Path, rom: Path, png: Path, label: int, tag: str) -> None:
    """抓 ROM 的某一帧（`wait F; tap A; wait L-F-2; shot`）—— 一发一只抓一帧，
    标签就是 `L`（单发才没有 2 帧栅格的相位歧义）。"""
    log = run_rom(
        work,
        rom,
        [f"wait {TAP_FRAME}", "tap A", f"wait {label - TAP_FRAME - 2}", f"shot {png}"],
        tag,
    )
    require(shot_label(log, png) == label, f"{tag}: 抓到的标签不是 {label}")


def port_shot(save_dir: Path, png: Path, frame: int, taps: str) -> None:
    """跑一次端口 CLI 抓某一帧。`save_dir` 既是 cwd（端口把存档读成 cwd 相对的
    `save.json`）也是产物的落点。"""
    subprocess.run(
        [
            str(PORT_BIN),
            "--screenshot",
            str(png),
            "--boot",
            "--frames",
            str(frame),
            "--boot-input",
            taps,
        ],
        cwd=str(save_dir),
        check=True,
        capture_output=True,
        timeout=300,
    )
    require(png.exists(), f"端口没写出 {png}")


def q(path) -> Image.Image:
    """量化到 5bit 通道（GBA 的调色板精度）再比。"""
    return Image.open(path).convert("RGB").point(lambda v: (v >> 3) << 3)


def diff_px(a: Image.Image, b: Image.Image) -> int:
    d = ImageChops.difference(a, b)
    return sum(1 for p in d.get_flattened_data() if p != (0, 0, 0))


def dominant(path) -> tuple:
    """一帧里最多的那个颜色（整帧的众数；这一屏整屏就几个色块，够用）。

    注意**不要**过 `q()`：白淡出每一格是 `expand5(blend(0, RGB_WHITE, y))` 的整数
    值（24/57/90/…/255），5bit 量化会把 57 变成 56、255 变成 248。
    """
    im = Image.open(path).convert("RGB")
    return collections.Counter(im.get_flattened_data()).most_common(1)[0][0]


def panel(out: Path, name: str, rom_png, ours_png) -> None:
    rom, ours = q(rom_png), q(ours_png)
    p = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
    p.paste(Image.open(rom_png).convert("RGB"), (0, 0))
    p.paste(Image.open(ours_png).convert("RGB"), (250, 0))
    heat = ImageChops.difference(rom, ours).convert("L")
    p.paste(Image.merge("RGB", (heat, Image.new("L", heat.size, 0), Image.new("L", heat.size, 0))), (500, 0))
    p.resize((p.width * 2, p.height * 2), Image.NEAREST).save(out / name)


# ── flash 存档的读法 ────────────────────────────────────────────────────

def read_sectors(sav: bytes) -> tuple:
    """`(每个 id 的活扇区, 每个 id 的 counter)`。

    一份 128KiB 的 flash 有 32 个 4KiB 扇区：槽 1 = id 0..13、槽 2 = 14..27 是镜
    像，28..31 是 Hall of Fame / Trainer Tower。同一个 id 出现两次时取 `counter`
    大的那一份（`TryLoadSaveData` 就是这么挑活槽的）。
    """
    best = {}
    for i in range(len(sav) // SECTOR_SIZE):
        sec = sav[i * SECTOR_SIZE : (i + 1) * SECTOR_SIZE]
        if len(sec) < SECTOR_SIZE:
            break
        sig = int.from_bytes(sec[0xFF8:0xFFC], "little")
        if sig != SECTOR_SIGNATURE:
            continue
        sid = int.from_bytes(sec[0xFF4:0xFF6], "little")
        counter = int.from_bytes(sec[0xFFC:0x1000], "little")
        if sid not in best or counter > best[sid][1]:
            best[sid] = (sec, counter)
    return ({k: v[0] for k, v in best.items()}, {k: v[1] for k, v in best.items()})


def flag_get(sb1: bytes, flag_id: int) -> bool:
    byte = sb1[SB1_FLAGS + (flag_id >> 3)]
    return (byte >> (flag_id & 7)) & 1 != 0


def save_fixture_fields(sav: bytes) -> dict:
    """从 .sav 里读出主菜单需要的那几项（名字 / 时间 / 图鉴 / 徽章 / 性别 / 框）。"""
    sectors, counters = read_sectors(sav)
    require(
        SECTOR_ID_SAVEBLOCK2 in sectors
        and all(i in sectors for i in SECTOR_ID_SAVEBLOCK1),
        "这份 .sav 里没有 SaveBlock2 (id 0) 或 SaveBlock1 (id 1..4) 的活扇区 —— "
        "不是一份 FRLG 的存档",
    )
    sb2 = sectors[SECTOR_ID_SAVEBLOCK2]
    sb1 = b"".join(sectors[i][:SECTOR_DATA_SIZE] for i in SECTOR_ID_SAVEBLOCK1)
    charmap = json.loads(CHARMAP_JSON.read_text())
    inv = {v: k for k, v in charmap.items()}
    raw = bytes(sb2[SB2_PLAYER_NAME : SB2_PLAYER_NAME + 8]).split(b"\xff")[0].split(b"\x00")[0]
    name = "".join(inv.get(b, "?") for b in raw)
    hours = int.from_bytes(sb2[SB2_PLAY_TIME_HOURS : SB2_PLAY_TIME_HOURS + 2], "little")
    minutes = sb2[SB2_PLAY_TIME_MINUTES]
    options = int.from_bytes(sb2[SB2_OPTIONS : SB2_OPTIONS + 2], "little")
    owned = sb2[SB2_POKEDEX_OWNED : SB2_POKEDEX_OWNED + 52]
    # 图鉴的 caught 位数组按**全国序号 - 1** 编号，Kanto 那 151 个就是前 151 位；
    # 没开全国图鉴时 ROM 印的就是这个数，开了就印整张数组的 popcount。
    national_caught = sum(bin(b).count("1") for b in owned)
    kanto_caught = sum(bin(b).count("1") for b in owned[: (KANTO_DEX_COUNT + 7) // 8])
    # 只认前 151 位的第 151 位（最后那个字节多出来的位不算）。
    extra = (KANTO_DEX_COUNT % 8) and (
        bin(owned[KANTO_DEX_COUNT // 8] & ~((1 << (KANTO_DEX_COUNT % 8)) - 1)).count("1")
    )
    kanto_caught -= extra or 0
    flags = json.loads(FLAGS_JSON.read_text())["flags"]

    def flag(name_: str) -> bool:
        return flag_get(sb1, flags[name_])

    badges = sum(1 for i in range(1, 9) if flag(f"FLAG_BADGE{i:02}_GET"))
    return {
        "player_name": name,
        "player_female": sb2[SB2_PLAYER_GENDER] != 0,
        "play_time_hours": hours,
        "play_time_minutes": minutes,
        "play_frames": (hours * 3600 + minutes * 60) * 60,
        "window_frame_type": (options >> 3) & 0x1F,
        "dex_flag": flag("FLAG_SYS_POKEDEX_GET"),
        "national_dex": flag("FLAG_SYS_NATIONAL_DEX"),
        "mystery_gift": flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"),
        "kanto_caught": kanto_caught,
        "national_caught": national_caught,
        "badges": badges,
        "sector_counters": {str(k): v for k, v in sorted(counters.items())},
    }


def kanto_species(n: int) -> list:
    """端口 `save.json` 的 `dex_caught` 要的是种族名；`assets/pokedex.json` 是
    全国序（下标 0 = "NONE"、1 = BULBASAUR），Kanto 那 151 个就是前 151 项。"""
    dex = json.loads(POKEDEX_JSON.read_text())
    names = [sp["name"] for sp in dex["species"][1 : 1 + KANTO_DEX_COUNT]]
    require(len(names) == KANTO_DEX_COUNT, "pokedex.json 的前 151 项不是 Kanto 图鉴")
    return names[:n]


def write_port_save(path: Path, fields: dict) -> None:
    """照端口的 `save.json` 格式写一份（模板是仓库里那份完整存档，只改菜单读的
    那几项）。"""
    require(SAVE_TEMPLATE.exists(), f"没有端口存档模板 {SAVE_TEMPLATE}")
    save = json.loads(SAVE_TEMPLATE.read_text())
    save["player_name"] = fields["player_name"]
    save["player_female"] = fields["player_female"]
    save["play_frames"] = fields["play_frames"]
    save["frame_type"] = min(fields["window_frame_type"], 9)
    # 端口 `print_dex_count`：开了全国图鉴就数整份 `dex_caught`，没开只数全国序号
    # ≤ 151 的那些。所以喂进去的名单按 ROM 那一侧的口径挑。
    watched = fields["national_caught"] if fields["national_dex"] else fields["kanto_caught"]
    save["dex_caught"] = kanto_species(min(watched, KANTO_DEX_COUNT))
    if fields["national_dex"] and watched > KANTO_DEX_COUNT:
        print(
            f"note: 存档开了全国图鉴、caught {watched} 种（多于 Kanto 151）—— "
            "端口那边只能喂 Kanto 的 151 个名字，POKéDEX 行会少印"
        )
    flags = [
        f
        for f in save.get("flags", [])
        if f
        not in {
            "FLAG_SYS_POKEDEX_GET",
            "FLAG_SYS_NATIONAL_DEX",
            "FLAG_SYS_MYSTERY_GIFT_ENABLED",
            *[f"FLAG_BADGE{i:02}_GET" for i in range(1, 9)],
        }
    ]
    if fields["dex_flag"]:
        flags.append("FLAG_SYS_POKEDEX_GET")
    if fields["national_dex"]:
        flags.append("FLAG_SYS_NATIONAL_DEX")
    if fields["mystery_gift"]:
        flags.append("FLAG_SYS_MYSTERY_GIFT_ENABLED")
    flags.extend(
        f"FLAG_BADGE{i:02}_GET" for i in range(1, min(fields["badges"], 8) + 1)
    )
    save["flags"] = flags
    path.write_text(json.dumps(save))


# ── (a) setup ───────────────────────────────────────────────────────────

def build_fixture(out: Path, rom_sav, args) -> tuple:
    """`(rom_fixture.sav 的路径, 来源说明)`。"""
    cache = out / "rom_fixture.sav"
    if rom_sav is not None:
        require(rom_sav.exists(), f"--rom-sav 指向的 {rom_sav} 不存在")
        shutil.copy(rom_sav, cache)
        return cache, f"cli:{rom_sav}"
    if cache.exists() and not args.force_setup:
        return cache, "cache"
    # 现场驱一次：隔离目录里放一份 ROM 拷贝，**不放 .sav**（flash 从空开始），
    # 存盘之后 mGBA 会把 <rom>.sav 写在它旁边。
    setup = out / "rom_setup"
    setup.mkdir(parents=True, exist_ok=True)
    rom = setup / "rom.gba"
    shutil.copy(ROM_FILE, rom)
    for stale in (setup / "rom.sav", cache):
        if stale.exists():
            stale.unlink()
    lines = []
    lines += ["wait 1900", "hold START 8", "wait 90", "hold A 4", "wait 60"]
    # 开场电影的 146 次"按 A 走一页"。
    for _ in range(146):
        lines += ["hold A 4", "wait 40"]
    lines += ["wait 300"]
    lines += ["hold A 4", "wait 60"] * 30 + ["hold B 4", "wait 40"] * 2
    lines += ["hold DOWN 18", "wait 60"]
    # 卧室里开 START → SAVE（BAG / <名字> / SAVE / OPTION / EXIT，第 3 行）。
    lines += ["hold START 8", "wait 60", "hold DOWN 4", "wait 20", "hold DOWN 4", "wait 20"]
    lines += ["hold A 8", "wait 90"]  # 开 YES/NO
    # YES/NO 那一拍要等方框印完才吃 A：隔一段再按几下（多余的那几下落在场地里
    # 没有副作用），确认键与收尾都不漏。
    for _ in range(4):
        lines += ["hold A 8", "wait 200"]
    lines += ["wait 200"]
    run_rom(setup, rom, lines, "save_drive")
    produced = setup / "rom.sav"
    require(
        produced.exists(),
        "setup 没驱出 .sav —— 存档那一下没落盘（看 rom_setup/save_drive.log）",
    )
    sectors, _ = read_sectors(produced.read_bytes())
    require(
        SECTOR_ID_SAVEBLOCK2 in sectors
        and all(i in sectors for i in SECTOR_ID_SAVEBLOCK1),
        "setup 驱出来的 .sav 没有有效的 SaveBlock2/SaveBlock1 扇区",
    )
    shutil.copy(produced, cache)
    return cache, "drive"


# ── 主流程 ──────────────────────────────────────────────────────────────

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--output", type=Path, default=SCRATCH_ROOT / "m851-menu", help="证据目录")
    ap.add_argument(
        "--rom-sav",
        type=Path,
        default=None,
        help="直接用这份 .sav（跳过 setup 的驱动）；不给就用 --output/rom_fixture.sav 缓存，"
        "没有缓存才现驱一遍",
    )
    ap.add_argument("--force-setup", action="store_true", help="忽略缓存，重新驱一遍存档")
    ap.add_argument("--skip-menu", action="store_true", help="跳过 (b) 门控层")
    ap.add_argument("--skip-no-save", action="store_true", help="跳过 (c) 无存档那条路")
    ap.add_argument("--skip-handover", action="store_true", help="跳过 (d) 交棒那一段")
    args = ap.parse_args()
    # M871: /tmp 里的 mGBA 驱动缺失就现编（`frlg.ensure_mgba`）。
    global MGBA
    MGBA = ensure_mgba()
    out = args.output
    out.mkdir(parents=True, exist_ok=True)
    require(PORT_BIN.exists(), f"没有端口二进制 {PORT_BIN}（先 cargo build -p firered-app --release）")

    report = {"tiers": {}, "verdict": "pass"}
    failures = 0

    # ── (a) setup ───────────────────────────────────────────────────────
    fixture, source = build_fixture(out, args.rom_sav, args)
    fields = save_fixture_fields(fixture.read_bytes())
    if fields["window_frame_type"] > 9:
        print(f"note: 存档里的窗口框类型是 {fields['window_frame_type']}，port 只有 10 种（会按 %10 取）")
    report["setup"] = {
        "source": source,
        "rom_sav": str(fixture),
        "player_name": fields["player_name"],
        "player_female": fields["player_female"],
        "play_time": f"{fields['play_time_hours']}:{fields['play_time_minutes']:02d}",
        "play_frames": fields["play_frames"],
        "play_frames_note": "(hours*3600 + minutes*60) * 60 —— 落在同一分钟里，"
        "端口 print_play_time 的 60 帧一秒",
        "window_frame_type": fields["window_frame_type"],
        "dex_flag": fields["dex_flag"],
        "national_dex": fields["national_dex"],
        "mystery_gift": fields["mystery_gift"],
        "kanto_caught": fields["kanto_caught"],
        "national_caught": fields["national_caught"],
        "badges": fields["badges"],
        "sector_counters": fields["sector_counters"],
    }
    print(json.dumps({"setup": report["setup"]}, ensure_ascii=False))

    # ROM 侧的抓帧目录（ROM 拷贝 + .sav 都在 --output 里，assets/ 只读）。
    rom_dir = out / "rom_menu"
    rom_dir.mkdir(parents=True, exist_ok=True)
    rom = rom_dir / "rom.gba"
    if not rom.exists():
        shutil.copy(ROM_FILE, rom)
    shutil.copy(fixture, rom_dir / "rom.sav")

    if not args.skip_menu:
        cont_png = out / "rom_menu_continue.png"
        new_png = out / "rom_menu_newgame.png"
        log = run_rom(
            out,
            rom,
            [
                f"wait {TAP_FRAME}",
                "tap A",
                f"wait {ROM_WAIT_AFTER_TAP}",
                f"shot {cont_png}",
                "tap DOWN",
                f"wait {ROM_WAIT_AFTER_DOWN}",
                f"shot {new_png}",
            ],
            "menu",
        )
        cont_label = shot_label(log, cont_png)
        new_label = shot_label(log, new_png)

        # 端口侧：把存档写成端口格式，cwd 必须是放 save.json 的那个目录。
        port_dir = out / "port"
        port_dir.mkdir(parents=True, exist_ok=True)
        write_port_save(port_dir / "save.json", fields)
        tier = {"rom_sav": str(fixture), "save_json": str(port_dir / "save.json")}
        for tag, rom_png, label, taps in (
            ("continue", cont_png, cont_label, f"{TAP_FRAME}:A"),
            ("new_game", new_png, new_label, f"{TAP_FRAME}:A,{PORT_DOWN_FRAME}:DOWN"),
        ):
            ours_png = out / f"ours_menu_{tag}.png"
            port_shot(port_dir, ours_png, label, taps)
            n = diff_px(q(rom_png), q(ours_png))
            tier[tag] = {
                "boot_frame": label,
                "port_boot_input": taps,
                "diff_px": n,
                "full_frame": True,
            }
            if n:
                failures += 1
            panel(out, f"cmp_main_menu_{tag}.png", rom_png, ours_png)
        report["tiers"]["menu"] = tier
        print(json.dumps({"menu": {k: v for k, v in tier.items() if k != "save_json"}}))

    # ── (c) 无存档那条路（报告，不门控）────────────────────────────────
    if not args.skip_no_save:
        nosave = out / "rom_nosave"
        nosave.mkdir(parents=True, exist_ok=True)
        rom_ns = nosave / "rom.gba"
        if not rom_ns.exists():
            shutil.copy(ROM_FILE, rom_ns)
        # 隔离目录里不放 .sav：mGBA 自己会建一份全 0xFF 的（flash 空）。
        stale = nosave / "rom.sav"
        if stale.exists():
            stale.unlink()
        pngs = [out / f"rom_nosave_{k:02d}.png" for k in range(NOSAVE_SAMPLES)]
        lines = [f"wait {TAP_FRAME}", "tap A", f"wait {NOSAVE_WAIT_AFTER_TAP}"]
        for png in pngs:
            lines += ["wait 1", f"shot {png}"]
        log = run_rom(out, rom_ns, lines, "nosave")
        rom_ramp = {shot_label(log, p): dominant(p) for p in pngs}
        ours_ramp = {}
        port_ns = out / "port_nosave"
        port_ns.mkdir(parents=True, exist_ok=True)
        for label in sorted(rom_ramp):
            png = out / f"ours_nosave_{label}.png"
            port_shot(port_ns, png, label, f"{TAP_FRAME}:A")
            ours_ramp[label] = dominant(png)

        def step_frame(ramp: dict, step: int):
            """这一格（灰阶）第一次出现的帧；灰阶取 R 通道（三通道相等）。"""
            for label in sorted(ramp):
                if ramp[label][0] >= step:
                    return label
            return None

        def rom_fine(labels, tag_prefix):
            return {
                label: (
                    rom_single_shot(
                        out, rom_ns, out / f"{tag_prefix}_{label}.png", label, f"{tag_prefix}_{label}"
                    ),
                    dominant(out / f"{tag_prefix}_{label}.png"),
                )[1]
                for label in labels
            }

        def ours_fine(labels, tag_prefix):
            return {
                label: (
                    port_shot(port_ns, port_ns / f"{tag_prefix}_{label}.png", label, f"{TAP_FRAME}:A"),
                    dominant(port_ns / f"{tag_prefix}_{label}.png"),
                )[1]
                for label in labels
            }

        rom_steps = {s: step_frame(rom_ramp, s) for s in FADE_STEPS}
        ours_steps = {s: step_frame(ours_ramp, s) for s in FADE_STEPS}
        # 逐帧连拍（两边各一遍），把每一格第一次出现的那一帧量准 —— 栅格量不出
        # 奇偶，门控就落在这里。
        blo, bhi = NOSAVE_BURST
        rom_burst_pngs = [out / f"rom_nosave_burst_{L}.png" for L in range(blo, bhi + 1)]
        if not all(p.exists() for p in rom_burst_pngs):
            lines = [f"wait {TAP_FRAME}", "tap A", f"wait {blo - TAP_FRAME - 2}"]
            for png in rom_burst_pngs:
                lines += ["wait 0", f"shot {png}"]
            run_rom(out, rom_ns, lines, "nosave_burst")
        require(
            all(p.exists() for p in rom_burst_pngs),
            "无存档那一路的白淡出连拍没抓全",
        )
        rom_frame_ramp = {
            L: dominant(p) for L, p in zip(range(blo, bhi + 1), rom_burst_pngs)
        }
        burst_dir = out / "port_nosave_burst"
        burst_dir.mkdir(parents=True, exist_ok=True)
        ours_frame_ramp = {}
        for L in range(blo, bhi + 1):
            png = burst_dir / f"ours_{L}.png"
            if not png.exists():
                port_shot(burst_dir, png, L, f"{TAP_FRAME}:A")
            ours_frame_ramp[L] = dominant(png)
        rom_frame_steps = {s: step_frame(rom_frame_ramp, s) for s in FADE_STEPS}
        ours_frame_steps = {s: step_frame(ours_frame_ramp, s) for s in FADE_STEPS}
        step_offsets = {
            s: (ours_frame_steps[s] - rom_frame_steps[s])
            for s in FADE_STEPS
            if rom_frame_steps[s] is not None and ours_frame_steps[s] is not None
        }
        # ROM 的扫描索引在这段里吞掉的帧：白淡出每一格停两帧，所以"与前后都相同"
        # 的那一帧就是被吞掉的（M855：那一帧精灵回调没跑）。扣掉它们才是**工作帧**，
        # 端口那条时钟与它逐格同帧 —— 这才是门控要断言的东西。
        # 只在**白淡出的爬升段之内**找被吞的帧：那里每一格停两帧是铁的，出现三帧
        # 就是多出来的一帧；爬升段之外的静态（全白那几帧、开场的静止）分不出来，
        # 也不需要 —— 它们要么在起跳之前（被 NOSAVE_STEP_OFFSET 那个常数吸收），
        # 要么在两个基准之间。
        ramp_lo = min(v for v in rom_frame_steps.values() if v is not None)
        ramp_hi = max(v for v in rom_frame_steps.values() if v is not None)
        rom_skips = [
            L
            for L in range(ramp_lo + 1, ramp_hi)
            if rom_frame_ramp[L] == rom_frame_ramp[L - 1] == rom_frame_ramp[L + 1]
        ]

        def work(L):
            return L - sum(1 for sk in rom_skips if sk < L)

        if len(step_offsets) == len(FADE_STEPS):
            first = FADE_STEPS[0]
            rom_w = work(rom_frame_steps[first])
            ours_w = ours_frame_steps[first]
            work_steps = {}
            bad = {}
            for step in FADE_STEPS:
                got = ours_frame_steps[step] - ours_w
                want = work(rom_frame_steps[step]) - rom_w
                work_steps[str(step)] = {"rom_work": want, "ours_work": got}
                if got != want:
                    bad[str(step)] = {"rom_work": want, "ours_work": got}
            if bad:
                failures += 1
                print(f"no_save gate: 工作帧上逐格不对：{bad}（ROM 吞帧 {rom_skips}）")
            if step_offsets[first] != NOSAVE_STEP_OFFSET:
                failures += 1
                print(
                    f"no_save gate: 起跳那一格的扫描标号差不是 {NOSAVE_STEP_OFFSET}"
                    f"（量到 {step_offsets[first]}）"
                )
        else:
            failures += 1
            print("no_save gate: 连拍的窗口里没量全八格")
        # 第一格（灰阶 24）前后逐帧各扫一遍：这才是"起跳差"的准确值。
        first = FADE_STEPS[0]
        rom_start = rom_steps.get(first)
        ours_start = ours_steps.get(first)
        refine = {}
        if rom_start is not None and ours_start is not None:
            fine_labels = list(range(rom_start - REFINE_BACK, rom_start + REFINE_FORWARD + 1))
            ours_scan = ours_fine(fine_labels, "ours_fine")
            rom_scan = rom_fine(fine_labels, "rom_fine")
            rom_exact = next((l for l in fine_labels if rom_scan[l][0] >= first), None)
            ours_exact = next((l for l in fine_labels if ours_scan[l][0] >= first), None)
            # 菜单第一帧（陈旧白被压暗那一屏）：挂在淡出起点上再扫一段。
            grey_labels = list(
                range(rom_start + GREY_WINDOW[0], rom_start + GREY_WINDOW[1] + 1)
            )
            rom_grey = rom_fine(grey_labels, "rom_grey")
            ours_grey = ours_fine(grey_labels, "ours_grey")
            refine = {
                "fine_window": fine_labels,
                "rom_first_step": rom_exact,
                "ours_first_step": ours_exact,
                "port_early_by_exact": (ours_exact - rom_exact)
                if (rom_exact is not None and ours_exact is not None)
                else None,
                "rom_ramp": {str(k): v for k, v in rom_scan.items()},
                "ours_ramp": {str(k): v for k, v in ours_scan.items()},
                "menu_grey_window": grey_labels,
                "rom_menu_first_grey": next(
                    (l for l in grey_labels if rom_grey[l] == MENU_GREY), None
                ),
                "ours_menu_first_grey": next(
                    (l for l in grey_labels if ours_grey[l] == MENU_GREY), None
                ),
                "menu_grey_note": f"整屏 {MENU_GREY}（陈旧白被 BLDY 7 压暗）第一次出现的那一帧"
                " —— 菜单 init 的 +2 帧",
            }
        rom_intervals = [
            rom_steps[b] - rom_steps[a]
            for a, b in zip(FADE_STEPS, FADE_STEPS[1:])
            if rom_steps[a] is not None and rom_steps[b] is not None
        ]
        ours_intervals = [
            ours_steps[b] - ours_steps[a]
            for a, b in zip(FADE_STEPS, FADE_STEPS[1:])
            if ours_steps[a] is not None and ours_steps[b] is not None
        ]
        start_delta = (
            ours_steps[FADE_STEPS[0]] - rom_steps[FADE_STEPS[0]]
            if rom_steps[FADE_STEPS[0]] is not None and ours_steps[FADE_STEPS[0]] is not None
            else None
        )
        report["tiers"]["no_save"] = {
            "note": "报告，不门控：白淡出每一格的主色（BlendPalette(0, RGB_WHITE, y) 的 8bit 展开）"
            "第一次出现的帧，两边各扫一遍",
            "rom_gray_steps": {str(k): v for k, v in rom_steps.items()},
            "ours_gray_steps": {str(k): v for k, v in ours_steps.items()},
            "rom_intervals": rom_intervals,
            "ours_intervals": ours_intervals,
            "port_early_by_grid": start_delta,
            "step_offset": NOSAVE_STEP_OFFSET,
            "rom_skips": rom_skips,
            "work_steps": work_steps,
            "rom_frame_steps": {str(k): v for k, v in rom_frame_steps.items()},
            "ours_frame_steps": {str(k): v for k, v in ours_frame_steps.items()},
            "step_offsets": {str(k): v for k, v in step_offsets.items()},
            **refine,
            "rom_ramp": {str(k): v for k, v in sorted(rom_ramp.items())},
            "ours_ramp": {str(k): v for k, v in sorted(ours_ramp.items())},
        }
        print(
            json.dumps(
                {
                    "no_save": {
                        "rom_gray_steps": rom_steps,
                        "ours_gray_steps": ours_steps,
                        "rom_intervals": rom_intervals,
                        "ours_intervals": ours_intervals,
                        "port_early_by_grid": start_delta,
                        "rom_first_step": refine.get("rom_first_step"),
                        "ours_first_step": refine.get("ours_first_step"),
                        "port_early_by_exact": refine.get("port_early_by_exact"),
                        "rom_menu_first_grey": refine.get("rom_menu_first_grey"),
                        "ours_menu_first_grey": refine.get("ours_menu_first_grey"),
                    }
                }
            )
        )

    # ── (d) 交棒那一段（门控）───────────────────────────────────────────
    if not args.skip_handover:
        lo, hi = HANDOVER_SCAN
        # 这一段走的是**无存档**那条路（菜单立刻执行 `StartNewGameScene`）：
        # 另用一份没有 .sav 的 ROM 拷贝，存档也不放在端口的 cwd 里。
        hand_rom_dir = out / "rom_handover"
        hand_rom_dir.mkdir(parents=True, exist_ok=True)
        hand_rom = hand_rom_dir / "rom.gba"
        if not hand_rom.exists():
            shutil.copy(ROM_FILE, hand_rom)
        if (hand_rom_dir / "rom.sav").exists():
            (hand_rom_dir / "rom.sav").unlink()
        # ROM 侧：一发连拍（`wait 0; shot` —— shot 自己走一帧，所以一轮一帧）。
        rom_pngs = [out / f"rom_hand_{L}.png" for L in range(lo, hi + 1)]
        lines = [f"wait {TAP_FRAME}", "tap A", f"wait {lo - TAP_FRAME - 2}"]
        for png in rom_pngs:
            lines += ["wait 0", f"shot {png}"]
        log = run_rom(out, hand_rom, lines, "handover")
        rom_scan = {shot_label(log, p): dominant(p) for p in rom_pngs}
        # 端口侧：一帧一次 CLI。
        port_ns2 = out / "port_handover"
        port_ns2.mkdir(parents=True, exist_ok=True)
        if (port_ns2 / "save.json").exists():
            (port_ns2 / "save.json").unlink()  # 这一段要的是无存档那条路
        ours_scan = {}
        for L in range(lo, hi + 1):
            png = out / f"ours_hand_{L}.png"
            port_shot(port_ns2, png, L, f"{TAP_FRAME}:A")
            ours_scan[L] = dominant(png)

        def first_white_after_grey(scan):
            """白屏的第一帧：前面一帧还是主菜单那层压暗过的 (144,143,143)。"""
            for L in sorted(scan):
                if scan[L] == (255, 255, 255) and scan.get(L - 1) == MENU_GREY:
                    return L
            return None

        rom_white = first_white_after_grey(rom_scan)
        ours_white = first_white_after_grey(ours_scan)
        require(
            rom_white is not None and ours_white is not None,
            "交棒那一段没找到「白屏第一帧」（先看 report 里的 rom_ramp / ours_ramp）",
        )
        rom_x, ours_x = rom_white - 4, ours_white - 4
        tier = {
            "rom_x": rom_x,
            "ours_x": ours_x,
            "frames_gated": HANDOVER_FRAMES,
            "rom_white_start": rom_white,
            "ours_white_start": ours_white,
        }
        for k in range(HANDOVER_FRAMES):
            rom_png = out / f"rom_hand_{rom_x + k}.png"
            ours_png = out / f"ours_hand_{ours_x + k}.png"
            require(rom_png.exists() and ours_png.exists(), f"第 {k} 帧的两边截图缺一张")
            a, b = q(rom_png), q(ours_png)
            d = ImageChops.difference(a, b)
            # 整屏门控 —— 文字光标那颗精灵也在里面（M853 换成了原作的
            # `down_arrow_3.4bpp` 素材，相位与 OBJ 那一半的调色板都对齐了）。
            n = sum(
                1
                for y in range(160)
                for x in range(240)
                if d.getpixel((x, y)) != (0, 0, 0)
            )
            tier[str(k)] = {
                "rom_label": rom_x + k,
                "ours_frame": ours_x + k,
                "diff_px": n,
            }
            if n:
                failures += 1
            panel(out, f"cmp_handover_{k:02d}.png", rom_png, ours_png)
        report["tiers"]["handover"] = tier
        print(
            json.dumps(
                {
                    "handover": {
                        "rom_x": rom_x,
                        "ours_x": ours_x,
                        "offset": ours_x - rom_x,
                        "worst_frame_diff": max(tier[str(k)]["diff_px"] for k in range(HANDOVER_FRAMES)),
                    }
                }
            )
        )

    report["verdict"] = "pass" if failures == 0 else "fail"
    (out / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print(f"verdict: {report['verdict']}")
    return int(report["verdict"] != "pass")


if __name__ == "__main__":
    try:
        sys.exit(main())
    except AssertionError as e:
        # setup 拿不到有效存档、门控不过、mGBA 驱动挂了 —— 都如实报错退出，
        # 绝不静默跳过门控。
        print(f"main_menu_compare: {e}")
        sys.exit(1)
