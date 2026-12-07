# GBA 真机运行 `open-pokefirered` 架构与硬件预算说明

本文记录 `open-pokefirered` 裸机 GBA 卡带目标 [firered-gba](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/Cargo.toml)（`thumbv4t-none-eabi` + `agb`）与全平台共享核心（`firered-data` / `firered-app`）的当前硬件适配架构、内存与 ROM 预算分配，以及宿主基准门禁（[perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)、[perf_benchmark.py](file:///home/jerry/develop/open-pokefirered/firered/tools/perf_benchmark.py)）。

---

## 1. 总体架构与核心结论

`open-pokefirered` 已完成阶段一至阶段五的全部核心瘦身与裸机硬件驱动接入，在不改变原版 BPRE v1.0 帧阶段、提前返回、RNG 调用序列、桌面/Web 逐像素软件渲染及 `.sav`/JSON 存档互通语义的前提下，生成可直接运行于 **32 MiB GBA Flash 卡带 / 烧录卡与 `mGBA`** 的裸机 ROM `firered-gba.gba`。

```mermaid
flowchart LR
    Data["firered-data (#![no_std] + alloc)\n• 编译期静态物种/招式/道具/遇敌/地图布局表\n• 550 唯一地图块 + 4bpp/8bpp PackBits RLE 资产\n• 80B 原生 BoxPokemon + 零堆流式 128KiB gba_sav\n• Sappy/m4a MIDI 序列轨 + 共享 PCM/PSG 音色库"]
    App["firered-app (#![no_std] + alloc)\n• 原版 CB1/CB2 帧阶段、任务池与确定性 RNG\n• FireRedGame (32-bit 16.9KiB) / Battle (5.5KiB)\n• GbaFieldView Mode 0 BG0..BG3 + 1D OAM 窄接口\n• Mode 3 静态帧键与增量对话局部重绘"]
    Host["Desktop / Web / Mobile 宿主壳\n• 软件 RGBA8888 FrameBuffer 逐像素兼容\n• 48kHz 流式零分配混音 + Studio 创作工具"]
    Gba["firered-gba 裸机卡带壳 (thumbv4t-none-eabi)\n• Tier 1: Mode 0 硬件 PPU (大世界 & 回忆录 BG0..3 + OAM)\n• Tier 2: Mode 3 脏扫描线 ARM32 .iwram + DMA3 提交\n• DirectSound Timer0+DMA1 FIFO (13,379Hz) + 4路硬件 PSG\n• FLASH1M_V103 (0x0E00_0000) .iwram 关中断扇区擦写"]

    Data --> App
    App --> Host
    App --> Gba
```

---

## 2. GBA 物理硬件红线 vs `firered-gba` 出货版实测

以下数据取自出货版 `firered/crates/firered-gba/build.sh release` 产物、`readelf -S` 段表、无头 `mGBA` 双进程实机监控及 [perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)：

| 硬件维度 | GBA 真机物理上限 | `firered-gba` 裸机实测 | 宿主 64-bit 基线对照（括注优化前） | 状态 |
| --- | ---: | --- | --- | :---: |
| **ROM 容量** (`0x0800_0000`) | **32.00 MiB** (`33,554,432 B`) | **`31.08 MiB`** (`32,592,372 B`，`.text` `3.81 MiB` + `.rodata` `27.27 MiB`，余量 **`939.5 KiB`**) | `.rodata` 由初始 `139.53 MiB` 压至裸机 `27.27 MiB`（**`-80.46%`**） | 达标 |
| **EWRAM** (`0x0200_0000`, 16-bit) | **256.00 KiB** (`262,144 B`) | 静态 `.ewram+.bss` **`4.60 KiB`**（`4,708 B`）；堆总池 **`251.40 KiB`**（含常驻固定的 `150.0 KiB` 共享 Mode 3 画布/存档暂存区）；全流程最低剩余连续堆 **`5,280 B`**（写档峰值）/ **`15,504 B`**（冷重启读档） | `FireRedGame` **`23,928 B`**（32-bit **`16,920 B`**，原 `567,144 B`）；`Battle` **`9,240 B`**（32-bit **`5,544 B`**，原 `74,440 B`）；冷启动堆 **`0.63 MiB`**（原 `39.22 MiB`，`-98.39%`） | 达标 |
| **IWRAM** (`0x0300_0000`, 32-bit 0-wait) | **32.00 KiB** (`32,768 B`) | `.iwram` 热代码 **`2.70 KiB`**（`2,760 B`）；零等待硬件主栈 **`29.05 KiB`**（`29,752 B`）；全流程实测峰值栈 **`25,072 B`**（写档）/ **`21,872 B`**（战斗） | `SaveState` **`6,936 B`**（32-bit **`5,584 B`**）、`TitleScreen` **`256 B`**（32-bit **`200 B`**） | 达标 |
| **VRAM** (`0x0600_0000`) | **96.00 KiB** (`64K BG + 32K OBJ`) | **Mode 0**：`CB0..1` 主副图块集（`32 KiB`）+ `CB2` 回忆录 `BG0` 叠层（`7.5 KiB`）+ `SB28..31` 四层 Tilemap（`8 KiB`）+ `1D OBJ` 精灵缓存（`32 KiB`）；**Mode 3**：`240×160` `BGR555`（`75 KiB`） | 软件端保持 8-bit RGBA8888 逐像素输出与增量缓存一致 | 达标 |
| **音频硬件** (`FIFO_A` + `PSG`) | DirectSound DMA + 4 路 PSG | `WAITCNT = 0x4317` 开启预取；`13,379 Hz` 8-VBlank 环形双缓冲（`Timer 0` + `DMA1`）+ 硬件 `SOUND1..4` PSG 寄存器直驱，Sappy/`m4a` 音序 **`0 B`** 堆分配 | 宿主 48 kHz 流式混音 **`0 B/帧`** 堆分配 | 达标 |
| **卡带存档介质** (`0x0E00_0000`) | **128.00 KiB** (`FLASH1M_V103`) | `.iwram` 关中断 JEDEC 扇区擦写与 Bank 0/1 切换，借用 `SHARED_MODE3_FB` 尾部 `32 KiB` 暂存区实现 **`0 B` 扇区堆分配**，与原版 BPRE v1.0 及桌面/Web `.sav` 双向互通 | 满盒 128K `.sav` 序列化 `212.4 µs`、反序列化 `388.1 µs`（比 JSON 快 `12.3×`） | 达标 |

---

## 3. 核心子系统设计要点

### 3.1 `#![no_std] + alloc` 与编译期静态 ROM 表
- **平台抽象层**（[platform.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/platform.rs)）：在 `target_os = "none"` 下提供基于 `hashbrown + FxHasher`、`spin`/`OnceLock` 单线程同步原语与 `libm` / Q16.16 定点数的 `std_shim`，关闭 `studio-preview`、`debug-server` 与城都 Demo 资产。
- **零冷启动解析**：[build.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/build.rs) 将 `Pokedex`（物种基础值、进化表、升级招式、图鉴条目）、`ItemDb`、`EncounterTables`、`TypeChart`、`Growth`、地图布局与招式动画脚本全部预编译为 `$OUT_DIR` 静态切片，使 `pokedex_load` / `encounters_load` / `typechart_load` / `map_registry_load_all` 常驻堆趋近于零。
- **紧凑运行时状态**：非 `studio-preview` 构建下，14 个电脑盒直接以原版 **80 字节 `BoxPokemon`** 存储；裸机模式下 `SavedScenes` 仅按实际已录制回忆录场景分配 `1,640 B` 切片，`FireRedGame::help_startup_save` 仅保留 `HelpStartupSave` 摘要（约 `40 B`），避免标题屏与主菜单持有冗余 `SaveState` 副本。

### 3.2 双层混合硬件显示后端（[video_hw.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/src/video_hw.rs)、[gba_field_view.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/game/gba_field_view.rs)）
- **Tier 1 — Mode 0 硬件 PPU（大世界行走与回忆录回放）**：
  - 过图时将主/副图块集的 `1,024` 个 4bpp 图块上传至 `0x0600_0000..0x0600_8000`，逐帧仅通过 `DIRTY_TILESET_BITS` 上传水花/花朵动画脏块；
  - 将视口 `BG1..BG3` Tilemap 流式写入 Screenblock `28..30`（`0x0600_E000..0x0600_F800`），配合硬件 `HOFS`/`VOFS` 亚图块平滑卷轴；
  - 回忆录（`"Previously on your quest..."`）在 Mode 0 下复用 `Charblock 2`（`0x0600_8000`）与 `Screenblock 31`（`0x0600_F800`）驱动硬件 `BG0` 顶底栏与事件描述窗，并对 `PLTT` 应用原版灰度/怀旧色调变换；
  - 32 槽 1D OAM 精灵 VRAM 缓存按姿态/调色板键跳过未变精灵的 RLE 解包与量化。
- **Tier 2 — Mode 3 脏扫描线与增量重绘（开场、菜单、对话、战斗）**：
  - `SHARED_MODE3_FB`（`150.0 KiB`）在冷启动最底部一次性固定分配，杜绝模式切换与存档读写造成大块连续堆碎片；
  - `static_mode3_frame_key` 在静止帧直接跳过软件重绘与 VRAM 传输；场地对话框打字机通过 `mode3_underlay_key` 仅局部重绘底部消息窗；`.iwram` ARM32 扫描线转换例程对未变化行跳过 `DMA3` 拷贝；交互模式下自动按经过的 VBlank 步进追帧，保证实时游戏节奏与 BGM 恒为 `59.73 Hz`。

### 3.3 Sappy/`m4a` 硬件 DirectSound + PSG 音频（[audio_hw.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/src/audio_hw.rs)、[m4a.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/m4a.rs)）
- 构建期将原版 BPRE Sappy 序列轨、音色表、DirectSound 8-bit PCM 波形与可编程波形 RAM 打包进 ROM，替代宿主端约 `70 MiB` 离线 WAV；
- 运行期由 `GbaAudioDriver` 将 DirectSound 轨在 `.iwram` 内以定点累加器混音至 8-VBlank 环形缓冲（`Timer 0` + `DMA1` -> `REG_FIFO_A`），同时将 CGB 通道直接写入 `SOUND1CNT..SOUND4CNT` 与 `WAVE_RAM` 硬件寄存器；Flash 擦写前自动暂停音频 DMA 并在完成后恢复。

### 3.4 128 KiB Flash 1M（`FLASH1M_V103`）扇区流式存档（[flash_save.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-gba/src/flash_save.rs)、[gba_sav.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/gba_sav.rs)）
- 卡带内嵌 4 字节对齐 `FLASH1M_V103` 标识，启动时设置 `REG_WAITCNT = 0x4317`（8 等待周期 SRAM/Flash + WS0 3/1 + Game Pak 预取）；
- 所有 JEDEC 命令、Bank 切换（`0xB0`）、4 KiB 扇区擦除（`0x80`/`0x30`）与逐字节编程（`0xA0`）均位于 `.iwram` 并在 `IME = 0` 下执行，确保真机绝不在 Flash 处于命令态时从 `0x0800_0000` 取指；
- 读写时借用 `SHARED_MODE3_FB` 尾部 `32 KiB` 作为 `SB2 + SB1 + 4 KiB Sector` 暂存窗，并在存档阶段临时挂起当前地图堆缓冲、写毕自动恢复，实现 **`0 B` 扇区堆分配** 与 `Box<SaveState>` 原位填充（消除栈上大结构体返回）。

---

## 4. 构建、裸机验证与性能基准命令

```bash
# 1. 构建出货版裸机 GBA 卡带 ROM (target/thumbv4t-none-eabi/release/firered-gba.gba)
./firered/crates/firered-gba/build.sh release

# 2. 构建带端到端自检探针的验证 ROM 并在无头 mGBA 中观测日志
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
