# M999 — 撞墙踏步的腿：ROM↔端口逐帧 oracle 场景 `field_bump`

日期：2026-09-27。M998 刚把"撞墙踏步的腿跨 beat 携带"落进端口（`WALK_IN_PLACE_SLOW`
的 32 帧 beat `[步 ×16][still ×16]`、连续 beat 交替腿、`SetStepAnimHandleAlternation`
的 `animPos = {1,3,0,2}` 映射），但**只有单测**撑着 —— 全量 71 个 oracle 场景里没有
一帧画着连续两个撞墙 beat，M998 §5 把这条列成遗留。这一片加一张 73 帧的逐帧场景
（`field_bump`），把它钉成像素门控：**两侧逐帧 0 px**。

## 1. 场景设计

### 1.1 取景：卧室 (6,7) 顶着 NES 那个 sign 格

画面就是 M998 量过的那一处：`bedroom.ss1` —— 玩家在地图 **(6,7)** 朝**南**，
北面 (6,5) 是 NES 的 sign 格（`data/maps/PalletTown_PlayersHouse_2F/map.json`
的 bg_event，metatile 是墙），中间 (6,6) 空着。ROM 的实测编排（探针
`/tmp/m999/probe/bump_seq.lua`，日志 `bump_seq.log`）是：

| 状态帧 | 动作 | 画出的帧 | 腿 |
|---|---|---|---|
| 1–8 | `WALK_IN_PLACE_FAST_UP`（转向 beat） | `img 6 ×4` → `img 1 ×4` | **B** |
| 9–24 | `WALK_NORMAL_UP`（走一格 (6,7)→(6,6)） | `img 5 ×8` → `img 1 ×8` | **A** |
| 25–56 | `WALK_IN_PLACE_SLOW_UP` beat #1 | `img 6 ×16` → `img 1 ×16` | **B** |
| 57–88 | 同上 beat #2 | `img 5 ×16` → `img 1 ×16` | **A** |

（`img` 是 `sAnim_GoN` 的 `imageValue`：北向 `1 = still, 5 = 腿A步, 6 = 腿B步`，
M998 §1.2 的映射。）起点那条腿来自 savestate 本身：M998 §1.2d 量到玩家**站着**
时精灵仍停在 `Go` 动画的 still 索引 1 上，`SetStepAnimHandleAlternation` 把它映射
成 2 ⇒ 下一次移动（转向 beat）走 **B 腿** —— 这正是这一段要门控的东西，所以
savestate 直接用现成的 `bedroom.ss1`，**不新增 savestate**。

运维一点：本片改了 `visual_oracle.py`，所以共享 savestate 缓存 `/tmp/vo-states`
的指纹（M872）对不上 —— 任何用到它的脚本（`level_up` / `dex_registration` /
`field_move`）下次会自动整份重造（约 5 分钟）。这是既定行为，不是异常；本片的
两轮 oracle 各自在输出目录里造了一份自己的 `states/`。

### 1.2 窗口为什么是 73 帧（内容帧 1..76）

窗口要同时装下"上一条腿"和"下一条腿"：撞墙 beat #1 的 `[步×16][still×16]`（B 腿）
与 beat #2 的前 21 帧（**A 腿**的步相 15 帧 + still 的前 6 帧）。73 帧就是从内容帧
1 到 76 的那一段：

| 段 | 内容帧 | 装了 73 帧里的几帧 |
|---|---|---|
| 转向 beat（B 腿） | 0..7 | 1..7（7 帧：步相 3 + still 4） |
| 走一格（A 腿） | 8..23 | 9..23（15 帧：步相 7 + still 8） |
| 撞墙 beat #1（B 腿） | 24..55 | 25..55（31 帧：步相 15 + still 16） |
| 撞墙 beat #2（A 腿） | 56..87 | 57..76（20 帧：**步相 15 全在窗口里** + still 5） |

