# GBA 真机运行 `open-pokefirered` 可行性深度研究报告

本文基于 [perf_bench.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/examples/perf_bench.rs)（基准数据见 [perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)）的实测剖析、Release ELF 段／符号表统计，以及同工作区姊妹项目 `open-pokered` 已在真实 GBA 硬件与 mGBA 周期门禁落地的 `pokered-gba`（`thumbv4t-none-eabi` + `agb`）工程实践，系统评估 **让 GBA 真机运行 `open-pokefirered` 复刻版** 的技术可行性、核心瓶颈与分阶段改造路径。

---

## 1. 核心结论

> **结论：当前桌面／网页形态不能直接编译进 GBA（直编可行性为 0%）；但在不推翻现有玩法与状态机语义的前提下，通过“5 阶段硬件适配架构改造”，完全可以让 GBA 真机（32 MiB Flash 卡带 / 烧录卡）以满帧 59.73 FPS 运行 `open-pokefirered`。**

支撑该判断的三条硬性事实：

1. **物理存在性证明**：原版《宝可梦 火红》（BPRE v1.0）本身就以 **16 MiB ROM + 256 KiB EWRAM + 32 KiB IWRAM + 96 KiB VRAM + 128 KiB Flash 存档** 在 16.78 MHz ARM7TDMI 上稳定 59.73 FPS 运行，距 GBA 卡带寻址上限（32 MiB ROM）仍有整整 **16 MiB 余量**。
2. **纯玩法逻辑（`update`）开销极低**：`perf_bench` 实测表明，当前引擎单打回合 `update` 中位数仅 **`0.7 µs`**、双打回合仅 **`1.3 µs`**、大世界步行／跨图连接仅 **`58–68 µs`**。真正吃掉 85%–98% 算力与每帧 **824 KiB** 堆分配的，是**宿主端全屏 240×160 RGBA8888 软件图层合成**——而这恰恰在 GBA 真机上由硬件 PPU（Mode 0 四层 Tile BG + 128 OAM + 硬件 `BLDALPHA`）**零 CPU 周期**完成。
3. **关键底层资产已提前就位**：
   - 共享底座 `dotzuki`（当前锁定提交 `7e3508e`）已具备完整的 `#![no_std] + alloc`、`hashbrown + FxHasher` 与 `libm` 支持，且已在姊妹仓 `pokered-gba`（6.52 MiB `.gba`，23.3 KiB IWRAM，100.6 KiB 静态 EWRAM）通过真机与慢速烧录卡（Waitstate 降级）验证；
   - `firered-data` 的 [gba_sav.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/gba_sav.rs) 已完整实现原版 128 KiB `FLASH1M_V103` 双槽磨损均衡、旋转扇区环与校验和读写；
   - 大世界 `LayerType`（8×8 4bpp 图块 + 13 组 16 色调色板 bank）、`native_palette`（`[u16; 512]` RGB555）、`battle_sendout`、`pokedex_native`、`fame_checker_video`、`diploma/video` 等模块内部**已经直接维护着 GBA 硬件语义的 BG 图块表、OAM 描述符、PLTT 与窗口混合寄存器**，只是在最后一跳用 CPU 光栅化成了 RGBA `FrameBuffer`。

---

## 2. GBA 硬件红线 vs `pokered-gba` 实绩 vs `open-pokefirered` 当前实测

以下数据全部取自本机 Release 实测（`size -A`、`perf_bench` 自定义全局分配器采样与 `pokered-gba` Release ELF）：

