# GBA 真机运行 `open-pokefirered` 可行性深度研究报告

本文基于 [perf_bench.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/examples/perf_bench.rs)（当前基线见 [perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)）的实测剖析、Release ELF 段／符号表统计，以及同工作区姊妹项目 `open-pokered` 已在真实 GBA 硬件与 mGBA 周期门禁落地的 `pokered-gba`（`thumbv4t-none-eabi` + `agb`）工程实践，系统评估 **让 GBA 真机运行 `open-pokefirered` 复刻版** 的技术可行性、当前阶段一落地实绩与后续分阶段改造路径。

---

## 1. 核心结论

> **结论：当前桌面／网页形态不能直接编译进 GBA；但在不推翻现有玩法与状态机语义的前提下，通过“5 阶段硬件适配架构改造”（其中阶段一已完成落地验证），完全可以让 GBA 真机（32 MiB Flash 卡带 / 烧录卡）以满帧 59.73 FPS 运行 `open-pokefirered`。**

支撑该判断的三条硬性事实：

1. **物理存在性证明**：原版《宝可梦 火红》（BPRE v1.0）本身就以 **16 MiB ROM + 256 KiB EWRAM + 32 KiB IWRAM + 96 KiB VRAM + 128 KiB Flash 存档** 在 16.78 MHz ARM7TDMI 上稳定 59.73 FPS 运行，距 GBA 卡带寻址上限（32 MiB ROM）仍有整整 **16 MiB 余量**。
2. **阶段一已消除大结构体栈膨胀、全图预解码与单帧 800+ KiB 堆分配**：
   - `size_of::<FireRedGame>()` 已由 **`567,144 B` 收敛至 `30,320 B`（`-94.65%`，可直接放入 32 KiB 栈预算）**，`size_of::<TitleScreen>()` 由 **`591,720 B` 收敛至 `256 B`（`-99.96%`）**；
   - `MapRegistry` 按需懒加载 + 过图工作集裁剪使地图表常驻堆由 **`34.64 MiB` 降至 `75.1 KiB`（`-99.79%`）**，`FireRedGame::new` 常驻堆由 **`37.33 MiB` 降至 `2.14 MiB`（`-94.27%`）**，冷启动后物理内存 `VmRSS` 由 **`68.40 MiB` 降至 `24.77 MiB`**；
   - 复用 `FieldRenderScratch` 与零分配 `species_names_iter()` 后，大世界待机 `update` p50 降至 **`24.4 µs`**、行走连接降至 **`29.8 µs`**，大世界 `draw` 单帧堆分配由 **`807,762 B` 骤降至 `260 B`（`-99.97%`）**，全部 6 个场地／UI 场景的 160 KiB EWRAM 单帧违规次数由 **`28,212` 次清零至 `0` 次**。
3. **关键底层资产已提前就位**：
   - 共享底座 `dotzuki`（当前锁定提交 `7e3508e`）已具备完整的 `#![no_std] + alloc`、`hashbrown + FxHasher` 与 `libm` 支持，且已在姊妹仓 `pokered-gba`（6.52 MiB `.gba`，23.3 KiB IWRAM，100.6 KiB 静态 EWRAM）通过真机与慢速烧录卡（Waitstate 降级）验证；
   - `firered-data` 的 [gba_sav.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/gba_sav.rs) 已完整实现原版 128 KiB `FLASH1M_V103` 双槽磨损均衡、旋转扇区环与校验和读写；
   - 大世界 `LayerType`（8×8 4bpp 图块 + 13 组 16 色调色板 bank）、`native_palette`（`[u16; 512]` RGB555）、`battle_sendout`、`pokedex_native`、`fame_checker_video`、`diploma/video` 等模块内部**已经直接维护着 GBA 硬件语义的 BG 图块表、OAM 描述符、PLTT 与窗口混合寄存器**，只是在最后一跳用 CPU 光栅化成了 RGBA `FrameBuffer`。

---

## 2. GBA 硬件红线 vs `pokered-gba` 实绩 vs `open-pokefirered` 阶段一后实测

以下数据全部取自本机 Release 实测（`size -A`、`perf_bench` 自定义全局分配器采样与 `pokered-gba` Release ELF）：