四个"缺口"（内容帧 0、8、24、56）是端口的按下帧 —— 见 1.3。窗口比 M996 的 40 帧长，
因为撞墙 beat 本身就是 32 帧、长两倍于走路 beat。

### 1.3 两侧驱动：ROM 按住、端口只能在交界帧上按

ROM 侧（`rom_field_bump_scene_lines`）：`load bedroom.ss1` → `wait 30` →
**`press UP`（按住不放）** → `wait 2` → 73 张 `shot`，其中三处插 `wait 1`。

端口侧（`rust_scenes` 的 `field_bump` 分支）：`m01_boot` → `warp` 到 (6,6)
（debug 的 `warp` 是地图加载，落地面朝南、`walk_parity` 收回 A 腿）→ 静置 →
**同向走一步 (6,6)→(6,7)**（花掉 A 腿、把窗口的转向 beat 交给 B 腿，与
`bedroom.ss1` 的索引 1 对齐）→ 再静置 → 窗口。

**端口不能按住**：debug server 的输入队列每消费一个按键，下一帧必然是"全松"
（`debug_srv.rs` 的 `debug_frame_input`：按下帧 → release 帧 → 下一个按键），
所以端口的 pad 只在**需要它的那几帧**上按下 —— 也就是动作的四个交界：转向 beat
的第一帧（内容帧 0）、起步那一帧（8）、两个撞墙 beat 的第一帧（24、56）。
中间松着的帧不影响：走一步与 beat 都是 held movement（`bump_frames` 没有 pad
也照走，`buttons_off`/`bump_locks` 把 pad 吞掉），只有交界那一帧要读它来起下一段。

于是窗口两侧都是 73 张、逐帧一一对应：端口的**按下帧不入 capture**（`drive()`
先跑按下帧、再跑 release 帧，capture 抓的是后者），ROM 侧在对应处补一个 `wait 1`
跳过同一帧 —— 和 M996 `field_grass` 里 `SCENE_GRASS_LEFT_SHOTS` 的
`press`/`release` + `wait 1` 是同一条规矩，只是这里有四个交界（一个在窗口前）。

### 1.4 相位：ROM 的屏幕晚一帧，端口当帧

按 M996 的规矩（以及本轮 `rom_align.py` 的复测）：ROM 在 VBlank 读键、**屏幕**
要到下一帧才显示动作的第一帧（实测：`press UP` 之后第 1 帧的屏幕与站姿逐像素
相同，第 2 帧才是 beat 的步相）；端口当帧读、当帧就画。所以：

* ROM 的 `press UP` + `wait 2`：第 1 个状态帧是按键读帧（屏幕仍是站姿）、第 2 个
  是转向 beat 的第一帧 —— 后者**就是端口的按下帧本身**，两边都不入窗口；
* `shot f{i}` = ROM 第 `i+3` 帧的屏幕 = 端口第 `i+1` 帧（`field_bump` 的
  capture 与 ROM 的 shot 因此同索引同内容）；
* 端口在交界帧的按下帧（内容帧 8、24、56）不入 capture，ROM 侧对应处 `wait 1`
  —— 落在 `shot f07`、`shot f22`、`shot f53` 之前（`rom_field_bump_scene_lines`
  是按端口的帧序算出来的，不是手写死的）。

腿的相位因此也对上：savestate 索引 1 ⇒ 转向 beat B 腿 ⇒ 走一格 A 腿 ⇒ beat #1
B 腿 ⇒ beat #2 A 腿；端口 `walk_parity` 的次序是"预窗口那一步 A ⇒ 转向 beat B ⇒
走一格 A ⇒ beat #1 B ⇒ beat #2 A"，逐帧一致。

### 1.5 两个静置：地图加载 + **走完一步之后的画面延迟**