| 硬件维度 | GBA 真机物理上限 | `pokered-gba` 已落地实绩 | `open-pokefirered` 当前实测 | 超标倍数 | 当前状态与根因 |
| --- | ---: | ---: | ---: | ---: | --- |
| **ROM 容量** (`0x0800_0000`) | **32.00 MiB** (`33,554,432 B`) | **6.52 MiB** (`.text` 2.19M + `.rodata` 4.28M) | **153.66 MiB** ELF (`.rodata` **138.55 MiB** + `.text` **11.74 MiB**) | **4.8×** | **超标**：离线 WAV 音频占 **70.07 MiB**、未去重地图块占 **28.01 MiB**、未压缩 RGBA 贴图占 **~40 MiB** |
| **EWRAM** (`0x0200_0000`, 16-bit 总线) | **256.00 KiB** (`262,144 B`) | **100.6 KiB** 静态+栈，峰值堆 **≤144 KiB** | `FireRedGame` 单结构体 **`564,512 B` (551.3 KiB)**；冷启动常驻堆 **`51.73 MiB`**（`MapRegistry::load_all` 占 **34.64 MiB**） | **~215×** | **超标**：全量预解码 425+ 张地图进堆；`DoubleBattle` (`326.7 KiB`) 与 `Battle` (`74.4 KiB`) 内联嵌死在 `FireRedGame` 中 |
| **IWRAM** (`0x0300_0000`, 32-bit 零等待) | **32.00 KiB** (`32,768 B`) | **23.29 KiB** 热循环代码 + **8.46 KiB** 中断栈 | `FireRedGame::new` 栈帧达 **`1.61 MiB`**（需 16–64 MiB 宿主线程栈） | **~51×** | **超标**：大结构体按值构造跨栈传递；`f32` 软浮点与像素循环未剥离 |
| **VRAM** (`0x0600_0000`) | **96.00 KiB** (`64K BG + 32K OBJ`) | **80.00 KiB** (Mode 4 双缓冲 8bpp) | 单张 RGBA `FrameBuffer` **150.00 KiB**；场地单帧同时分配 **4 张图层缓冲 (`824.3 KiB`/帧)** | **8.6×** | **架构不兼容**：火红同时使用 512 色 + 硬件半透明混合（`BLDALPHA`），不能像初代四灰阶那样用 Mode 4 位图，必须走 **Mode 0 硬件 Tile/OBJ PPU** |
| **单帧 CPU 预算** (59.73 Hz) | **280,896 周期** (`16.74 ms` @ 16.78 MHz) | 待机 **21,312 周期** (`7.6%`)；移动峰值 **≤240k 周期** | 大世界估算 **244.6 万周期/帧** (`870.9%`，约 **6.8 FPS**)；背包切页 **272.5 万周期/帧** (`970.2%`) | **8.7× – 9.7×** | **超标在 `draw` 而非 `update`**：`draw` 占单帧耗时 **85%–99.8%** 及每帧 **488–770 次堆分配** |
| **卡带存档介质** (`0x0E00_0000`) | **128.00 KiB** (`FLASH1M_V103`, 32×4 KiB) | **32.00 KiB** SRAM (4×8 KiB 流式写) | 满盒 JSON 达 **`636,820 B`**（临时堆 **2.17 MiB**）；但 **`gba_sav` 固定 `131,072 B`**（快 **2.6×**，省 **7.1×** 堆） | **1.0×** | **已就绪**：仅需在 `gba_sav` 上增加按 4 KiB 扇区流式刷写接口对接 `0x0E00_0000` Flash 命令序列 |

---

## 3. 四大硬件瓶颈的精确拆解与解决方案

### 3.1 瓶颈一：156 MiB 嵌入式资源 → 如何压进 `<= 24 MiB` GBA ROM（留 8 MiB 代码空间）

对 `firered-data` 与 `firered-app` 全量非测试 `include_bytes!` / `include_str!` 的字节审计表明，156.25 MiB 原始资源中存在极高比例的宿主便利性膨胀，按 GBA 原生格式收敛后体积立降 **88% 以上**：

