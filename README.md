<div align="center">

# open-pokefirered

### 用 Rust，重燃关都之旅。

**一款可玩、可改、可验证的《宝可梦 火红》开源复刻。**<br>
从真新镇到七之岛，从浏览器到 GBA 裸机——共用同一套游戏核心。

[**立即在线试玩**](https://liuyanghejerry.github.io/open-pokefirered/) ·
[**下载发布版本**](https://github.com/liuyanghejerry/open-pokefirered/releases) ·
[**浏览项目文档**](#文档导航) ·
[**参与贡献**](#一起把它变得更好)

[![CI](https://github.com/liuyanghejerry/open-pokefirered/actions/workflows/ci.yml/badge.svg)](https://github.com/liuyanghejerry/open-pokefirered/actions/workflows/ci.yml)
[![License: GPL v3+](https://img.shields.io/badge/License-GPLv3%2B-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white)](firered/Cargo.toml)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-browser-654ff0?logo=webassembly&logoColor=white)](firered/crates/firered-web/README.md)
[![Platforms](https://img.shields.io/badge/release-7%20platforms-2ea44f)](firered/docs/RELEASE.md)
[![GBA](https://img.shields.io/badge/GBA-bare--metal-5b3df5)](firered/docs/GBA_HARDWARE_FEASIBILITY.md)

<img src="firered/assets/map-previews/MAPSEC_VIRIDIAN_FOREST.png" width="720" alt="常青森林的 240×160 像素画面">

**299 条情境用例 · 3,992 个场地与事件点位 · 51 个主线及二周目里程碑**

</div>

---

## 不只是“看起来像”

open-pokefirered 以美版 **BPRE v1.0** 为参照，用 Rust 重建《宝可梦 火红》的场地、剧情、战斗、菜单、音频与存档系统。

我们追求的不只是熟悉的画面，还包括熟悉的节奏：原作帧阶段、输入锁、任务调度、随机数调用顺序，以及 **128 KiB GBA `.sav`** 的双向互通。每一次“完全一致”，都应能拿出实玩、状态或逐帧对照作为证据。

> **当前状态**：主线、七之岛与通关后内容均可游玩，299 条情境用例已全部通过。项目仍在持续校准原作细节；“能够通关”不等于所有招式动画和设备差异都已完成逐像素认证。具体边界见[保真度审计](firered/docs/FIDELITY_AUDIT.md)。

## 一段旅程，横跨现代平台与 GBA

- **七个发布平台**：Linux、Windows、macOS、Web、Android、iOS、HarmonyOS，由同一份提交构建。
- **真正的 GBA 裸机版本**：`no_std` Rust、硬件 PPU、DirectSound/PSG 与 Flash 存档，可在 mGBA 或兼容烧录卡上运行。
- **一套共享规则**：平台壳只负责窗口、输入、音频和存储，不在不同平台复制另一套玩法。
- **原作存档互通**：支持 JSON 与 128 KiB `.sav` 导入导出，并与原版火红及 GBA Flash 存档保持互操作。
- **无需手动放置 ROM**：常规游戏资源已编译进产物；只有部分原作对照与审计工具需要另行提供合法取得的 ROM。

下载与签名注意事项见[发布说明](firered/docs/RELEASE.md)；GBA 构建与硬件预算见[真机运行文档](firered/docs/GBA_HARDWARE_FEASIBILITY.md)。

## 从第一只伙伴，到通关后的世界

这里不是一张只能走动的地图，而是一整段冒险：

- 关都主线、八座道馆、四天王、冠军与名人堂；
- 七之岛剧情、红蓝宝石、强化联盟与通关后遭遇；
- 野生遭遇、单打与双打、捕捉、进化、培育、图鉴和电脑存储；
- 背包、商店、游戏角、狩猎区、训练家之塔与支线设施；
- 本地多实例通信、活动剧情，以及原作 `.sav` 的实机双向互读。

想要一条可复现的冒险路线？从[关都与七之岛游玩用例](firered/docs/playthrough-cases/README.md)开始。

## 60 秒跑起来

### 网页版：零安装

直接打开 **<https://liuyanghejerry.github.io/open-pokefirered/>**。

首次点击或按键后启用音频；进度保存在浏览器 `localStorage` 中。无需后端，也无需注册。

### 桌面版：从源码运行

需要 Rust 工具链与 Python 3（含 Pillow）；CI 当前使用 Rust `1.99.0`。首次构建前，请先从社区 `pret/pokefirered` checkout 生成官方衍生资源：

```bash
git clone https://github.com/liuyanghejerry/open-pokefirered.git
cd open-pokefirered
python3 -m pip install Pillow
python3 -B firered/scripts/sync_assets.py --clone --missing-only
cd firered
cargo run --locked -p firered-app
```

已有本地 `pret/pokefirered` checkout 时，可改用 `--ref /path/to/pokefirered` 或设置环境变量 `POKEFIRERED_DIR`。查看仍需 ROM 或待迁入自动提取管的剩余资源，可运行：

```bash
python3 -B firered/scripts/sync_assets.py --print-gaps
```

默认构建不启用音频设备。需要原生音频时：

```bash
cargo run --locked -p firered-app --features audio
```

Linux 音频构建还需要 `pkg-config`、ALSA 与 udev 开发文件；Ubuntu 可安装 `libasound2-dev`、`libudev-dev` 和 `pkg-config`。原生存档默认写入当前工作目录的 `save.json`。

### 本地 Web 开发

先安装 WebAssembly 目标及与锁文件匹配的 `wasm-bindgen-cli`，再从仓库根目录启动：

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version "=0.2.114" --locked
make -C firered/crates/firered-web serve
```

打开 **<http://127.0.0.1:8080>**。该命令只启动本地预览，不会发布正式网页。

### GBA 裸机版本

```bash
./firered/crates/firered-gba/build.sh release
```

产物位于 `firered/crates/firered-gba/target/thumbv4t-none-eabi/release/firered-gba.gba`。构建需要脚本指定的 nightly 工具链、`agb-gbafix` 和已缓存的 Rust 依赖；运行自检还需要 mGBA。完整命令见[GBA 文档](firered/docs/GBA_HARDWARE_FEASIBILITY.md#5-构建裸机验证与性能基准命令)。

## 键位

| 操作 | 键盘 |
| --- | --- |
| 移动 / 方向 | 方向键或 `WASD` |
| A：确认 / 交互 | `Z` |
| B：取消 / 返回 | `X` |
| START | `Space` / `Enter` |
| SELECT | 右 `Shift` / `Backspace` |
| L / R | `Q` / `E` |

传统方向键与 A/B 是默认操作方式；点击导航是显式启用的可选编译功能。

## 不只能玩，也能创作

仓库还包含 **FireRed Studio**：可以浏览和编辑地图、NPC、出口、宝可梦、招式、训练家、道具、遭遇与剧情参数，并通过同一套游戏规则构建本地火红试玩。

<p align="center">
  <img src="firered/docs/images/studio-play.png" width="900" alt="FireRed Studio 中的本地游戏试玩">
</p>

启动本地 Web 服务后，访问 **<http://127.0.0.1:8080/studio/>**。编辑与试玩都在本机进行，不会自动修改远端站点。详见 [Web 与 Studio 使用说明](firered/crates/firered-web/README.md)。

## 代码如何组织

```text
平台壳：Desktop / Web / Mobile / GBA
                  │
                  ▼
        firered-app：共享游戏流程
        场地 · 剧情 · 战斗 · 菜单 · 存档
                  │
                  ▼
       firered-data：模型、规则与原作资源
```

| 位置 | 职责 |
| --- | --- |
| `firered/crates/firered-data` | 宝可梦与存档模型、地图及剧情资源、确定性规则、原作数据解释 |
| `firered/crates/firered-app` | 所有平台共享的游戏状态、场景调度、战斗、UI 与音频混音 |
| `firered/crates/firered-web` | WebAssembly、Canvas、浏览器输入音频与 `localStorage` |
| `firered/crates/firered-mobile` | Android、iOS、HarmonyOS 共用的移动端 C ABI |
| `firered/crates/firered-gba` | GBA 裸机入口、硬件显示、声音与 Flash 存档驱动 |
| `firered/scripts`、`firered/tools` | 构建、提取、回归、对照与开发工具 |

详细边界与状态所有权见[模块设计](firered/docs/ARCHITECTURE.md)。

## 用回归守住每一帧

“能运行”只是起点。项目持续用多层验证防止复刻语义退化：

- **299 条情境用例**：覆盖关都、七岛、活动、单机分支与本地多实例通信；
- **3,992 个点位核查**：逐项检查地图连接、出入口、对象、坐标触发与背景交互；
- **51 个里程碑**：串起从新游戏到名人堂，再到二周目强化联盟的完整路线；
- **自动化测试**：Rust 单元测试、BDD 验收、真实 WebAssembly 浏览器回归与 GBA `.sav` 互读均进入 CI；
- **原作对照**：使用实玩状态、逐帧画面、任务与声音轨迹检查差异，而不是只看最终截图。

```bash
# 无需 ROM 或 Rust 构建的架构检查
python3 firered/tools/check_architecture.py

# 核心 Rust 测试
cargo test --locked --manifest-path firered/Cargo.toml -p firered-data --lib
cargo test --locked --manifest-path firered/Cargo.toml -p firered-app --lib

# BDD 验收
python3 -B firered/scripts/bdd.py
```

完整回归范围、ROM 对照要求与输出目录约定见[测试导航](firered/docs/TEST_REGRESSION.md)。

## 文档导航

- [模块设计](firered/docs/ARCHITECTURE.md)：crate 边界、状态归属与帧顺序
- [场地与流程](firered/docs/GAME_MODULES.md) · [战斗模块](firered/docs/battle-modules.md)
- [保真度审计](firered/docs/FIDELITY_AUDIT.md)：已完成范围与仍存差异
- [实玩与回归](firered/docs/TEST_REGRESSION.md)：测试入口和验证方法
- [发布说明](firered/docs/RELEASE.md)：七个平台的产物、签名与手动构建
- [Web 使用说明](firered/crates/firered-web/README.md)：本地预览、Studio 与部署
- [GBA 真机文档](firered/docs/GBA_HARDWARE_FEASIBILITY.md)：硬件预算、构建与性能验证

## 一起把它变得更好

欢迎修复一个剧情分支、校准一帧动画、补充一条回归，或改善某个平台的体验：

1. 在 [Issues](https://github.com/liuyanghejerry/open-pokefirered/issues) 找到问题，或描述你发现的差异。
2. 修改前阅读[贡献指南](CONTRIBUTING.md)、[行为准则](CODE_OF_CONDUCT.md)与[模块设计](firered/docs/ARCHITECTURE.md)，找到现有功能所有者。
3. 用受影响功能的实玩或自动化回归证明行为，再提交 [Pull Request](https://github.com/liuyanghejerry/open-pokefirered/pulls)。

**最小贡献也很珍贵：一个可复现的存档、一段差异录像、一条准确的测试步骤，都能让这段旅程更接近原作。**

## 许可证与版权声明

本项目原创源代码、构建脚本、工具及原创文档采用 **GNU General Public License v3.0 or later ([GPL-3.0-or-later](LICENSE))** 授权：允许学习、修改与再分发，但任何修改后的衍生作品也必须以兼容协议开源，不能闭源商用。

- **依赖协议**：共享引擎 [dotzuki](https://github.com/liuyanghejerry/dotzuki) 采用 Apache-2.0（与 GPL-3.0-or-later 兼容）。详细第三方署名见 [NOTICE](NOTICE)。
- **商业 IP 排除**：GPL-3.0-or-later 许可证**仅适用于本项目原创代码与文档**，不涵盖且不授予任何 Nintendo、GAME FREAK、Creatures Inc. 或 The Pokémon Company 拥有的商标、角色名称、音乐、音效、文本、剧本、精灵图、图块或衍生游戏数据权利。
- **官方资源迁移**：我们正在将官方衍生资源切换为通过本地 [pret/pokefirered](https://github.com/pret/pokefirered) checkout 按需生成（固定 commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`），并逐步移除仓库中托管的官方提取资产。

---

<div align="center">

**如果这个项目让你想起了第一次走出真新镇的心情，欢迎点亮 Star，也欢迎亲手写下下一行代码。**

[在线试玩](https://liuyanghejerry.github.io/open-pokefirered/) · [报告问题](https://github.com/liuyanghejerry/open-pokefirered/issues) · [查看 CI](https://github.com/liuyanghejerry/open-pokefirered/actions)

</div>

<sub>

本项目为非官方粉丝复刻与技术研究项目，与 Nintendo、GAME FREAK、Creatures Inc. 或 The Pokémon Company 无关联，亦未获得其认可。Pokémon、宝可梦及原作相关素材与名称的权利归各自权利人所有。请遵守所在地区的法律法规，并仅使用你合法取得的原作 ROM 与参考资料。

</sub>
