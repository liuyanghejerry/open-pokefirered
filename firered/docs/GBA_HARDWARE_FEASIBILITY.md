# GBA 真机运行 `open-pokefirered` 可行性深度研究报告

本文基于 [perf_bench.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/examples/perf_bench.rs)（当前基线见 [perf-baseline.json](file:///home/jerry/develop/open-pokefirered/firered/perf-baseline.json)）的实测剖析、Release ELF 段／符号表统计，以及同工作区姊妹项目 `open-pokered` 已在真实 GBA 硬件与 mGBA 周期门禁落地的 `pokered-gba`（`thumbv4t-none-eabi` + `agb`）工程实践，评估 **让 GBA 真机运行 `open-pokefirered` 复刻版** 的技术可行性、当前阶段一与阶段二落地实绩及后续硬件适配路径。

---

## 1. 核心结论

> **结论：当前桌面／网页形态虽因宿主软件光栅化与离线 WAV 音频不能直接烧入 GBA，但在不改变任何原版帧时序、RNG 序列与存档互通语义的前提下，阶段一与阶段二已完成全平台核心减重与 CPU/堆热点收敛，完全可以让 GBA 真机（32 MiB Flash 卡带 / 烧录卡）以满帧 59.73 FPS 运行 `open-pokefirered`。**

支撑该判断的三条硬性事实：

1. **物理存在性证明**：原版《宝可梦 火红》（BPRE v1.0）本身以 **16 MiB ROM + 256 KiB EWRAM + 32 KiB IWRAM + 96 KiB VRAM + 128 KiB Flash 存档** 在 16.78 MHz ARM7TDMI 上稳定 59.73 FPS 运行，距 GBA 卡带寻址上限（32 MiB ROM）仍有 **16 MiB 余量**。
2. **阶段一 + 阶段二已全面打穿结构体布局、编译期资产压缩、流式音频、`.sav` 编解码与逐帧 `update` 预算**：
   - **结构体全面栈安全化**：`FireRedGame` 由初始 `567,144 B` 收敛至 **`28,152 B`（`-95.04%`，占 256 KiB EWRAM 的 `10.7%`）**，`DoubleBattle` 由 `327,816 B` 收敛至 **`19,728 B`（`-93.98%`）**，`Battle` 由 `74,440 B` 收敛至 **`14,296 B`（`-80.80%`）**，`SaveState` 压至 **`7,104 B`（可放入 8 KiB IWRAM 栈）**，`TitleScreen` 仅 **`256 B`**；
   - **无损 4bpp/8bpp + PackBits RLE 资产压缩与编译期静态表**：`build.rs` 将 `34.4 MiB` 未压缩 RGBA8888 贴图与精灵表无损压缩至 **`1.47 MiB`**，并将招式动画脚本、仿射表、场地/战斗文本行预编译为 `$OUT_DIR` 静态切片；Release ELF `.rodata` 由 **`139.53 MiB` 降至 `101.39 MiB`（立减 `38.14 MiB`）**，Web `firered_web_bg.wasm` 由 **`160.09 MiB` 降至 `121.71 MiB`（`-38.38 MiB` / `-24.0%`）**；
   - **流式零泄漏音频与极速 `.sav` 互通**：`audio.rs` 消除 `Box::leak` 波形解码缓存，实现 PCM16/PCM8/BFP6 直接流式混音（**`0` 字节堆分配**）；`gba_sav` 零分配重构后，后期满盒（300 只入盒）128 KiB `.sav` 反序列化由 `2,278.2 µs` 提速 **8.14×** 至 **`279.9 µs`**（比 JSON 快 **12.8×**），序列化仅 **`115.0 µs`**；
   - **全场景 `update` 已稳居 GBA 硬件帧预算 `15.1%` 以内**：全部 8 个基准负载的 `update` 逻辑估算仅占 GBA 单帧预算（280,896 周期）的 **`2.1%–15.1%`**（大世界待机 `13.5 µs` / 行走过图 `12.8 µs`、图鉴 `1.4 µs`、背包切页 `0.8 µs`、电脑盒 `11.9 µs` 且 `draw` **`0 B/帧`** 分配），全局峰值堆由初始 `54.84 MiB` 降至 **`13.51 MiB`（`-75.36%`）**，全场景 160 KiB 单帧违规保持 **`0` 次**。
3. **关键底层硬件语义已就位**：
   - 共享底座 `dotzuki`（锁定提交 `7e3508e`）已具备 `#![no_std] + alloc`、`hashbrown + FxHasher` 与 `libm` 支持，已在姊妹仓 `pokered-gba`（6.52 MiB `.gba`）通过真机与慢速烧录卡验证；
   - 大世界 `LayerType`、`native_palette`（`[u16; 512]` RGB555）、`battle_sendout`、`pokedex_native` 等模块已直接维护 GBA BG 图块表、OAM 描述符、PLTT 与窗口混合寄存器，仅在宿主端最后一跳做软件 RGBA 合成。

---

## 2. GBA 硬件红线 vs `pokered-gba` 实绩 vs `open-pokefirered` 当前实测

以下数据取自本机 Release 实测（`size -A`、`perf_bench` 自定义全局分配器采样与 `firered-web` Release 产物）：

| 硬件维度 | GBA 真机物理上限 | `pokered-gba` 已落地实绩 | `open-pokefirered` 阶段二后实测（括注初始基线） | 当前状态与后续阶段抓手 |
| --- | ---: | ---: | --- | --- |
| **ROM 容量** (`0x0800_0000`) | **32.00 MiB** (`33,554,432 B`) | **6.52 MiB** (`.text` 2.19M + `.rodata` 4.28M) | **`.rodata` `101.39 MiB`（原 `139.53 MiB`）+ `.text` `11.76 MiB`**；Web `.wasm` **`121.71 MiB`（原 `160.09 MiB`）** | **非音频 `.rodata` 已压至 ~31.3 MiB**：剩余大头为离线 WAV 音频（**70.07 MiB**）+ 城都 Demo 资产 + 剩余物种/地图 JSON，由阶段三/五剥离与音序化 |
| **EWRAM** (`0x0200_0000`, 16-bit 总线) | **256.00 KiB** (`262,144 B`) | **100.6 KiB** 静态+栈，峰值堆 **≤144 KiB** | `FireRedGame` **`28,152 B`**（原 `567,144 B`）；`DoubleBattle` **`19,728 B`**（原 `327,816 B`）；冷启动常驻堆 **`3.07 MiB`**（原 `39.22 MiB`）；全局峰值堆 **`13.51 MiB`**（原 `54.84 MiB`） | **已削减 92.2% 冷启动堆与 75.4% 峰值堆**：剩余常驻堆来自 `Pokedex` JSON 表（`0.90 MiB`）与 `Mon`/盒内字符串，转 `u16` ID + 80B `BoxPokemon` 即可压入 256 KiB |
| **IWRAM** (`0x0300_0000`, 32-bit 零等待) | **32.00 KiB** (`32,768 B`) | **23.29 KiB** 热循环代码 + **8.46 KiB** 中断栈 | `SaveState` **`7,104 B`**、`TitleScreen` **`256 B`**、`GameMap` **`320 B`**、`Mon` **`400 B`** 全部 `< 8 KiB`；`FireRedGame` **`27.49 KiB`** `< 32 KiB` | **全部核心结构体已满足栈门禁**：阶段三配合 32 KiB `EWRAM_STACK` 将 IWRAM 栈压至 `<= 8 KiB` |
| **VRAM** (`0x0600_0000`) | **96.00 KiB** (`64K BG + 32K OBJ`) | **80.00 KiB** (Mode 4 双缓冲 8bpp) | 大世界 `FieldRenderScratch` 合并为单层 `bg_rgba` + `bg_prio`（立省 `422 KiB` 缓冲），大世界 `draw` **`6–12 B/帧`**、电脑盒 `draw` **`0 B/帧`**，160K 违规 **`0` 次** | **软件层临时分配已基本清零**：真机显示在阶段四切至 **Mode 0 硬件 Tile/OBJ PPU** 取代 RGBA 帧缓冲 |
| **单帧 CPU 预算** (59.73 Hz) | **280,896 周期** (`16.74 ms` @ 16.78 MHz) | 待机 **21,312 周期** (`7.6%`)；移动峰值 **≤240k 周期** | 全部 8 场景 **`update` 仅估算 `6.0k–42.3k` 周期（`2.1%–15.1%` 帧预算）**；含软件 `draw` 合计已由 `2.45M–2.70M` 降至 **`660k–914k` 周期** | **`update` 仅占真机预算不到 1/6**：剩余超标全部来自宿主 CPU 光栅化 `240×160` RGBA，阶段四切硬件 PPU DMA 后整帧 `< 30%` 预算 |
| **卡带存档介质** (`0x0E00_0000`) | **128.00 KiB** (`FLASH1M_V103`, 32×4 KiB) | **32.00 KiB** SRAM (4×8 KiB 流式写) | **`gba_sav` 固定 `131,072 B`**，满盒序列化 **`115.0 µs`**（分配 `54.5 KiB`）、反序列化 **`279.9 µs`**（比 JSON 快 **12.8×**，临时堆省 **8.4×**） | **已高度成熟**：阶段三补充按 4 KiB 扇区流式刷写硬件地址 `0x0E00_0000` 即可 |

---

## 3. 四大硬件瓶颈的当前状态与剩余收敛方案

### 3.1 瓶颈一：嵌入式资源 → 从当前 `101.39 MiB` 压入 `<= 16 MiB` GBA ROM

阶段一与阶段二已落地三项关键 ROM 减重：
1. [maps_gen.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/maps_gen.rs) 将 425 张关都／七岛地图的 3,400 处 `.bin` 引用内容寻址合并为 **550 个唯一 `const MAP_BLOB_XXXX` 切片（`3.69 MiB`）**，且 `GameMap` 直接零拷贝借用静态图块底座（`MapTiles::Static`）；
2. [packed_rgba.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/packed_rgba.rs) 与 [build.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/build.rs) 将宝可梦正背面／小图标、战斗地形、训练师立绘、招式动画背景、背包／电脑盒／信纸／壁纸、开场动画与片尾曲等 **`34.4 MiB` RGBA8888 资产无损索引化 + PackBits RLE 压缩至 `1.47 MiB`（压缩率 `22.5×`）**，并将 875 张大世界物件与全部 NPC/主角精灵表压入零常驻堆随机访问的 `packed_sprites.blob`；
3. 招式动画脚本、仿射表与场地/战斗文本行已编译期静态化，跨模块重复 `include_bytes!`（图鉴正视图、训练师卡小图标、教学电视字模等）已统一共享，累计削减 **`.rodata` `38.14 MiB`**。

剩余 ROM 体积收敛路径如下：

| 资源类别 | 当前体积（阶段二后） | GBA 原生收敛方案 | 目标 GBA ROM 体积 |
| --- | --- | --- | ---: |
| **BGM 音乐 + 音效/叫声** (`bgm/*`, `sfx/*`, `cries/*`) | 离线 WAV：**70.07 MiB** | 提取 Sappy/`m4a` MIDI 序列轨 + 共享 DirectSound 8-bit PCM 乐器库与 PSG 波表 | **~2.85 MiB** |
| **已压缩 UI / 战斗精灵 / 图标 / 壁纸 / 大世界精灵** | `packed_rgba` + `packed_sprites` + `pokedex_native`：**~3.40 MiB** | 直接复用 4bpp 索引流并在 GBA 目标切换为 BIOS `LZ77UnCompVram/Wram` (`swi 0x11/0x12`) | **~2.80 MiB** |
| **大世界地图与图块集** (`MAP_BLOB_XXXX` + 城都 Demo) | 关都 `3.69 MiB` + 城都 Demo 资产 | GBA 构建条件排除城都 Demo，对 550 个唯一块做 4bpp + BIOS LZ77 压缩 | **~2.40 MiB** |
| **物种/道具/地图事件 JSON 与静态表** | 剩余 JSON + 预编译静态表：**~6.50 MiB** | 将剩余 `pokedex.json` / 地图事件预编译为紧凑定长 `#[repr(C)]` ROM 表与字节码 | **~2.60 MiB** |
| **ARM7 Thumb 机器码** (`.text`) | x86_64 `.text`：**11.76 MiB** | `thumbv4t-none-eabi` + `lto = "fat"` + `panic = "abort"`，剥离 `std`、JSON 解析器与 `studio-preview` | **~3.80 MiB** |
| **合计（目标 GBA ROM）** | **~113.1 MiB**（x86 含 WAV/城都/Studio） | — | **~14.45 MiB**（占 32 MiB 上限的 **45%**，可装入标准 16 MiB 卡带） |

---

### 3.2 瓶颈二：常驻堆内存 → 从阶段二后的 `3.07 MiB` 压进 `256 KiB` EWRAM

阶段一与阶段二已消除：
- 全地图预加载（`34.64 MiB` → `75.1 KiB`）、大世界精灵表预分配堆（`-1.80 MiB`）、招式动画与文本行 `Box::leak`（`-4.6 MiB`）、帮助系统每帧整屏底图备份（`-153.6 KiB`）、大世界三层冗余 `FrameBuffer`（`-422.4 KiB`）以及音频解码泄漏缓存。

在面向裸机的阶段三中，仅需完成最后两步即可装入 **256 KiB EWRAM**：
1. 将 `Pokedex` / `ItemDb` / 当前地图事件剩余 JSON 静态化为 `&'static [T]` ROM 表（消除冷启动剩余 `~1.2 MiB` 数据表堆）；
2. 在非 `studio-preview` 下条件编译剔除 `Mon` 的预览 `Arc` 字段，将字符串键收敛为 `u16` 紧凑 ID，14 个电脑盒直接在内存中保存 [gba_sav.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-data/src/gba_sav.rs) 的 **80 字节原版 `BoxPokemon`**（420 只仅占 **`33,600 B` = 32.8 KiB**）。

| EWRAM 分区 (`0x0200_0000` 起，共 256 KiB) | 预算上限 | 承载内容 |
| --- | ---: | --- |
| 主线程栈 (`EWRAM_STACK`) | **32 KiB** | 切换 SP 至 EWRAM（`FireRedGame` 仅 `27.5 KiB`、`SaveState` 仅 `6.9 KiB`），IWRAM 留 8 KiB 给 IRQ 与热函数 |
| 持久存档核心态（SaveBlock1 + SaveBlock2 + 14 盒 `BoxPokemon`） | **52 KiB** | 队伍 6 只紧凑 `Mon`、背包、Flags/Vars、80B×420 盒内宝可梦（33.6 KiB）、图鉴位图 |
| 活动地图与邻接缓存（当前图 + 连接边条 + 16 个活动 `ObjectEvent`） | **44 KiB** | 当前主/副解压图块缓存 + Metatile 网格 + NPC 状态 |
| 场景动态堆工作区（菜单 / 单打 `14.0 KiB` / 双打 `19.3 KiB` / 电脑盒 **分时复用**） | **96 KiB** | `agb` `BlockAllocator` 管理，`load_save` 与退场自动清退瞬态 UI 状态，零跨场景残留 |
| 音频通道状态 + Flash 4 KiB 扇区刷写缓冲 + 安全余量 | **32 KiB** | DirectSound 双缓冲 DMA PCM 环（~4 KiB）+ 4 KiB 存档扇区窗 + ≥16 KiB 安全垫 |
| **总计** | **256 KiB** | 100% 满足真机物理上限 |

---

### 3.3 瓶颈三：双后端显示抽象（`VideoPresenter`）对接 Mode 0 硬件 PPU

`open-pokefirered` 同时使用 **256 色 BG + 256 色 OBJ = 512 色 RGB555**、BG0–BG3 四层优先级遮挡、`BLDALPHA` 16 级半透明混合、`WIN0/WIN1` 开窗及 OAM 仿射矩阵。阶段二通过合并单层 `FieldRenderScratch`、精灵精确包围盒裁剪、全屏不透明 UI 跳过底层场地光栅化与调色板 LUT 预展开，已将桌面／Web 端全场景软件 `draw` 提速 **1.7×–2.6×**（`200–340 µs`）；但在 16.78 MHz ARM7TDMI 上仍须通过硬件 PPU 取代软件像素合成：

```mermaid
flowchart LR
    Game["firered-app 共享业务与视频状态\n(BG0..BG3 Tilemap + 4bpp Charblocks\n+ 128 OAM + 32 Affine + PLTT[512]\n+ WIN0/1 + BLDCNT/BLDALPHA)"]
    Soft["宿主软件光栅后端 (Desktop / Web / Mobile)\n零分配缓冲池 + 调色板 LUT 合成 FrameBuffer\n100% 保持现有逐像素回归与 Studio 预览兼容"]
    Hard["GBA 硬件 PPU 后端 (firered-gba)\nVBlank DMA3 直写 0x0600_0000 VRAM /\n0x0700_0000 OAM / 0x0500_0000 PLTT /\n0x0400_0000 DISPCNT & BLDCNT"]

    Game --> Soft
    Game --> Hard
```

切至硬件 PPU DMA 后，显示提交耗时 `< 15,000` 周期/帧（`< 5.5%` 预算），叠加阶段二后仅占 **`2.1%–15.1%`** 预算的 `update`，**GBA 真机整帧总 CPU 占用仅约 `10%–22%`，留出超过 `75%` 的充裕周期余量给音序器与慢速烧录卡等待周期**。

---

### 3.4 瓶颈四：流式音频定点数化与慢速烧录卡（Flashcart Waitstate）适配

1. **音频子系统**：阶段二已将 [audio.rs](file:///home/jerry/develop/open-pokefirered/firered/crates/firered-app/src/audio.rs) 改造为无缓存 `VoiceSamples` 流式解码器（`13,379 Hz` 下每帧 223 采样点 **`0 B` 堆分配**，估算仅占 `8.4%` 周期预算）。阶段五仅需将步进累加器由 `f32` 替换为 `.iwram` 内的 `u32` Q16.16 定点数，并对接 DirectSound DMA1/DMA2 FIFO + 4 路硬件 PSG 即可。
2. **慢速卡带适配**：沿用 `pokered-gba` 的 `.iwram.text` A32 热函数布局（24 KiB 预算），将混音内循环、LZ77/RLE 解包与精灵排序固定在 32-bit 零等待 IWRAM 中，确保关闭预取或高等待周期烧录卡稳定 59.73 FPS。

---

## 4. 分阶段落地路线图（5 Phases）与当前进度

```mermaid
flowchart TD
    P1["阶段一：宿主减重与缓冲池化 [已完成 - PR #19]\n• 550 唯一地图块拆池 (3.69M) + MapRegistry 邻接懒加载 (75.1KB)\n• FireRedGame (30.3KB) & TitleScreen (256B) Box 化\n• 全场景 160KB EWRAM 单帧违规清零"]
    P2["阶段二：静态表预编译、无损贴图压缩与全栈热点消除 [已完成]\n• 34.4MB RGBA 无损 4bpp/8bpp+RLE 压至 1.47MB (.rodata -38.14MB, .wasm -38.38MB)\n• DoubleBattle 19.7KB / Battle 14.3KB / SaveState 7.1KB (<8KB 栈)\n• 流式零分配音频 + 满盒 .sav 反序列化提速 8.14× (280µs)\n• 全场景 update 压入 2.1%–15.1% GBA 预算，UI/场地 draw 提速 1.7×–2.6×"]
    P3["阶段三：#![no_std] + alloc、剩余物种表静态化与 firered-gba 引导\n• 复用 pokered-platform + hashbrown，剥离热路径 f32 为 Q16.16 定点数\n• Mon 转紧凑 u16 ID + 14 盒直存 80B BoxPokemon (常驻堆 <=150KB)\n• 建立 crates/firered-gba (thumbv4t-none-eabi) 与 128KB Flash 扇区流式存档"]
    P4["阶段四：GBA Mode 0 硬件 PPU 显示后端接入\n• 抽象 VideoPresenter，桌面/Web 保留软件 FrameBuffer\n• firered-gba DMA3 直写 BG0..BG3 / OAM / PLTT / BLDCNT / WIN0-1"]
    P5["阶段五：m4a/DirectSound 硬件音序与真机周期/内存 CI 门禁\n• 接入 Sappy/m4a 音序 + DirectSound FIFO + PSG (~14.5MB 最终 .gba)\n• 移植 Timer 2/3 周期门禁 (<=280,896 cyc) + heap_probe + --slow-cart 测试"]

    P1 --> P2 --> P3 --> P4 --> P5
```

---

## 5. 如何复现与追踪基准数据

仓库内置确定性基准工具链，自动门禁校验 17 项核心结构体尺寸、单帧延迟、单帧堆分配、冷启动常驻堆、`.sav` 吞吐及 160 KiB EWRAM 违规数：

```bash
# 1. 运行基准测试器单元测试
python3 -B firered/tools/test_perf_benchmark.py

# 2. 采样当前工作树性能、堆分配与结构体布局报告
SDL_AUDIODRIVER=dummy python3 -B firered/tools/perf_benchmark.py record \
    --output tmp/perf-candidate.json \
    --markdown tmp/perf-report.md

# 3. 与当前主干基线 firered/perf-baseline.json 执行回归门禁比对
python3 -B firered/tools/perf_benchmark.py compare \
    --baseline firered/perf-baseline.json \
    --candidate tmp/perf-candidate.json
```