| 资源类别 | 当前嵌入格式与体积 | 膨胀根因 | GBA 原生收敛方案 | 收敛后预计 ROM 体积 |
| --- | --- | --- | --- | ---: |
| **BGM 音乐** (`assets/bgm/*`) | 预渲染 16-bit 循环 WAV：**62.82 MiB** | 离线展开成了立体声 PCM 波形（仅片尾曲一首即 5.17 MiB） | 编译期提取 Sappy/`m4a` MIDI 序列轨 + 共享 DirectSound 8-bit PCM 采样乐器库与 PSG 波表 | **~2.20 MiB** |
| **音效与宝可梦叫声** (`sfx/*`, `cries/*`) | 13,379 Hz PCM WAV：**7.25 MiB** | 全部以未压缩 WAV 存储 | PSG/序列音效走寄存器指令；386 种叫声采用原版压缩 PCM 波表 | **~0.65 MiB** |
| **大世界地图与图块集** (`assets/maps/*`) | 每图独立打包 `.bin`：**32.73 MiB** | **实测 SHA-256 去重发现**：3,400 个地图 `.bin` 重复拷贝了共享主/副 Tileset，唯一内容仅 **`3.69 MiB`（重复率 87.9%！）** | 拆分为共享主/副 Tileset 池（4bpp + LZ77）+ 每图独立 Metatile 网格 | **~2.40 MiB** |
| **战斗正背面精灵** (`battle_fronts/backs`) | 386×2 张 64×64 RGBA8888：**12.03 MiB** | 每张占 `16,384 B` 未压缩 32 位像素 | 转为原生 4bpp 索引图块（`2,048 B`/张）+ 16 色 RGB555 调色板 + BIOS `LZ77UnCompWram` (`swi 0x11`) | **~0.75 MiB** |
| **其余 UI / 图标 / 训练师贴图** | RGBA8888 / 8bpp `.bin`：**~26.85 MiB** | 宝可梦图标、电脑壁纸、图鉴、开场动画均为未压缩 RGBA/8bpp | 4bpp/8bpp 索引图块 + BIOS LZ77 压缩 | **~3.20 MiB** |
| **剧情脚本、文本与静态表** (`*.json`) | JSON 源码字符串：**~9.26 MiB** | 运行时由 `serde_json` 解析成堆对象 | `build.rs` 预编译为紧凑定长字节码与 `&'static [T]` `#[repr(C)]` ROM 表（零 JSON 文本驻留） | **~2.80 MiB** |
| **ARM7 Thumb 机器码** (`.text`) | x86_64 `.text`：**11.74 MiB** | 含 `std`、`serde_json` AST 解析器、`studio-preview` 及软光栅代码 | `thumbv4t-none-eabi` + `lto = "fat"` + `panic = "abort"`，剥离 Studio 预览与 JSON 解析器 | **~3.80 MiB** |
| **合计（目标 GBA ROM）** | **~162.68 MiB** | — | — | **~15.80 MiB**（仅为 32 MiB 上限的 **49%**） |

---

### 3.2 瓶颈二：54.8 MiB 堆内存与 564 KiB `FireRedGame` → 如何压进 `256 KiB` EWRAM

`perf_bench` 的分配器追踪揭示了三个决定性的内存事实：

1. **`MapRegistry::load_all()` 独占 `34.64 MiB` 常驻堆**：当前启动时把全部 425+ 张地图一次性解码为 `Vec<[u8; 64]>` 与 `Vec<Metatile>` 驻留内存。而在任意时刻，玩家只会处于 **1 张当前地图 + 最多 4 张边界连接邻图**。改为按需从 ROM 零拷贝借用（或仅维护容量为 5 的解码地图缓存槽），**34.64 MiB 瞬间降至 `< 48 KiB`**。
2. **`FireRedGame` 结构体自身达 `564,512 B`（2.15 倍 EWRAM）**：根因是互斥生命周期的大状态被同时内联进了 `FireRedGame`：
   - `Option<DoubleBattle>`：**`326,728 B`**
   - `Option<Battle>`：**`74,408 B`**
   - `TitleScreen` 又将整颗 `FireRedGame` 内联其中，膨胀至 **`588,528 B`**！
   - 将互斥主场景改为堆上按需分配的枚举所有者（Overworld 态释放战斗内存，进入单打／双打时借用同一块 ~48 KiB 战斗工作区，与原版 `AllocZeroed(sizeof(struct BattleResources))` 完全一致），并仿照 `pokered-gba` 使用 `.bss` 静态槽原位初始化 + 64 KiB `EWRAM_STACK`，即可将常驻游戏主结构压至 **`< 28 KiB`**、栈峰值压至 **`< 12 KiB`**。
3. **`Mon` 结构体与字符串键瘦身**：
   - 当前单只 `Mon` 占 `480 B` 栈空间 + 约 `300 B` 堆 `String`（且无条件携带 7 个 `studio-preview` 专用的 `Arc<...>` 字段），导致 14 盒 × 30 只 = 420 只盒内宝可梦占用超过 **320 KiB**。
   - 在非 `studio-preview` 构建下条件编译剔除 `Arc` 字段，将种族／招式／道具／地图／旗标统一收敛为 `u16` 紧凑 ID，盒内存储直接使用 [gba_sav.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/gba_sav.rs) 已实现的 **80 字节原版 `BoxPokemon` 表示**（取用时解码为完整 `Mon`），420 只盒内宝可梦仅占 **`33,600 B`（32.8 KiB）**，与原版 GBA 字节级一致！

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
  - 用 ARM7TDMI CPU 每帧软件合成 4 层 `240×160`（实测 `draw` 每帧分配 `824 KiB`、估算耗费 **245 万周期 = 8.7 倍帧预算**）在物理上不可行。