* `SCENE_BUMP_SETTLE = 30`：端口 `warp` 之后的静置（与 ROM 的 `SCENE_BUMP_ROM_WAIT`
  各自独立）。**没有动画相位要凑**：卧室的两个 tileset（`Building` +
  `GenericBuilding1`）在原作里没有任何动画回调（`InitTilesetAnim_*` 只给
  General、CeladonCity、SilphCo、MtEmber、VermilionGym、CeladonGym 注册），
  实测 `bedroom.ss1` 载入时两个计数器（IWRAM `0x03000FAE` 主 / `0x03000FB2` 副）
  读出来都是 `0` 且 max 也是 `0`，之后一直不动 —— 这一点和 `field_grass` 的
  花丛相位完全不同（那张场景的花图每 16 帧一换，错一帧整场红）。
  实测：无输入时端口连抓 16 帧逐像素相同（没有任何自由走的钟）。
* `SCENE_BUMP_STEP_SETTLE = 40`：**走完 (6,6)→(6,7) 之后、窗口开始之前**的静置 ——
  就是"等那一步走完"，不是相位对齐，也**不是**什么渲染时序差。

  > **M1000 更正**：本片初稿把这里写成了"端口的画面比状态慢（小地图里相机还会
  > 以 1px/帧追十几帧，`px/py` 早已站定）"，那是对 `probe/port_drift.py` 那批帧的
  > **误读** —— 那些帧正是**走路本身**：`f00..f13` 的 `py` 在状态里也逐帧 1px 往上走
  > （98→112、`moving=true`，第 14 帧才 `moving=false`），画面与状态逐帧 1:1 同步
  > （每帧整体滚 1px、残余只有走路精灵的 56..176 px；走完即 0 px、0 平移）。
  > 2026-09-28 用端口自身的驱动复测：`py=98..112` 每帧 +1 且 `moving=true`，
  > 帧间最佳平移逐帧 `-1`、静止后 `0`，见 `docs/regression-m1000/notes.md`。
  > ROM 侧同样 1:1（`bump_seq` 实测：转向 beat 的 8 帧相机完全不动、走一步每帧跟
  > 1px）—— 两边一致，**没有缺口**。静置的用处只是"窗口必须在走步结束之后开始"。
  >
  > 剩下的实测事实（仍然成立）：同一条驱动、静置 40 或 55 帧再开窗口，73 张
  > capture **逐字节相同**（`probe/settle_check.py`）；无输入时连抓 16 帧逐像素
  > 相同（卧室的 tileset 没有动画钟）。

### 1.6 端口的"腿"是逐帧像素可辨的

腿错一条差 **46 px**（都在走路人自己那一格里）：实测 ROM 自己 beat #1 的步相
（`rom_field_bump_f25`，B 腿）与 beat #2 的步相（`f57`，A 腿）差 46 px；姿势相位
错开（步相 ↔ still）差 **158 px**。0.5% 的判决阈值是 192 px —— 46 px 的腿错在
判决里**完全看不见**，所以这张场景必须挂进 `SEQUENCE_EXACT_SCENES`（逐帧 0 px），
否则门控等于没有。

## 2. 逐帧结果表（73 帧）

判定：全部 **0 px**（`diff_pixels = 0`、`best_offset = [0, 0]`、`bbox = None`），
即两侧逐帧逐像素完全相同。窗口里装的是（内容帧 = 端口的按下帧编号 + 1 的那套，
见 1.2；`img` 同 1.1）：

| capture | 内容帧 | 动作 | 画出的帧 | 腿 |
|---|---|---|---|---|
| f00–f02 | 1..3 | 转向 beat（`2A`） | `img 6` | **B** |
| f03–f06 | 4..7 | 转向 beat 的 still | `img 1` | — |
| f07–f13 | 9..15 | 走一格（`11`） | `img 5` | **A** |
| f14–f21 | 16..23 | 走一格的 still | `img 1` | — |
| f22–f36 | 25..39 | 撞墙 beat #1（`22`） | `img 6` | **B** |
| f37–f52 | 40..55 | beat #1 的 still | `img 1` | — |
| f53–f67 | 57..71 | 撞墙 beat #2 | `img 5` | **A** |
| f68–f72 | 72..76 | beat #2 的 still | `img 1` | — |