| 硬件维度 | GBA 真机物理上限 | `pokered-gba` 已落地实绩 | `open-pokefirered` 阶段一后实测（括注优化前） | 当前状态与后续阶段抓手 |
| --- | ---: | ---: | --- | --- |
| **ROM 容量** (`0x0800_0000`) | **32.00 MiB** (`33,554,432 B`) | **6.52 MiB** (`.text` 2.19M + `.rodata` 4.28M) | **`.rodata` `139.53 MiB` + `.text` `11.94 MiB`**（`maps_gen.rs` 已显式收敛为 550 个 `const MAP_BLOB_XXXX` 共 **`3.69 MiB`**，与 `rustc` 常量池去重对齐） | **待阶段二 & 五收敛**：离线 PCM WAV 音频占 **70.07 MiB**、未压缩 RGBA 贴图占 **~40 MiB**、JSON 源码文本占 **~9.3 MiB** + 城都 Demo 资产 |
| **EWRAM** (`0x0200_0000`, 16-bit 总线) | **256.00 KiB** (`262,144 B`) | **100.6 KiB** 静态+栈，峰值堆 **≤144 KiB** | `FireRedGame` **`30,320 B`**（原 `567,144 B`）；`MapRegistry` 常驻堆 **`75.1 KiB`**（原 `34.64 MiB`）；冷启动总常驻堆 **`3.60 MiB`**（原 `39.22 MiB`） | **已削减 90.8%**：剩余 ~3.5 MiB 常驻堆主要来自运行时 `serde_json` 静态表（`Pokedex` 0.88M、`SaveState` / `Mon` 字符串），由**阶段二**清零 |
| **IWRAM** (`0x0300_0000`, 32-bit 零等待) | **32.00 KiB** (`32,768 B`) | **23.29 KiB** 热循环代码 + **8.46 KiB** 中断栈 | `FireRedGame` **`29.61 KiB`**、`TitleScreen` **`256 B`**（原 `591,720 B`），已具备单结构体 `< 32 KiB` 栈尺寸门禁 | **主结构已达标**：阶段三再配合 `.bss` 原位初始化与 32 KiB `EWRAM_STACK` 将 IWRAM 栈压至 `<= 8 KiB` |
| **VRAM** (`0x0600_0000`) | **96.00 KiB** (`64K BG + 32K OBJ`) | **80.00 KiB** (Mode 4 双缓冲 8bpp) | 大世界 `draw` 临时图层已池化复用，单帧动态堆分配 **`260 B`**（原 `807,762 B`），160K 违规 **`0` 次** | **软件层分配已清零**：真机显示仍须在**阶段四**切至 **Mode 0 硬件 Tile/OBJ PPU** 取代 RGBA 帧缓冲 |
| **单帧 CPU 预算** (59.73 Hz) | **280,896 周期** (`16.74 ms` @ 16.78 MHz) | 待机 **21,312 周期** (`7.6%`)；移动峰值 **≤240k 周期** | 大世界 `update` 仅估算 **`74.3k–108.4k` 周期 (`26.5%–38.6%`)**；含软件 `draw` 合计 **`108.1 万` 周期 (`384.9%`，原 `871.2%`)** | **`update` 已稳居真机预算 40% 以内**：剩余超标 100% 来自宿主软件 RGBA 光栅化，**阶段四**切硬件 PPU 后直接归零 |
| **卡带存档介质** (`0x0E00_0000`) | **128.00 KiB** (`FLASH1M_V103`, 32×4 KiB) | **32.00 KiB** SRAM (4×8 KiB 流式写) | **`gba_sav` 固定 `131,072 B`**（比满盒 JSON 快 **4.0×** 序列化，省 **7.1×** 临时堆） | **已就绪**：阶段三仅需在 `gba_sav` 上补充按 4 KiB 扇区流式刷写接口对接 `0x0E00_0000` |

---

## 3. 四大硬件瓶颈的精确拆解与解决方案

### 3.1 瓶颈一：嵌入式资源 → 如何压进 `<= 24 MiB` GBA ROM（留 8 MiB 代码空间）