**正确的架构解法——双后端硬件抽象层（`VideoPresenter`）**：

```mermaid
flowchart LR
    Game["firered-app 共享业务与视频状态\n(BG0..BG3 Tilemap + 4bpp Charblocks\n+ 128 OAM + 32 Affine + PLTT[512]\n+ WIN0/1 + BLDCNT/BLDALPHA)"]
    Soft["宿主软件光栅后端 (Desktop / Web / Mobile)\n合成至 240x160 RGBA FrameBuffer\n100% 保持现有逐像素回归与截图兼容"]
    Hard["GBA 硬件 PPU 后端 (firered-gba)\nVBlank DMA3 直写 0x0600_0000 VRAM /\n0x0700_0000 OAM / 0x0500_0000 PLTT /\n0x0400_0000 DISPCNT & BLDCNT"]

    Game --> Soft
    Game --> Hard
```

- 在 Linux / Web / Mobile 上，保留现有软件合成器输出 `FrameBuffer`，现有 400+ 条 E2E 与 mGBA 逐像素比对测试零退化；
- 在 `firered-gba` 上，直接把游戏内已有的 `BG0..BG3` screenblock 变更、4bpp 图块 DMA 队列、`native_palette` 的 512 个 `u16` RGB555 颜色字、128 个 OAM 槽位与 `BLDCNT`/`WIN0` 寄存器在 VBlank 期间通过 **DMA3 硬件传输** 写入 GBA PPU！
- 切到硬件 PPU 后，原本每帧 `2,446,243` 周期的软件 `draw` 骤降至 **`< 15,000` 周期/帧（`< 5.5%` CPU 预算，且单帧堆分配降为 `0 B`）**！

---

### 3.4 瓶颈四：音频合成与慢速卡带（Flashcart Waitstate）实时性

1. **音频子系统**：
   - `perf_bench` 实测当前 `Mixer` 在 GBA 原生采样率 `13,379 Hz`（每帧 223 采样点）下**零堆分配**，x86 耗时仅 `3.6 µs`；但其内部使用了 `f32` 步进重采样（ARM7 无 FPU，软浮点乘法／加法每采样点会放大约 8–10 倍开销），且 70 MiB WAV 无法放入 32 MiB 卡带。
   - **GBA 方案**：将重采样累加器由 `f32` 改为 **`u32` Q16.16 定点数** 并放入 `.iwram`（32-bit 零等待内存），对接 GBA **DirectSound DMA1/DMA2 硬件 FIFO + Timer 0/1 + 4 路硬件 PSG 通道**，由紧凑 Sappy/`m4a` 音序器实时驱动乐器波表（CPU 占用约 **8%–12%**，ROM 占用 **`< 3 MiB`**）。
2. **烧录卡与真实卡带总线等待周期（Waitstates）**：
   - 借鉴 `pokered-gba` 的 `gba.ld` 与 `--slow-cart` 验证经验：将定点数音频混音内循环、LZ77/图块解包辅助函数、碰撞与精灵排序热函数显式标注 `#[instruction_set(arm::a32)] #[unsafe(link_section = ".iwram.text")]` 放入 **24 KiB IWRAM 代码预算** 内，即使在慢速烧录卡（关闭预取缓冲、ROM 等待周期退化为 4/2 cycles）上也不会掉帧。

---

## 4. 分阶段落地路线图（5 Phases，兼顾现有全平台收益）

