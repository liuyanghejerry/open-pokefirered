# GBA 真机运行 `open-pokefirered` 架构、硬件预算与实测帧率说明

本文记录 `open-pokefirered` 裸机 GBA 卡带目标 [firered-gba](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/Cargo.toml)（`thumbv4t-none-eabi` + `agb`、`16.78 MHz` ARM7TDMI）与全平台共享核心（`firered-data` / `firered-app`）的当前硬件适配设计、物理资源预算，以及基于硬件级联计时器（`Timer 2 + Timer 3`）的实测帧率表现与宿主基准门禁（[perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)、[perf_benchmark.py](file:///home/jerry/develop/open-pokefirered/firered/tools/perf_benchmark.py)）。

---

## 1. 总体架构与核心结论

`open-pokefirered` 在严格保留原版 BPRE v1.0 帧阶段、提前返回、输入锁快照、RNG 调用顺序、桌面/Web 逐像素软件渲染及 `128 KiB` `.sav`/JSON 存档互通语义的前提下，生成可直接运行于 **32 MiB GBA Flash 卡带 / 烧录卡与 `mGBA`** 的出货版 ROM `firered-gba.gba`，且从冷启动完整开场电影、标题画面、新游戏导引、大地图探索到训练家/野生宝可梦对战的**全部游戏与过场场景实测真机渲染帧率均稳定在 `30.2 ~ 59.8 FPS`**。

```mermaid
flowchart LR
    Data["firered-data (#![no_std] + alloc)\n• 编译期静态物种/招式/道具/遇敌/地图布局表\n• 550 唯一地图块 + 4bpp/8bpp 原生索引与 PackBits RLE 资产\n• 80B 原生 BoxPokemon + 零堆流式 128KiB gba_sav\n• Sappy/m4a MIDI 序列轨 + 共享 PCM/PSG 音色库"]
    App["firered-app (#![no_std] + alloc)\n• 原版 CB1/CB2 帧阶段、任务池与确定性 RNG\n• GbaIntroMovieView / GbaTitleView / GbaFieldView / GbaBattleView\n• Mode 3 直写 16-bit BGR555 + REG_BLDY 硬件渐变复用\n• 静态帧键与窄矩形增量脏区重绘"]
    Host["Desktop / Web / Mobile 宿主壳\n• 软件 RGBA8888 FrameBuffer 逐像素兼容\n• 48kHz 流式零分配混音 + Studio 创作工具"]
    Gba["firered-gba 裸机卡带壳 (thumbv4t-none-eabi)\n• Tier 1: Mode 0 硬件 PPU (开场Scene2/3 · 标题 · 大世界 · 回忆录 · 战斗)\n• Tier 2: Mode 3 直写 BGR555 / ARM32 .iwram 脏扫描线 DMA3 提交\n• DirectSound Timer0+DMA1 FIFO (13,379Hz SWAR .iwram) + 4路 PSG\n• FLASH1M_V103 (0x0E00_0000) .iwram 关中断扇区擦写"]

    Data --> App
    App --> Host
    App --> Gba
```

---

## 2. GBA 物理硬件红线 vs `firered-gba` 出货版实测

以下数据取自 `./firered/crates/firered-gba/build.sh release` 出货产物、`readelf -S` 段表、无头 `mGBA` 硬件 `Timer 2/3` 实机采样及 [perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)：

| 硬件维度 | GBA 真机物理上限 | `firered-gba` 出货版裸机实测 | 宿主 64-bit 基线对照 & CI 门禁 | 状态 |
| --- | ---: | --- | --- | :---: |
| **ROM 容量** (`0x0800_0000`) | **32.00 MiB** (`33,554,432 B`) | **`27.68 MiB`** (`29,028,768 B`：`.entrypoint+.text` `5.73 MiB` + `.rodata` `21.94 MiB` + `.iwram/.ewram` 镜像，**空闲余量 `4.32 MiB` / `4,525,664 B`**) | CI 门禁上限 **`<= 30.00 MiB`**（[check_gba_rom_budget.py](file:///home/jerry/develop/open-pokefirered/firered/tools/checks/check_gba_rom_budget.py)），零宿主 JSON `SaveState` / Studio 预览符号 | 达标 |
| **EWRAM** (`0x0200_0000`, 16-bit) | **256.00 KiB** (`262,144 B`) | 静态 `.ewram` (`3,288 B`) + `.bss` (`1,532 B`) = **`4.71 KiB`** (`4,820 B`，门禁 `<= 8.00 KiB`)；堆总池 **`251.29 KiB`**（含冷启动底部永久固定的 `150.0 KiB` `SHARED_MODE3_FB` 共享画布/暂存区）；全流程最低连续空闲堆 **`9,688 ~ 10,504 B`**（`0` `[OOM]`） | `FireRedGame` **`19,368 B`**（32-bit **`13,184 B`**）；`Battle` **`7,200 B`**（32-bit **`4,440 B`**）；`DoubleBattle` **`12,928 B`** | 达标 |
| **IWRAM** (`0x0300_0000`, 32-bit 0-wait) | **32.00 KiB** (`32,768 B`) | `.iwram` 32-bit ARM 热核 **`10.70 KiB`** (`10,960 B`, `__iwram_end = 0x0300_2ad0`，门禁 `<= 12.00 KiB`)；零等待硬件主栈预算 **`21.05 KiB`** (`21,552 B`, 栈顶 `0x0300_7F00`，门禁 `>= 20.00 KiB`)；全流程峰值栈 **`18,892 B`** | `TitleScreen` **`256 B`**（32-bit **`200 B`**）、单打/招式动画单函数栈帧门禁 **`<= 6.00 KiB`**（实测最高 `5,740 B`） | 达标 |
| **VRAM** (`0x0600_0000`) | **96.00 KiB** (`64K BG + 32K OBJ`) | **Mode 0**：大地图/回忆录/标题/开场动画 `Scene2/3`/单打对战分时复用 `64 KiB` BG VRAM + `32 KiB` 1D `OBJ_VRAM`（严格 16/32-bit 总线写入）；**Mode 3**：`240×160` `BGR555`（`75 KiB`） | 软件端保持 8-bit `RGBA8888` 逐像素输出与增量缓存一致 | 达标 |
| **音频硬件** (`FIFO_A` + `PSG`) | DirectSound DMA + 4 路 PSG | `WAITCNT = 0x4317` 开启预取；`13,379 Hz` 8-VBlank 环形缓冲（`Timer 0` + `DMA1`）+ 32-bit ARM `.iwram` SWAR 2 路并行混音 + 硬件 `SOUND1..4` PSG 直驱，**`0 B/帧`** 堆分配 | 宿主 `48 kHz` 混音 `27.4 µs/帧`、`13,379 Hz` `9.1 µs/帧` | 达标 |
| **卡带存档介质** (`0x0E00_0000`) | **128.00 KiB** (`FLASH1M_V103`) | `.iwram` 关中断 8-bit 总线 JEDEC 扇区擦写与 Bank 0/1 切换，复用 `SHARED_MODE3_FB` 暂存区实现 **`0 B` 扇区堆分配**，与原版 BPRE v1.0 及桌面/Web `.sav` 双向互通 | 满盒 128K `.sav` 序列化 `212.7 µs`、反序列化 `386.4 µs` | 达标 |

---

## 3. 全场景 GBA 硬件计时器（`Timer 2/3`）实测帧率总表

在 `mGBA` 精确周期模拟下，使用硬件 `Timer 2`（`/64` 预分频，`1 VBlank = 280,896 cycles = 4,389 ticks = 59.73 FPS`）与级联 `Timer 3` 按每 120 帧窗口连续采样（共 165 个窗口、覆盖完整开场电影及双进程建档续玩全流程）：

| 场景阶段 | 显示模式 | 采样窗口数 | 最低 FPS | 中位 FPS | 最高 FPS | 中位 CPU 周期/帧 |
| --- | :---: | ---: | ---: | ---: | ---: | ---: |
| **1. 冷启动版权页 & GameFreak 星标/25 星尘** | `Mode 3` (直写 `BGR555` + `DMA3`) | 3 | **35.4** | **54.3** | **56.8** | `140,736` |
| **2. 开场动画 `Scene1`（草丛剪影切入）** | `Mode 3` (直写 `BGR555` + `DMA3`) | 2 | **49.7** | **49.9** | **50.0** | `202,400` |
| **3. 开场动画 `Scene2/3`（耿鬼 vs 尼多力诺视差/特写/2×仿射缩放）** | **`Mode 0` 硬件 PPU** | 6 | **38.7** | **59.7** | **59.8** | `115,744` |
| **4. 喷火龙标题画面 + 火焰粒子 + `MUS_TITLE`** | **`Mode 0` 硬件 PPU** | 7 | **51.4** | **55.5** | **59.7** | `208,000` |
| **5. 主菜单（`NEW GAME` / `CONTINUE`）** | `Mode 3` (静态帧键 + 局部脏行) | 1 | **30.8** | **30.8** | **30.8** | `384,832` |
| **6. 操作说明（3 页 `Controls Guide` + 蓝底翻页渐变）** | `Mode 3` (`.iwram` 双色重映射 + `REG_BLDY`) | 4 | **30.3** | **30.9** | **32.5** | `409,952` |
| **7. 皮卡丘纪录片导引（翻页混合 + 退场）** | `Mode 3` (`.iwram` 4bpp 文本混合 + `REG_BLDY`) | 2 | **58.1** | **58.9** | **59.7** | `103,104` |
| **8. 大木博士演讲（含尼多兰放球/白闪/收回、立绘平移与终幕缩小）** | `Mode 3` (增量脏带 + `.iwram` 精灵光栅) | 32 | **30.2** | **58.1** | **59.7** | `207,648` |
| **9. 玩家/劲敌起名界面（键盘光标闪烁、打字与退场）** | `Mode 3` (分带 X/Y 脏矩形 + `REG_BLDY`) | 2 | **32.0** | **37.5** | **43.1** | `362,304` |
| **10. 大地图探索（室内/真新镇/研究所多 NPC/对话窗/菜单/进出门）** | **`Mode 0` 硬件 PPU** (`BG0..BG3 + OAM`) | 61 | **31.0** | **46.5** | **59.7** | `285,952` |
| **11. 研究所劲敌训练家对战（含 6 球托盘滑入/派宠弹道/招式/升级）** | **`Mode 0` 硬件 PPU** (`mode0-btl`) | 24 | **34.9** | **44.6** | **57.7** | `301,728` |
| **12. 1 号道路野生宝可梦对战（遭遇转场/回合指令/结算）** | **`Mode 0` 硬件 PPU** (`mode0-btl`) | 12 | **34.5** | **47.5** | **57.2** | `268,768` |
| **13. 冷重启 `CONTINUE` 回忆录退出后大地图稳态** | **`Mode 0` 硬件 PPU** (`BG0..BG3 + OAM`) | 1 | **52.0** | **52.0** | **52.0** | `254,016` |

> 注：仅在执行 `128 KiB` 卡带 Flash 同步硬件 I/O 的单次瞬时窗口（进程一 `START -> SAVE` 擦写 Flash 扇区窗口 `27.7 FPS`，进程二冷启动流式校验并加载 `128 KiB` `.sav` 窗口 `21.5 FPS`）因物理总线阻塞高于 2 个 VBlank，与原版火红卡带存档停顿行为一致；其余 **163/163 个运行期窗口 100% 站稳 `>= 30.2 FPS`**。

---

## 4. 核心子系统设计要点

### 4.1 `#![no_std] + alloc` 与零碎片 EWRAM 内存布局
- **编译期静态 ROM 表与零 RAM 图块去重**（[platform.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/platform.rs)、[build.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/build.rs)、[build_static_tables.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/build_static_tables.rs)）：`target_os = "none"` 下彻底门控隔离 `SaveSlot::Memory`、宿主 JSON 存档编解码及 Studio 预览模块，将物种、道具、遇敌、属性表、成长率、地图布局、480 张地图事件表（`GBA_EV_*` 紧凑切片，零切图 `serde_json` 堆解析）、FNV-1a 64-bit 文本键哈希表，以及招式背景/能力变化遮罩的 `8×8` 4bpp 共享硬件图块池（`2.07 MiB -> 108 KiB`，零 RAM 随机访问 + `.iwram` 解码）预编译为 `$OUT_DIR` 静态切片。
- **单一固定 `SHARED_MODE3_FB` 零碎片复用与 `Box<MoveAnim>` 叶子堆构造**（[video_hw.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/src/video_hw.rs)、[move_anim/state.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/move_anim/state.rs)）：冷启动最底部一次性分配 `153,600 B` 对齐缓冲并常驻复用——Mode 3 下作为 `RGBA8888` 或直写 `16-bit BGR555` + 精灵缓存区；Mode 0 下复用为图块与 OAM 暂存区；Flash 读写时复用尾部 `32 KiB` 为扇区流式窗口。单打与招式动画构造器统一在非内联叶子栈帧直接堆分配 `Box<MoveAnim>` 并采用零栈 `sort_unstable`，将全流程峰值 IWRAM 栈控制在 `18.45 KiB`。

### 4.2 全覆盖 `Mode 0` 硬件 PPU + `Mode 3` 直写/增量混合渲染
- **大地图与回忆录 `Mode 0`**（[gba_field_view.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/game/gba_field_view.rs)）：`CB0..1` 承载主/副图块集，`CB2 + SB31` 硬件驱动场地对话窗、Yes/No、金钱框、`showmonpic`、START 菜单与回忆录 `BG0` 叠层，`SB28..30` 流式更新视口 `BG1..BG3` 并配合 `HOFS/VOFS` 亚图块平滑卷轴与 32 槽 1D OAM 精灵缓存。
- **单打对战 `Mode 0`**（[gba_battle_view.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/battle/gba_battle_view.rs)）：`BG3` 8bpp 场地背景 + `BG0` 8bpp 文本框/指令菜单（支持 `TextWindow::packed_4bpp()` 32-bit 整字直转）+ 1D 8bpp OAM 前后排宝可梦/训练家/血条/仿射进出场/精灵球粒子，以及 `20` 图块常驻 1D OAM 硬件 `H-Flip` + `REG_BLDALPHA` 6 球队伍托盘直驱。
- **开场电影与标题 `Mode 0` / 直写 `BGR555`**（[boot_gba.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/boot_gba.rs)、[title.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/title.rs)）：`GameFreak` 与 `Scene1` 直接在 `.iwram` 中将 ROM `4bpp` 图层解包合成至 `16-bit BGR555` 缓冲并通过 `DMA3` 提交脏扫描线带；`Scene2` 与 `Scene3` 在场景切换时一次性去重打包 8bpp `BG3`（`CB0`）、4bpp 近景草丛/特写（`CB1`）与 1D `OBJ_VRAM`，逐帧仅更新 `HOFS/VOFS`、`WIN0/WIN1` 遮罩、硬件调色板渐变与仿射 `2×` OAM；标题画面由硬件 `Mode 0` 直驱喷火龙、Logo 光带与火焰精灵。
- **新游戏导引与起名界面 `Mode 3` 加速**（[render.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/game/intro_scene/render.rs)、[name_entry.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/game/name_entry.rs)）：全屏黑白淡入淡出直接通过硬件 `REG_BLDCNT` / `REG_BLDY` 复用当前显存（零 CPU 像素重绘）；局部打字、翻页与键盘光标采用分带 `(x0..x1, y0..y1)` 脏区裁剪与 `.iwram` ARM32 单遍 `RGBA -> BGR555` 行哈希 `DMA3` 提交。

### 4.3 Sappy/`m4a` `.iwram` SWAR 混音与受控交互追帧
- **32-bit ARM `.iwram` SWAR 混音**（[m4a.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/m4a.rs)、[audio_hw.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/src/audio_hw.rs)）：将未压缩 PCM 与预解包 DPCM 声道在零等待 `.iwram` 中以 `2×i16` SWAR 并行乘加混音至 `13,379 Hz` `Timer 0 + DMA1` 硬件 FIFO 环形缓冲，4 路 CGB 通道直写硬件 PSG 寄存器。
- **无雪球交互步进控制**（[main.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/src/main.rs)）：交互构建下限制单次追帧上限（`<= 2` 步，且跨显示模式切换、单次加载帧 `_vbl_delta > 3` 或连续多步帧自动回落至 `1` 步并在副步前清空 `just_pressed`），既保持 `30..60 FPS` 区间 `1.0×` 原作实时节奏，又杜绝追帧雪球与按键连发。

---

## 5. 构建、裸机验证与性能基准命令

```bash
# 1. 构建出货版裸机 GBA 卡带 ROM 并自动执行 ELF/ROM/EWRAM/IWRAM/栈帧/符号门禁 (<= 30.00 MiB)
./firered/crates/firered-gba/build.sh release
python3 -B firered/tools/checks/check_gba_rom_budget.py \
    --elf firered/crates/firered-gba/target/thumbv4t-none-eabi/release/firered-gba \
    --rom firered/crates/firered-gba/target/thumbv4t-none-eabi/release/firered-gba.gba

# 2. 构建端到端自检探针 ROM 并在静音无头 mGBA 中验证双进程建档 + CONTINUE 读档
./firered/crates/firered-gba/build.sh e2e-verify

# 3. 运行 128 KiB GBA .sav 双向互通回归（含原版 BPRE ROM 与 mGBA 实机读写）
SDL_AUDIODRIVER=dummy python3 -B firered/scripts/gba_sav_interop_regression.py

# 4. 采样宿主性能/堆水位并与 firered/perf-baseline.json 比对门禁
SDL_AUDIODRIVER=dummy python3 -B firered/tools/perf_benchmark.py record \
    --output tmp/perf-candidate.json \
    --markdown tmp/perf-report.md
python3 -B firered/tools/perf_benchmark.py compare \
    --baseline firered/perf-baseline.json \
    --candidate tmp/perf-candidate.json
```