在阶段一中，[convert.py](file:///home/jerry/develop/open-pokefirered/firered/tools/firered-asset-converter/convert.py) 与 [maps_gen.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/maps_gen.rs) 已将 425 张关都／七岛地图的 3,400 处 `.bin` 引用显式内容寻址合并为 **550 个唯一 `const MAP_BLOB_XXXX: &[u8]` 切片（`3.69 MiB`）**（注：此前 `rustc` 编译期 `AllocMap` 已在 `.rodata` 中对相同 `include_bytes!` 字面量做过匿名常量池合并，显式拆池使编译期磁盘读取减少 6.2 倍，并为阶段二按唯一块执行 4bpp+LZ77 硬件压缩建立了直接索引；同时城都 Demo 资产在 GBA 构建中可通过 feature 隔离）。剩余 `.rodata` 的收敛路径如下：

| 资源类别 | 当前嵌入格式与体积 | 膨胀根因 | GBA 原生收敛方案 | 收敛后预计 ROM 体积 |
| --- | --- | --- | --- | ---: |
| **BGM 音乐** (`assets/bgm/*`) | 预渲染 16-bit 循环 WAV：**62.82 MiB** | 离线展开成了立体声 PCM 波形（仅片尾曲一首即 5.17 MiB） | 编译期提取 Sappy/`m4a` MIDI 序列轨 + 共享 DirectSound 8-bit PCM 采样乐器库与 PSG 波表 | **~2.20 MiB** |
| **音效与宝可梦叫声** (`sfx/*`, `cries/*`) | 13,379 Hz PCM WAV：**7.25 MiB** | 全部以未压缩 WAV 存储 | PSG/序列音效走寄存器指令；386 种叫声采用原版压缩 PCM 波表 | **~0.65 MiB** |
| **大世界地图与图块集** (`assets/maps/*`) | 550 个去重 `MAP_BLOB_XXXX`：**3.69 MiB** + 事件 JSON | 8bpp 图块与 Metatile 尚未做 GBA LZ77 压缩 | 共享主/副 Tileset 池转 4bpp + BIOS LZ77 压缩，剔除城都 Demo | **~2.40 MiB** |
| **战斗正背面精灵** (`battle_fronts/backs`) | 386×2 张 64×64 RGBA8888：**12.03 MiB** | 每张占 `16,384 B` 未压缩 32 位像素 | 转为原生 4bpp 索引图块（`2,048 B`/张）+ 16 色 RGB555 调色板 + BIOS `LZ77UnCompWram` (`swi 0x11`) | **~0.75 MiB** |
| **其余 UI / 图标 / 训练师贴图** | RGBA8888 / 8bpp `.bin`：**~26.85 MiB** | 宝可梦图标、电脑壁纸、图鉴、开场动画均为未压缩 RGBA/8bpp | 4bpp/8bpp 索引图块 + BIOS LZ77 压缩 | **~3.20 MiB** |
| **剧情脚本、文本与静态表** (`*.json`) | JSON 源码字符串：**~9.26 MiB** | 运行时由 `serde_json` 解析成堆对象 | `build.rs` 预编译为紧凑定长字节码与 `&'static [T]` `#[repr(C)]` ROM 表（零 JSON 文本驻留） | **~2.80 MiB** |
| **ARM7 Thumb 机器码** (`.text`) | x86_64 `.text`：**11.94 MiB** | 含 `std`、`serde_json` AST 解析器、`studio-preview` 及软光栅代码 | `thumbv4t-none-eabi` + `lto = "fat"` + `panic = "abort"`，剥离 Studio 预览与 JSON 解析器 | **~3.80 MiB** |
| **合计（目标 GBA ROM）** | **~151.5 MiB**（含宿主音频/贴图/城都） | — | — | **~15.80 MiB**（仅为 32 MiB 上限的 **49%**） |

---

### 3.2 瓶颈二：常驻堆内存 → 如何从阶段一后的 `3.60 MiB` 进一步压进 `256 KiB` EWRAM

阶段一已解决最大的两项内存放大源：

1. **[已完成] `MapRegistry` 按需懒加载与邻接工作集裁剪**：[maps.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/maps.rs) 采用按槽 `OnceLock<Box<GameMap>>` 懒解码，并在每次进图／读档时调用 `prune_map_registry_working_set()` 仅保留当前地图与连接邻图（外加 Studio `preview_override`），使 `map_registry_load_all` 常驻堆由 **`34.64 MiB` 降至 `75.1 KiB`**；同时 `Pokedex`、`IconDb`、`EncounterTables` 已改为 `Arc` 写时复制共享底座并消除重复加载。
2. **[已完成] `FireRedGame` 与 `TitleScreen` 互斥子系统 Box 化**：[state.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/game/state.rs) 与 [title.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/title.rs) 已将单双打、图鉴、任务日志、联机、商店、小游戏等大状态改为堆上按需分配并受单测门禁约束（`FireRedGame = 30,320 B <= 32 KiB`，`TitleScreen = 256 B <= 8 KiB`）。
3. **[阶段二目标] 消除运行时 JSON 静态表解析 + `Mon` 结构体与字符串键紧凑化**：
   - 当前阶段一后冷启动剩余的 `3.60 MiB` 常驻堆主要来自 `Pokedex::load`（`0.88 MiB`）、当前地图脚本／对话 JSON AST 与 `FireRedGame` 内部的 `Mon` / 盒内宝可梦堆字符串。
   - 在非 `studio-preview` 构建下条件剔除 `Mon` 上的 `Arc` 预览字段，将种族／招式／道具／地图／旗标统一收敛为 `u16` 紧凑 ID，盒内存储直接使用 [gba_sav.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/gba_sav.rs) 已实现的 **80 字节原版 `BoxPokemon` 表示**（420 只盒内宝可梦仅占 **`33,600 B` = 32.8 KiB**），即可彻底满足 256 KiB EWRAM 预算。

**目标 256 KiB EWRAM 预算分配表**：

| EWRAM 分区 (`0x0200_0000` 起，共 256 KiB) | 预算上限 | 承载内容 |
| --- | ---: | --- |
| 主线程栈 (`EWRAM_STACK`) | **32 KiB** | 仿照 `pokered-gba` 切换 SP 至 EWRAM，IWRAM 仅留 8 KiB 给 BIOS/IRQ 与热函数 |
| 持久存档核心态（SaveBlock1 + SaveBlock2 + 14 盒 `BoxPokemon`） | **52 KiB** | 队伍 6 只 `Mon`、背包、Flags/Vars、80B×420 盒内宝可梦（33.6 KiB）、图鉴位图 |
| 活动地图与邻接缓存（当前图 + 连接边条 + 16 个活动 `ObjectEvent`） | **44 KiB** | 当前主/副解压图块缓存（未直接进 VRAM 部分）+ Metatile 网格 + NPC 状态 |
| 场景动态堆工作区（Overworld 菜单 / 单打 / 双打 / 电脑盒 **分时复用**） | **96 KiB** | `agb` `BlockAllocator` 管理，场景切换时完整归还，零跨场景泄漏 |
| 音频通道状态 + Flash 4 KiB 扇区刷写缓冲 + 安全余量 | **32 KiB** | DirectSound 双缓冲 DMA PCM 环（~4 KiB）+ 4 KiB 存档扇区窗 + ≥16 KiB 碎片安全垫 |
| **总计** | **256 KiB** | 100% 满足真机物理上限 |

---

### 3.3 瓶颈三：为什么不能照搬 `pokered-gba` 的 Mode 4 软件帧缓冲，而必须走 Mode 0 硬件 PPU？

对比 `open-pokered` 与 `open-pokefirered` 的图形硬件需求差异至关重要：

- `open-pokered` 复刻的是初代 Game Boy（`160×144`，全局仅 4 级灰阶、无硬件半透明），因此 `pokered-gba` 可以用 **GBA Mode 4（8bpp 256 色双缓冲位图，80 KiB VRAM）+ 脏矩形增量重绘 + 静止帧 `Reuse` 零绘制** 跑满 60 FPS。
- `open-pokefirered` 复刻的是原生 GBA 游戏（`240×160`，同时显示 **256 色 BG + 256 色 OBJ = 512 色 RGB555**，广泛依赖 **BG0–BG3 四层硬件优先级穿插、树冠遮挡、水面倒影、硬件 `BLDALPHA` 16 级半透明混合、`WIN0/WIN1` 圆形开窗及 OAM 仿射旋转缩放**）：
  - GBA **Mode 3**（16bpp 真彩位图）单帧即占 `75 KiB` VRAM，无法在 96 KiB VRAM 中双缓冲，且只剩 16 KiB OBJ VRAM；
  - GBA **Mode 4**（8bpp 索引位图）全局只有 256 色且不支持多层硬件 Alpha 混合；
  - 即使经过阶段一的零分配缓冲池化优化，ARM7TDMI CPU 每帧软件光栅化 4 层 `240×160` 仍需估算 **~101 万周期（3.6 倍帧预算）**，在物理上不可行。

**正确的架构解法——双后端硬件抽象层（`VideoPresenter`）**：

```mermaid
flowchart LR
    Game["firered-app 共享业务与视频状态\n(BG0..BG3 Tilemap + 4bpp Charblocks\n+ 128 OAM + 32 Affine + PLTT[512]\n+ WIN0/1 + BLDCNT/BLDALPHA)"]
    Soft["宿主软件光栅后端 (Desktop / Web / Mobile)\n复用 FieldRenderScratch 零分配合成 FrameBuffer\n100% 保持现有逐像素回归与截图兼容"]
    Hard["GBA 硬件 PPU 后端 (firered-gba)\nVBlank DMA3 直写 0x0600_0000 VRAM /\n0x0700_0000 OAM / 0x0500_0000 PLTT /\n0x0400_0000 DISPCNT & BLDCNT"]

    Game --> Soft
    Game --> Hard
```

- 在 Linux / Web / Mobile 上，保留已池化零分配的软件合成器输出 `FrameBuffer`，现有 E2E 与 mGBA 逐像素比对测试零退化；
- 在 `firered-gba` 上，直接把游戏内已有的 `BG0..BG3` screenblock 变更、4bpp 图块 DMA 队列、`native_palette` 的 512 个 `u16` RGB555 颜色字、128 个 OAM 槽位与 `BLDCNT`/`WIN0` 寄存器在 VBlank 期间通过 **DMA3 硬件传输** 写入 GBA PPU；
- 切到硬件 PPU 后，单帧软件 `draw` 的百万周期开销将骤降至 **`< 15,000` 周期/帧（`< 5.5%` CPU 预算）**，叠加阶段一后仅占 **`26.5%–38.6%`** 预算的 `update`，整帧稳居 **45% CPU 预算以内**。

---

### 3.4 瓶颈四：音频合成与慢速卡带（Flashcart Waitstate）实时性

1. **音频子系统**：
   - `perf_bench` 实测当前 `Mixer` 在 GBA 原生采样率 `13,379 Hz`（每帧 223 采样点）下**零堆分配**，x86 耗时仅 `3.6 µs`；但其内部使用了 `f32` 步进重采样（ARM7 无 FPU），且 70 MiB WAV 无法放入 32 MiB 卡带。
   - **GBA 方案**：将重采样累加器由 `f32` 改为 **`u32` Q16.16 定点数** 并放入 `.iwram`（32-bit 零等待内存），对接 GBA **DirectSound DMA1/DMA2 硬件 FIFO + Timer 0/1 + 4 路硬件 PSG 通道**，由紧凑 Sappy/`m4a` 音序器实时驱动乐器波表（CPU 占用约 **8%–12%**，ROM 占用 **`< 3 MiB`**）。
2. **烧录卡与真实卡带总线等待周期（Waitstates）**：
   - 借鉴 `pokered-gba` 的 `gba.ld` 与 `--slow-cart` 验证经验：将定点数音频混音内循环、LZ77/图块解包辅助函数、碰撞与精灵排序热函数显式标注 `#[instruction_set(arm::a32)] #[unsafe(link_section = ".iwram.text")]` 放入 **24 KiB IWRAM 代码预算** 内，即使在慢速烧录卡（关闭预取缓冲、ROM 等待周期退化为 4/2 cycles）上也不会掉帧。

---

## 4. 分阶段落地路线图（5 Phases）与阶段一验收实绩

```mermaid
flowchart TD
    P1["阶段一：宿主与全平台减重 [已完成]\n• 地图唯一块拆池 (550 个 const MAP_BLOB_XXXX, 3.69M)\n• MapRegistry 按需懒加载+裁剪 (34.64M -> 75.1KB)\n• FireRedGame Box 化 (567KB -> 30.3KB) & TitleScreen (592KB -> 256B)\n• FieldRenderScratch 与 UI/战斗缓冲复用 (大世界 draw 808KB -> 260B/帧)"]
    P2["阶段二：编译期静态 ROM 表与 4bpp+LZ77 资产管线\n• JSON 规则/脚本/事件预编译为 &'static [T] / 字节码 (零运行时 serde_json)\n• RGBA 贴图与地图块统一转 4bpp + RGB555 + GBA LZ77\n• Mon 紧凑 ID 化 + 盒内 80B BoxPokemon 直存"]
    P3["阶段三：#![no_std] + alloc 与 firered-platform 抽象\n• 复用 pokered-platform (OnceLock/LocalCell) + hashbrown\n• 剥离热路径 f32 为 Q16.16 定点数\n• 建立独立 crates/firered-gba (thumbv4t-none-eabi) 空壳启动与 128K Flash 扇区流式存档"]
    P4["阶段四：GBA Mode 0 硬件 PPU 显示后端接入\n• 抽象 VideoPresenter，桌面/网页保留软件 FrameBuffer\n• firered-gba 直写 BG0..BG3 / OAM / PLTT / BLDCNT / WIN0-1\n• 打通标题 -> 真新镇行走 -> 菜单 -> 单双打全流程真机画面"]
    P5["阶段五：m4a/DirectSound 硬件音频与真机周期/内存 CI 门禁\n• 接入 Sappy/m4a 音序 + DirectSound FIFO + PSG\n• 移植 Timer 2/3 周期门禁 (<=280,896 cyc) + heap_probe + --slow-cart 测试"]

    P1 --> P2 --> P3 --> P4 --> P5
```

### 各阶段验收指标与里程碑

1. **阶段一（全平台零回归瘦身，无需改渲染模型）—— 已完成**：
   - `maps_gen.rs` 3,400 处 `.bin` 内容寻址收敛为 **550 个共享 `const MAP_BLOB_XXXX` 切片（`3.69 MiB`）**，Studio 22/22 回归 100% 兼容；
   - 冷启动后常驻堆由 **`39.22 MiB` 降至 `3.60 MiB`（`-90.83%`，远优于 `< 12 MiB` 目标）**，全流程峰值堆由 **`54.84 MiB` 降至 `20.61 MiB`（`-62.42%`）**；
   - `size_of::<FireRedGame>()` 由 **`567,144 B` → `30,320 B`（`-94.65%`）**，`size_of::<TitleScreen>()` 由 **`591,720 B` → `256 B`（`-99.96%`）**，并由单测永久门禁守卫；
   - 大世界待机单帧总分配由 **`824,299 B` → `4,754 B`（`-99.42%`，其中 `draw` 仅 `260 B`）**、电脑盒浏览由 **`457,741 B` → `1,507 B`（`-99.67%`）**、背包切页由 **`835,844 B` → `16,328 B`（`-98.05%`）**，全场景 160 KiB 单帧违规归零。
2. **阶段二（零运行时 JSON 解析与原生图块压缩）**：
   - 生产环境彻底移除运行时 `serde_json` 大表解析，冷启动常驻堆降至 **`< 150 KiB`**；
   - 非城都图形与数据总 ROM 体积收敛至 **`<= 10 MiB`**。
3. **阶段三（`#![no_std] + alloc` 裸机编译打通与 128 KiB Flash 存档）**：
   - 新建独立工作区 `firered/crates/firered-gba`（与 `pokered-gba` 保持同一 `nightly` `build-std = ["core", "alloc"]` 工具链规范），产出首个可在 mGBA / 烧录卡引导并读写 128 KiB Flash `.sav` 的 `.gba` 镜像。
4. **阶段四（Mode 0 硬件 PPU 接入）**：
   - 真机 PPU 硬件合成 BG0–BG3、OAM 精灵、窗口裁剪与半透明特效，单帧总耗时控制在 **`< 140,000` 周期（`< 50%` 帧预算）**。
5. **阶段五（DirectSound / `m4a` 音序器与硬件 CI 门禁）**：
   - 总 `.gba` ROM 体积控制在 **`~16 MiB`**（兼容所有 16 MiB / 32 MiB GBA 烧录卡如 EverDrive GBA Mini、EZ-Flash Omega DE 及复刻 Flash 卡带）；
   - 建立与 `open-pokered` 同标准的 GitHub Actions GBA 硬件门禁（Timer 2/3 帧周期 `<= 4,389 ticks`、EWRAM 连续空闲堆 `>= 8 KiB`、慢速卡带 `--slow-cart` 零掉帧）。

---

## 5. 如何复现与追踪基准数据

仓库内置确定性基准工具链，后续任何面向 GBA 减重或渲染优化的改动均可通过以下命令直接量化对比（门禁自动校验结构体尺寸、单帧延迟、单帧堆分配、冷启动常驻堆及 160 KiB EWRAM 违规数）：

```bash
# 1. 运行基准测试器单元测试
python3 -B firered/tools/test_perf_benchmark.py

# 2. 采样当前工作树性能、堆分配与结构体布局报告
SDL_AUDIODRIVER=dummy python3 -B firered/tools/perf_benchmark.py record \
    --output tmp/perf-candidate.json \
    --markdown tmp/perf-report.md

# 3. 与阶段一后基线 firered/perf-baseline.json 执行回归门禁比对
python3 -B firered/tools/perf_benchmark.py compare \
    --baseline firered/perf-baseline.json \
    --candidate tmp/perf-candidate.json
```