```mermaid
flowchart TD
    P1["阶段一：宿主与全平台减重 (立竿见影惠及 Web/Mobile)\n• 地图 Tileset 去重 (31.9M -> 3.7M)\n• 地图按需加载 (省 34.6M 堆)\n• 消除 field_render 每帧 824 KB 临时分配\n• 互斥 Box 化 Battle/DoubleBattle (FireRedGame 564 KB -> <28 KB)"]
    P2["阶段二：编译期静态 ROM 表与 4bpp+LZ77 资产管线\n• JSON 规则/脚本/事件预编译为 &'static [T] / 字节码 (零运行时 serde_json)\n• RGBA 贴图统一转 4bpp + RGB555 + GBA LZ77\n• Mon 紧凑 ID 化 + 盒内 80B BoxPokemon 直存"]
    P3["阶段三：#![no_std] + alloc 与 firered-platform 抽象\n• 复用 pokered-platform (OnceLock/LocalCell) + hashbrown\n• 剥离热路径 f32 为 Q16.16 定点数\n• 建立独立 crates/firered-gba (thumbv4t-none-eabi) 空壳启动与 128K Flash 扇区流式存档"]
    P4["阶段四：GBA Mode 0 硬件 PPU 显示后端接入\n• 抽象 VideoPresenter，桌面/网页保留软件 FrameBuffer\n• firered-gba 直写 BG0..BG3 / OAM / PLTT / BLDCNT / WIN0-1\n• 打通标题 -> 真新镇行走 -> 菜单 -> 单双打全流程真机画面"]
    P5["阶段五：m4a/DirectSound 硬件音频与真机周期/内存 CI 门禁\n• 接入 Sappy/m4a 音序 + DirectSound FIFO + PSG\n• 移植 Timer 2/3 周期门禁 (<=280,896 cyc) + heap_probe + --slow-cart 测试"]

    P1 --> P2 --> P3 --> P4 --> P5
```

### 各阶段验收指标与里程碑

1. **阶段一（全平台零回归瘦身，无需改渲染模型）**：
   - 网页端 `.wasm.gz` 与桌面端二进制直接缩小 **~28 MiB**；
   - 冷启动常驻堆由 **51.7 MiB → `< 12 MiB`**；
   - `size_of::<FireRedGame>()` 由 **`564,512 B` → `< 32,768 B`**，彻底摆脱 16–64 MiB 大线程栈需求；
   - 大世界 `draw` 每帧堆分配由 **`824,299 B` → `< 4,096 B`**，移动端与低功耗浏览器帧耗立降 40%+。
   - **验收门禁**：`python3 firered/tools/perf_benchmark.py compare` 量化验证 + 既有全套回归 100% 通过。
2. **阶段二（零运行时 JSON 解析与原生图块压缩）**：
   - 生产环境彻底移除运行时 `serde_json` 大表解析，冷启动堆降至 **`< 150 KiB`**；
   - 图形与数据总 ROM 体积收敛至 **`<= 10 MiB`**。
3. **阶段三（`#![no_std] + alloc` 裸机编译打通与 128 KiB Flash 存档）**：
   - 新建独立工作区 `firered/crates/firered-gba`（与 `pokered-gba` 保持同一 `nightly` `build-std = ["core", "alloc"]` 工具链规范），产出首个可在 mGBA / 烧录卡引导并读写 128 KiB Flash `.sav` 的 `.gba` 镜像。
4. **阶段四（Mode 0 硬件 PPU 接入）**：
   - 真机 PPU 硬件合成 BG0–BG3、OAM 精灵、窗口裁剪与半透明特效，单帧总耗时控制在 **`< 140,000` 周期（`< 50%` 帧预算）**。
5. **阶段五（DirectSound / `m4a` 音序器与硬件 CI 门禁）**：
   - 总 `.gba` ROM 体积控制在 **`~16 MiB`**（兼容所有 16 MiB / 32 MiB GBA 烧录卡如 EverDrive GBA Mini、EZ-Flash Omega DE 及复刻 Flash 卡带）；
   - 建立与 `open-pokered` 同标准的 GitHub Actions GBA 硬件门禁（Timer 2/3 帧周期 `<= 4,389 ticks`、EWRAM 连续空闲堆 `>= 8 KiB`、慢速卡带 `--slow-cart` 零掉帧）。

---

## 5. 如何复现与追踪基准数据

仓库现已内置确定性基准工具链，后续任何面向 GBA 减重或渲染优化的改动均可通过以下命令直接量化对比：

```bash
# 1. 运行基准测试器单元测试
python3 -B firered/tools/test_perf_benchmark.py

# 2. 采样当前工作树性能、堆分配与结构体布局报告
SDL_AUDIODRIVER=dummy python3 -B firered/tools/perf_benchmark.py record \
    --output tmp/perf-candidate.json \
    --markdown tmp/perf-report.md

# 3. 与基线 firered/perf-baseline.json 执行回归门禁比对
python3 -B firered/tools/perf_benchmark.py compare \
    --baseline firered/perf-baseline.json \
    --candidate tmp/perf-candidate.json
```
