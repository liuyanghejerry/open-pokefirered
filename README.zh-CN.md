<div align="center">

[**English**](README.md) · **简体中文**

# open-pokefirered

### 一套 `#![no_std]` Rust 核心，从现代七端直达 `16.78 MHz` GBA 裸机。

**可玩、可改、可逐帧验证的《宝可梦 火红》（BPRE v1.0）全平台开源复刻。**<br>
浏览器零安装即开即玩 · 桌面与三端原生触控 · `31.98 MiB` GBA 裸机卡带 · `128 KiB .sav` 原作双向互通

[**立即在线试玩**](https://liuyanghejerry.github.io/open-pokefirered/) ·
[**八端平台矩阵**](#一套核心横跨现代七端与-gba-裸机) ·
[**60 秒跑起来**](#60-秒跑起来) ·
[**FireRed Studio**](#firered-studio同源创作工作台) ·
[**下载 Release**](https://github.com/liuyanghejerry/open-pokefirered/releases) ·
[**文档导航**](#文档导航)

[![CI](https://github.com/liuyanghejerry/open-pokefirered/actions/workflows/ci.yml/badge.svg)](https://github.com/liuyanghejerry/open-pokefirered/actions/workflows/ci.yml)
[![License: GPL v3+](https://img.shields.io/badge/License-GPLv3%2B-blue.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Rust_2021-%23!%5Bno__std%5D_%2B_alloc-orange?logo=rust&logoColor=white)](firered/Cargo.toml)
[![8 Targets](https://img.shields.io/badge/Targets-Web_%C2%B7_Desktop_%C2%B7_Mobile_%C2%B7_GBA-2ea44f)](#八端支持矩阵)
[![GBA Bare-Metal](https://img.shields.io/badge/GBA_ROM-31.98_MiB_%C2%B7_30--60_FPS-5b3df5)](firered/docs/GBA_HARDWARE_FEASIBILITY.md)
[![Save Interop](https://img.shields.io/badge/Save-128_KiB_.sav_Interop-007ec6)](#128-kib-sav-跨端与原版卡带双向互通)

<br>

<img src="firered/docs/images/hero-showcase.png" width="900" alt="open-pokefirered 实机渲染画面：喷火龙标题画面、华蓝市大地图、道馆对战与六只宝可梦队伍菜单">

**8 个运行目标 · 299 条端到端情境用例 · 5,376+ 条单测 · 3,992 个场地与事件点位 · 51 个主线及二周目里程碑**

</div>

---

## 为什么是 `open-pokefirered`？

多数经典掌机项目往往只能二选一：**要么套一层模拟器跑原版 ROM**（难以在现代端深度扩展与工具化），**要么用高内存现代引擎重做一套“像火红的游戏”**（从此告别原版硬件帧序、随机数一致性与真实 GBA 卡带运行能力）。

`open-pokefirered` 选择了一条更硬核的路线——以美版 **Pokémon FireRed (BPRE v1.0)** 为基准，把整套场地、剧情、战斗、菜单、Sappy/`m4a` 音频混音与存档系统写进**同一套确定性 `#![no_std] + alloc` Rust 核心**：

- **向上铺满现代七端**：同一份提交编译为 **WebAssembly 网页端**、**Linux / Windows / macOS 桌面端**，以及 **Android / iOS / HarmonyOS 原生触控移动端**。
- **向下塞回 GBA 物理红线**：同一套游戏逻辑无需删减玩法，即可直接编译进 **`31.98 MiB` 裸机 GBA 卡带 ROM**，在 **`16.78 MHz` ARM7TDMI、`256 KiB` EWRAM、`32 KiB` IWRAM** 限制下跑满真机硬件 PPU、DMA 音频与 Flash 存档。
- **每一帧都讲证据**：严格对齐原作 `CB1/CB2` 帧阶段、提前返回、输入锁快照与确定性 LCG 随机数调用顺序；每一次“一致”，都由自动化实玩轨迹、逐帧画面和原版 `.sav` 互读回归兜底。

> **当前保真度状态**：关都主线、八座道馆、四天王与冠军、七之岛支线及二周目强化联盟均可完整游玩，299 条情境用例全部通过。项目仍在持续校准部分招式特效与极端硬件边界——已完成范围与已知差异见[保真度审计](firered/docs/FIDELITY_AUDIT.md)。

---

## 一套核心，横跨现代七端与 GBA 裸机

平台壳只负责**窗口/画布、输入采样、音频输出和持久化介质**，绝不在不同平台维护第二套玩法或分支规则。

### 八端支持矩阵

| 目标平台 | 宿主壳与图形 / 音频后端 | 默认操控 | 存档介质（均互通 `128 KiB .sav`） | 获取与构建入口 |
| --- | --- | --- | --- | --- |
| **Web (Browser)** | `firered-web` · `wasm32-unknown-unknown` · Canvas/WebGL + WebAudio | 键盘（可选编译点击寻路） | `localStorage` + 页面一键导入/导出 `.sav` | [在线即玩](https://liuyanghejerry.github.io/open-pokefirered/) · `firered-web.zip` |
| **Linux (`x86_64`)** | `firered-app` · `dotzuki-app` (`winit` + `wgpu`，可选 `cpal` 音频) | 键盘 | `save.json` + CLI `--import-sav` / `--export-sav` | `firered-linux-x64.tar.gz` · `cargo run` |
| **Windows (`x64` MSVC)** | `firered-app.exe` · `dotzuki-app` (`winit` + `wgpu` + 原生音频) | 键盘 | `save.json` + CLI `--import-sav` / `--export-sav` | `firered-windows-x64.zip` · [发布说明](firered/docs/RELEASE.md) |
| **macOS (`Apple Silicon`)** | `FireRed.app` (`arm64`) · `dotzuki-app` (`winit` + Metal + 原生音频) | 键盘 | `save.json` + CLI `--import-sav` / `--export-sav` | `firered-macos-arm64.zip` · [发布说明](firered/docs/RELEASE.md) |
| **Android (`arm64-v8a`, `x86_64`)** | Kotlin + C++17 JNI → `firered-mobile` C ABI | 自适应虚拟掌机按键 + 可选震动 | 应用私有存档（兼容 128 KiB `.sav` 模型） | `firered-android-debug.apk` · [移动构建](firered/mobile/README.md) |
| **iOS (`arm64` 真机与模拟器)** | Swift / UIKit (`iOS 15+`) → `firered-mobile` 静态库 | `DTZTouchOverlay` 原生多点触控手柄 | `Application Support` | `FireRed.xcodeproj` · [移动构建](firered/mobile/README.md) |
| **HarmonyOS (`arm64`)** | ArkTS / ArkUI Canvas (`5.1 / API 18+`) + C++17 N-API → `firered-mobile` | 自适应虚拟掌机按键 + 可选震动 | 应用沙箱存储 | `firered-harmonyos-arm64-unsigned.hap` · [移动构建](firered/docs/mobile-build.md) |
| **GBA 裸机 (`thumbv4t`)** | `firered-gba` · 硬件 `Mode 0` PPU + `Mode 3` `DMA3` · DirectSound FIFO + PSG | GBA 实体按键 | 卡带 `128 KiB FLASH1M_V103` (`0x0E00_0000`) | `firered-gba.gba` · [GBA 真机文档](firered/docs/GBA_HARDWARE_FEASIBILITY.md) |

七个现代平台的安装包由 GitHub Actions 的 [Release 工作流](.github/workflows/release.yml)从同一提交自动打包并生成 `SHA256SUMS`，签名状态与单平台构建脚本见[发布说明](firered/docs/RELEASE.md)。

### GBA 裸机实测硬指标（非模拟器套壳）

`firered-gba` 直接编译为 `thumbv4t-none-eabi` 裸机卡带镜像，可在精确周期模拟器 **`mGBA`** 或 **32 MiB Flash 烧录卡 / 实机**上运行。所有预算均经 `readelf -S` 与硬件级联计时器 `Timer 2 + Timer 3` 实测门禁验证：

| 硬件维度 | GBA 物理上限 | `firered-gba` 出货版实测 | 核心技术手段 |
| --- | ---: | --- | --- |
| **卡带 ROM** | `32.00 MiB` | **`31.98 MiB`**（余量 `16,960 B`） | 编译期静态表 + 4bpp/8bpp 原生打包贴图 + Sappy MIDI 序列轨（零离线 WAV 膨胀） |
| **片外 EWRAM** | `256.00 KiB` | 静态 **`4.86 KiB`**，全程最低空闲堆 **`10,336 B`**（**`0` OOM**） | 冷启动底部常驻单一 `150 KiB` `SHARED_MODE3_FB`，分时复用为帧缓冲、OAM 暂存与 Flash 扇区窗 |
| **零等待 IWRAM** | `32.00 KiB` | `.iwram` 32-bit ARM 热核 **`10.48 KiB`**，峰值栈 **`21.06 KiB`** | 零等待 32-bit ARM `.iwram` 承载 SWAR 并行混音、光栅重映射与关中断 JEDEC Flash 扇区擦写 |
| **显示管线 (VRAM)** | `96.00 KiB` | **`30.2 ~ 59.8 FPS`**（163/163 运行窗口全部 `>= 30.2 FPS`） | 标题、开场 `Scene2/3`、大世界、回忆录与单打对战走 **`Mode 0` 硬件 PPU**；过场导引走 `Mode 3` 脏扫描线 `DMA3` + `REG_BLDY` 硬件渐变 |
| **音频硬件** | DirectSound + PSG | **`13,379 Hz`** `Timer 0 + DMA1` 环形缓冲，**`0 B/帧`** 堆分配 | `.iwram` `2×i16` SWAR 并行混音 + 硬件 `SOUND1..4` 四路 CGB PSG 寄存器直驱 |

完整 13 阶段帧率采样表与内存剖析见 [GBA 真机架构、硬件预算与实测帧率说明](firered/docs/GBA_HARDWARE_FEASIBILITY.md)。

### 原生三端移动触控宿主

Android、iOS 与 HarmonyOS 并非套壳网页，而是通过超薄 `firered-mobile` C ABI 直接驱动同一套 Rust 核心：

- **掌机级触控反馈**：支持亚帧短按捕获（短于 1 帧的轻点不会漏键）、多指独立所有权、切后台/弹窗自动释放输入锁。
- **可定制布局**：内置齿轮面板支持持久化调整按键尺寸、透明度、位置、镜像/浮动十字键与可选触觉震动，适配刘海屏安全区与双向横屏。

### `128 KiB .sav` 跨端与原版卡带双向互通

```text
Web 浏览器 (导入/导出 .sav)  ◀──▶  Desktop (save.json / --import-sav / --export-sav)
           ▲                                           ▲
           ▼                                           ▼
  原版火红 BPRE v1.0 ROM     ◀──▶     GBA 裸机卡带 / mGBA (FLASH1M_V103 128 KiB)
```

早上在电脑或手机推进道馆，中午导出标准 **`128 KiB` GBA `.sav`** 拷进烧录卡或 `mGBA`，晚上再导回网页端继续刷七之岛——角色、队伍 `80 B` 原生 `BoxPokemon`、电脑箱子、图鉴、背包与事件旗标无缝衔接，且每次提交均由 CI 中的 `gba_sav_interop_regression.py` 与原版 BPRE 交叉读写验证。

---

## 从真新镇到二周目：完整可玩的关都与七之岛

这里不是一张只能走动的空地图，而是一整段可从头通关的冒险：

- **主线与殿堂**：真新镇出发、八座关都道馆、火箭队基地、西尔佛公司、石英高原四天王、冠军决战与名人堂；
- **七之岛与二周目**：一之岛至七之岛完整剧情、红蓝宝石网络机器修复、二周目强化联盟与通关后野生遭遇；
- **完整战斗与养成**：野生遭遇、单打与双打、特性与携带道具、捕捉、升级学招、进化、培育屋、全国图鉴与电脑存储系统；
- **经典设施与通信**：友好商店、玉虹游戏角、浅红狩猎区、训练家之塔、教学招式，以及本地多实例联机交换/对战与神秘礼物活动剧情。

想要一条带存档检查点的可复现路线？从[关都与七之岛游玩用例集](firered/docs/playthrough-cases/README.md)开始。

---

## 60 秒跑起来

### 1. 网页版：零安装即玩

直接打开 **<https://liuyanghejerry.github.io/open-pokefirered/>**。

首次点击或按键后解锁浏览器音频；存档自动写入本地 `localStorage`，顶部工具栏支持随时导入/导出 `128 KiB .sav`。无需后端、无需账号，也不会上传任何个人数据。

### 2. 桌面版：从源码构建（Linux / macOS / Windows）

仓库不直接分发受版权保护的官方提取素材；首次从源码编译前，一条命令即可从固定版本的社区反编译仓库 [`pret/pokefirered`](https://github.com/pret/pokefirered) 在本机生成所需衍生资源（需要 Rust 工具链与带 `Pillow` 的 Python 3，根目录 [`rust-toolchain.toml`](rust-toolchain.toml) 已固定 CI 使用的 `1.99.0`）：

```bash
git clone https://github.com/liuyanghejerry/open-pokefirered.git
cd open-pokefirered
python3 -m pip install Pillow
python3 -B firered/scripts/sync_assets.py --clone --missing-only

# 启动游戏（默认静音/不占用音频设备）
cargo run --locked --manifest-path firered/Cargo.toml -p firered-app

# 启用原生音频输出（Linux 需安装 pkg-config、libasound2-dev、libudev-dev）
cargo run --locked --manifest-path firered/Cargo.toml -p firered-app --features audio
```

> 已有本地 `pret/pokefirered` 目录时，可传入 `--ref /path/to/pokefirered` 或设置环境变量 `POKEFIRERED_DIR`。桌面存档默认保存在当前目录 `save.json`，也可通过 `--import-sav` / `--export-sav` 与 `128 KiB` GBA `.sav` 互转。

### 3. 原生移动端：Android / iOS / HarmonyOS

先完成上一步 `sync_assets.py` 资源同步，再按目标平台构建（SDK 环境配置见[移动构建文档](firered/docs/mobile-build.md)与[移动宿主说明](firered/mobile/README.md)）：

```bash
# Android APK (arm64-v8a + x86_64)
cd firered && scripts/build-android-app.sh arm64-v8a x86_64

# HarmonyOS HAP (HarmonyOS 5.1 / API 18+)
cd firered && scripts/build-harmony-app.sh

# iOS (在配备 Xcode 的 macOS 上执行)
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
open firered/mobile/ios/FireRed.xcodeproj
```

### 4. 本地 Web 预览与 FireRed Studio

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version "=0.2.114" --locked
make -C firered/crates/firered-web serve
```

浏览器打开 **<http://127.0.0.1:8080>** 即可试玩本地 WASM 构建，打开 **<http://127.0.0.1:8080/studio/>** 进入编辑器（仅启动本机服务，不会触发远端部署）。

### 5. GBA 裸机卡带 ROM

```bash
./firered/crates/firered-gba/build.sh release
```

输出产物位于 `firered/crates/firered-gba/target/thumbv4t-none-eabi/release/firered-gba.gba`（`<= 32.00 MiB`），可直接拖入 `mGBA` 或刷入兼容 32 MiB Flash 存档（`FLASH1M_V103`）的 GBA 烧录卡。端到端双进程建档自检命令见 [GBA 真机文档](firered/docs/GBA_HARDWARE_FEASIBILITY.md#5-构建裸机验证与性能基准命令)。

### 默认键盘键位

| GBA 按键 | 键盘映射 |
| --- | --- |
| 十字键（移动 / 选择） | 方向键 或 `WASD` |
| `A`（确认 / 对话 / 调查） | `Z` |
| `B`（取消 / 返回 / 奔跑） | `X` |
| `START`（主菜单） | `Space` / `Enter` |
| `SELECT`（快捷道具 / 排序） | 右 `Shift` / `Backspace` |
| `L` / `R`（图鉴与箱子翻页） | `Q` / `E` |

传统方向键与 `A/B` 为全平台默认操作方式；点击自动寻路（`click-navigation`）保持默认关闭，仅作为显式开启的可选编译特性。

---

## FireRed Studio：同源创作工作台

仓库内置基于浏览器的 **FireRed Studio**，让你直接可视化浏览与编辑**地图图块、碰撞层级、洞穴岩台语义地形、NPC 与传送点、宝可梦种族与成长、招式、训练家队伍、道具、野生遭遇及事件脚本对话**，并一键使用同一套 Rust 游戏核心热构建内嵌试玩：

<p align="center">
  <img src="firered/docs/images/studio-play.png" width="900" alt="FireRed Studio 真新镇地图编辑与内嵌火红实时试玩">
</p>

- **所见即同源**：编辑器预览、草稿撤销/重做、结构化校验与内嵌试玩共享同一套数据模型，不维护脱节的“编辑器专用假规则”。
- **本机安全隔离**：所有修改与构建均在本地工作树完成，支持单记录草稿恢复与跨表引用校验。详见 [Web 与 Studio 说明](firered/crates/firered-web/README.md) 及 [Studio 架构文档](firered/docs/firered-studio.md)。

---

## 模块架构

```text
  Desktop (dotzuki-app)   Web (WASM/Canvas)   Mobile (Android/iOS/HarmonyOS)   GBA Bare-Metal (agb)
            │                     │                         │                           │
            └─────────────────────┴────────────┬────────────┴───────────────────────────┘
                                               ▼
                              firered-app  (#![no_std] + alloc)
                     CB1/CB2 帧阶段 · 场地与事件 · 单双打引擎 · 菜单 · 混音调度
                                               │
                                               ▼
                              firered-data (#![no_std] + alloc)
                     物种/招式/地图静态表 · 脚本与文本解释 · Sappy 音色 · 128 KiB .sav
```

| 目录 | 职责边界 |
| --- | --- |
| [`firered/crates/firered-data`](firered/crates/firered-data) | `#![no_std]` 数据模型、确定性规则、地图与剧情资源解码、Sappy/`m4a` 序列与 `128 KiB` `.sav` 编解码（不反向依赖 `app`） |
| [`firered/crates/firered-app`](firered/crates/firered-app) | `#![no_std]` 全平台共享状态机：启动链、场地导航、事件脚本、战斗、UI 及 GBA `Mode 0`/`Mode 3` 视图 |
| [`firered/crates/firered-web`](firered/crates/firered-web) | WebAssembly 绑定、Canvas 渲染、WebAudio 输出、`localStorage` 与 `.sav` 导入导出壳层 |
| [`firered/crates/firered-mobile`](firered/crates/firered-mobile) | Android JNI、iOS UIKit、HarmonyOS N-API 共用的移动端 C ABI |
| [`firered/crates/firered-gba`](firered/crates/firered-gba) | `thumbv4t-none-eabi` 裸机入口、硬件 PPU/DMA 提交、`.iwram` SWAR 音频驱动与 `FLASH1M_V103` 存档驱动 |
| [`firered/scripts`](firered/scripts) · [`firered/tools`](firered/tools) | `sync_assets.py` 资源提取、FireRed Studio 后端、架构守卫、BDD 回归与 `mGBA` 差分对照工具 |

详细模块边界、状态所有权与帧序约束见[模块设计](firered/docs/ARCHITECTURE.md)。

---

## 用分层回归守住每一帧

“能编译、能进标题画面”只是起点。每次提交在 CI 中都要穿过四道自动化防线：

- **架构与覆盖率门禁**：校验模块依赖方向、包体预算与资源完整性（`check_architecture.py`）；
- **5,376+ 条 Rust 核心与移动端测试**：覆盖 `firered-data`、`firered-app`、`firered-mobile` 与原生触控手柄状态机；
- **299 条端到端情境用例 & 3,992 个点位核查 & 51 个通关里程碑**：覆盖关都、七之岛、特殊活动、支线设施与本地多实例通信；
- **真实浏览器 WASM E2E 与 `128 KiB .sav` 原作互读回归**：无头 Chromium 实跑 Web 构建，并校验 `.sav` 在本引擎与 GBA 存档格式间的无损往返。

```bash
# 1. 零编译秒级检查模块边界与架构约束
python3 firered/tools/check_architecture.py

# 2. 运行核心 Rust 单元测试
cargo test --locked --manifest-path firered/Cargo.toml -p firered-data --lib
cargo test --locked --manifest-path firered/Cargo.toml -p firered-app --lib

# 3. 运行 BDD 情境验收套件
python3 -B firered/scripts/bdd.py
```

完整测试矩阵、可选的原版 ROM / `mGBA` 逐帧差分验证说明见[实玩与回归导航](firered/docs/TEST_REGRESSION.md)。

---

## 文档导航

- **架构与代码导航**：[模块设计](firered/docs/ARCHITECTURE.md) · [场地与剧情模块](firered/docs/GAME_MODULES.md) · [战斗模块](firered/docs/battle-modules.md)
- **多端构建与发布**：[七平台 Release 说明](firered/docs/RELEASE.md) · [GBA 裸机架构与实测帧率](firered/docs/GBA_HARDWARE_FEASIBILITY.md) · [原生移动宿主](firered/mobile/README.md) · [移动端环境配置](firered/docs/mobile-build.md)
- **Web 与内容创作**：[Web 预览与部署](firered/crates/firered-web/README.md) · [FireRed Studio 工作台](firered/docs/firered-studio.md)
- **质量与保真度**：[保真度审计](firered/docs/FIDELITY_AUDIT.md) · [测试与回归总览](firered/docs/TEST_REGRESSION.md) · [关都与七之岛游玩用例](firered/docs/playthrough-cases/README.md)
- **社区与安全**：[贡献指南](CONTRIBUTING.md) · [行为准则](CODE_OF_CONDUCT.md) · [安全策略](SECURITY.md)

---

## 一起把它变得更好

无论你想修复一处原作脚本差异、校准一帧招式动画、优化 GBA `.iwram` 热点，还是改善某个移动端的触控体验，都非常欢迎参与：

1. 在 [Issues](https://github.com/liuyanghejerry/open-pokefirered/issues) 中挑选问题，或按模板提交你发现的运行 Bug / 原作保真度差异（Parity Discrepancy）。
2. 动手前先读[贡献指南](CONTRIBUTING.md)与[模块设计](firered/docs/ARCHITECTURE.md)，定位现有职责模块，避免在平台壳或兼容入口里堆叠重复逻辑。
3. 附上对应单元测试、BDD 用例或实玩验证结果，发起 [Pull Request](https://github.com/liuyanghejerry/open-pokefirered/pulls)。

**哪怕是一份能稳定复现差异的 `.sav` 存档、一段对比录像或一条清晰的复现步骤，都是极具价值的贡献。**

---

## 许可证与版权声明

本项目原创 Rust 源代码、构建与提取脚本、Studio 工具及原创技术文档采用 **GNU General Public License v3.0 or later ([GPL-3.0-or-later](LICENSE))** 开源授权：允许自由学习、修改与再分发，但任何修改后的衍生作品也必须以相同许可证保持开源，不得闭源商用。

- **第三方开源署名**：共享基础宿主引擎 [dotzuki](https://github.com/liuyanghejerry/dotzuki) 采用 Apache-2.0（与 GPL-3.0-or-later 兼容）；资源同步管线致敬并依赖社区反编译项目 [pret/pokefirered](https://github.com/pret/pokefirered)。完整署名见 [NOTICE](NOTICE)。
- **商业游戏 IP 明确排除**：`GPL-3.0-or-later` 许可证**仅覆盖本项目原创代码与原创文档**，不涵盖、亦不授予任何由 Nintendo、GAME FREAK、Creatures Inc. 或 The Pokémon Company 持有的商标、角色与宝可梦名称、音乐旋律、音效、原作文本、剧本、精灵图、地图图块或衍生游戏数据权利。
- **官方资源本地生成**：本仓库不在 Git 历史中托管官方提取美术与音频资产；源码构建通过 [`firered/scripts/sync_assets.py`](firered/scripts/sync_assets.py) 从本地固定版本 `pret/pokefirered`（commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`）按需生成，原版差分审计工具则需用户自行提供合法取得的 BPRE v1.0 ROM。

---

<div align="center">

**如果这个项目让你想起了第一次走出真新镇草丛的瞬间，欢迎点亮 Star，也欢迎一起写下下一帧代码。**

[立即在线试玩](https://liuyanghejerry.github.io/open-pokefirered/) · [报告差异或问题](https://github.com/liuyanghejerry/open-pokefirered/issues) · [查看 GitHub Actions CI](https://github.com/liuyanghejerry/open-pokefirered/actions)

</div>

<sub>

本项目为非官方技术研究与开源引擎复刻项目，与 Nintendo、GAME FREAK、Creatures Inc. 或 The Pokémon Company 无任何关联，亦未获得其赞助或背书。Pokémon、宝可梦及相关角色与素材权利均归各自权利人所有。请遵守所在地区法律法规，并仅使用你合法取得的原作卡带/ROM 与参考资料。

</sub>