这张表的每一行都是**两侧同帧**：上表由窗口的内容帧直接折出来（内容帧 k 的画法
= ROM 探针 `bump_seq.log` 第 k+1 帧的 `act`/`img`），而每一帧的 diff 都是 0 px。
窗口里同时有 beat #1 的 15 帧 B 腿与 beat #2 的 15 帧 A 腿 —— "腿跨 beat 携带"
这件事在门控里是逐帧可见的：把撞墙 beat 的腿退回"写死 A 腿"（M998 之前的行为），
f22–f36 这 15 帧会各差 46 px（该画 B 画成 A）、f53–f67 那 15 帧同样（该画 A 画成
B）—— 合计 30 帧翻红，而 0.5% 的判决对其中任何一帧都不会响。

## 3. 门控

常规门（mGBA 驱动的 oracle 与另两道对照按约定串行跑）；提交前那一轮的**电池 21 阶段**
结果见下表末行：

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1456 passed / 0 failed / 10 ignored**（与基线一致：本片只改 Python 与文档，Rust 一行未动） | `/tmp/m999/cargo-tests.log` |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | 同上 |
| 视觉 oracle（全 **72** 场景，严格） | **72/72 pass**、`strict_ok: true`、`calibration_ok: true`（三闸：ROM 自比 0px、端口自比 0px、注入块精确检出 64px）、`needs_review: []`；**旧 71 场景逐场景与 M998 的 `report.json` 完全一致**（`diff_pixels`/偏移/判决三项全同，最差的仍是 `summary_flip`），新场景 `field_bump` **0 px、73/73 帧全 0**（`SEQUENCE_EXACT_SCENES` 的逐帧精确门控；max 0 px，offset [0,0]） | `/tmp/m999/oracle/report.json`（wall 732.3 s） |
| 内容回归 | **37/37 pass**（`calibration: false` 与 M998 同值，不是本片引入） | `/tmp/m999/content/report.json`（44.0 s） |
| playthrough | **pass，13/13**、**459 战 / 8 白屏**、wall 881.7 s（与 M998 基线逐项相同 —— 本片没有改动任何端口时序/RNG） | `/tmp/m999/playthrough/first-clear-report.json` |
| 电池 21 阶段 | **全部 PASS，39 分 32 秒**（证据 `/tmp/m999/battery/`，日志 `/tmp/m999/battery-run.log`）—— app_tests 1456 passed / 0 failed / 10 ignored（49s）、data_tests 313（2s）、web_check、content 37/37（43s）、oracle **72 场景严格**（771s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，`field_bump` **0 px / worst frame 0**）、playthrough 13/13（885s）、field_move（326s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m999/battery-run.log` |

**重跑一致**：整轮再跑一次（`/tmp/m999/oracle-run1/`，与第一轮同一份驱动），
72 个场景逐场景的 `diff_pixels`/偏移/判决**完全相同**，`field_bump` 的 73 帧也
逐帧数字一致（wall 747.7 s）—— 这套驱动是确定性的。另外，单场景重跑也量过：
同一份端口驱动连跑两次逐字节相同，换一个静置值（40 → 55）同样逐字节相同
（`probe/settle_check.py`）。

**证据清单**（都在 `/tmp/m999/`）：

| 路径 | 内容 |
|---|---|
| `oracle/` | 严格模式全 **72** 场景的 `report.json` + `shots/`（含 `rom_field_bump_f*.png` / `ours_field_bump_f*.png` 73 对、`cmp_field_bump.png`）+ `states/` |
| `oracle-run1/`、`oracle-run.log`、`oracle-run1.log` | 第二轮整跑（重跑一致：逐场景数字与判决完全相同）与两轮的日志 |
| `content/`、`content.log` | 内容回归 `report.json`（37/37） |
| `playthrough/`、`playthrough.log` | `first-clear-report.json`（13/13、459 战 / 8 白屏）+ 里程日志 |
| `cargo-tests.log` | 两道 Rust 单测的输出尾巴（1456 / 313） |
| `probe/bump_seq.lua`、`bump_seq.log` | 卧室顶着墙按住 UP 100 帧的逐帧 `act`/`cmd`/`img`/`data[2]`/`data[3]` + 两个 tileset 动画计数器（本片 §1.1 的表、§1.5 的"没有动画"都出自它） |
| `probe/rom_align.py` | ROM 屏幕滞后的复测（`press UP` 之后第 1 帧仍与站姿 0 px、第 2 帧才是步相） |
| `probe/port_drift.py`、`probe/port_px.py` | 端口走一步前后的截图/状态（**M1000 更正**：那批帧是走路本身，`py` 逐帧 +1、画面 1:1 同步；见 §1.5 的更正块与 `docs/regression-m1000/notes.md`） |
| `probe/settle_check.py` | 同一驱动两次重跑逐字节一致 + 换静置值（40/55）逐字节一致 |
| `probe/sheet_id.py` | 用 `assets/sprites/player.bin` 的九张图给捕捉帧"认脸"（identify 出 beat/walk/bump 各画哪条腿） |
| `probe/port_bump.py`、`port_seq.py` | 端口的逐帧探针（窗口原型的碰撞检查） |
| `dev_bump.py` | 只跑这一张场景的加速回路（`--rom-only` / `--ours-only`） |

单场景重跑（不用等整轮）：`python3 scripts/visual_oracle.py --output <空目录>
--scenes bedroom,field_bump`（`bedroom` 是标定要的）。

## 4. 遗留

* **窗口里没有"连续第三、第四个 beat"**：73 帧覆盖 beat #1 全程与 beat #2 的前
  21 帧（两者腿不同，够抓交替）；更长会重复同样的腿对，只增加运行时间。真正的
  "无限连踏"（M998 探针量到过 4 个 beat）没有单帧门控 —— 但腿的规则是同一条，
  第三个 beat 只是再翻一次。
* **骑车撞墙（NORMAL 族 16 帧）仍无 ROM 实测、也没有像素门控**：手上没有带
  自行车的 savestate（M998 §5 同一条）。这张场景的骨架可以套（把 savestate 换成
  骑车态、beat 变成 16 帧）。
* **中途被打断的 beat 没有门控**（M998 §5 那条）：ROM 在前半（索引 0/2）被打断
  时下一次不换腿、后半（1/3）才换；端口只在跑满时翻 parity。要门控它得先做
  ROM 实测（打断帧的取样）。
* ~~**端口"画面比状态慢"的账**（§1.5）~~ —— **M1000 更正：这条不存在**。初稿把
  `probe/port_drift.py` 的那批帧当成了"相机在追"，其实那正是**走路本身**：状态里
  `py` 逐帧 +1（`moving=true`）、画面每帧整体滚 1px，走完即同时静止（1:1 同步）。
  `SCENE_BUMP_STEP_SETTLE` 的用处因此只是"等那一步走完"（窗口必须在走步结束之后
  开始），不是绕开什么渲染时序差；`px/py` 状态与画面**没有**缺口，也没有"小地图
  相机贴边"这条账。实测与证据见 `docs/regression-m1000/notes.md`。
* **`SCENE_BUMP_ROM_WAIT` 与 `SCENE_BUMP_SETTLE` 是各自独立的静置**：它们现在
  都不承载相位（§1.5），所以调小也能过；写出来是为了让两侧的驱动形状对称、
  并与 `field_grass` 那套"静置 = 相位对齐"的写法一致。
