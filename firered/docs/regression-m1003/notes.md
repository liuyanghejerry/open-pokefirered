# M1003 — `summary_flip` 收成 40 帧 0 px：条子在滑动层**下面**

日期：2026-09-28。M1002 收完草丛之后，72 张 oracle 场景里只剩 `summary_flip` 非零
（报告值 25 px / 0.0651%，逐帧 f09 25、f29 1、f30 15、f31 15，另有一条把 f11 的
379 px 藏起来的 EXP 条排除带）。本片把这四帧全部收成 **逐帧 0 px**，把
`summary_flip` 挪进 `SEQUENCE_EXACT_SCENES`，并把那张排除带**撤掉**（不再需要：
f11 的原始差是 0 了）。

四处差异其实是**两条**账，都在"翻页时哪一层压住谁"上，跟条子自己的相位无关：

1. **HP/EXP 条被画在滑动层之上**（f09 的 25 px、f11 的 379 px）。真机的两串条子
   **每一片都一直停在自己的终点 x 上**（翻页前 `PokeSum_SetHpExpBarCoordsFullLeft`
   就摆好了），翻页帧能看见多少，取决于**上面那页**盖住多少。端口原来把条子画在
   滑动层之上，还按帧数"逐片揭示"。
2. **滑动层在窗口区那一列的取舍**（f30/f31 各 14 px）与**面板框的重绘**
   （f29..f31 各 1 px）：前者是"该不该挖掉滑动层在等级/昵称窗那两行的像素"，
   真机的答案**分方向**；后者是端口拿"进来的那页"的美术重画了面板框，把
   (25, 98) 那一个像素画成了另一页的。

## 1. 原作依据与实测

### 1.0 探针：把 oracle 自己的 ROM 磁带逐帧重放

`/tmp/m1003/probe/summary_probe.lua`（v1）、`summary_probe2.lua`（v2/v3）、
`summary_probe4.lua`（v4/v5，只读；mGBA headless）重放 `summary_flip` 的 ROM 磁带。
磁带由 `visual_oracle.rom_summary_flip_scene_lines` 现生成，与 oracle 那份
`rom_summary_flip.txt` 的**输入行逐字节相同**（只差 `load`/`shot` 的路径），
40 张 `emu:screenshot()` 与 oracle 自己的 `rom_summary_flip_f*.png`
**40/40 逐字节相等**（`cmp` 的那个小脚本），所以日志里的 `shot fNN` 与报告里的
逐帧表索引一一对应，不需要任何对齐猜测。

每一帧 dump：

* **硬件 OAM**（`0x07000000`，128 条 × 8 字节）的**原始 attr0/attr1/attr2** ——
  含"OBJ disable"位与 OAM 优先级；
* **精灵数组**（`gSprites` = `0x0202063C`，步长 0x44：`inUse`/`invisible` 在 +0x3E、
  `x`/`y` 在 +0x20/+0x22、`oam` 三字在 +0x00）—— 游戏自己以为画的是什么；
* **DISPCNT / BG0..BG3CNT** 与**每个 BG 的整张 64 列 × 32 行 tilemap**
  （屏幕块按 32 项一行摆：第 0 块在前 32 列、第 1 块在 +0x800 起，v4/v5 修的就是
  这个 —— v1 把 64 宽的图当成线性 64 项一行读，行号全错，`compose.py` 因此对不上）；
* 一次 **VRAM（0x06000000..0x06018000）与调色板（0x05000000..0x05000400）**的原始
  转储（`vram5.hex` / `pram5.hex`）。

`BGxHOFS/VOFS` 是**只写**寄存器（mGBA 读回来是垃圾，日志里那串
`Read from write-only I/O register: 01A` 就是它），所以滑动层的偏移是**解出来**的：
拿滑动层的内容与稳态帧做互相关（`compose.py` 的 `score()` 与 §1.2 的相关表）。

### 1.1 真机的机制（读数）

| # | 项目 | 实测 | 证据 |
|---|---|---|---|
| 1 | HP/EXP 条精灵的**位置** | 全程不动：9 片在 y=32、x=168+8i；11 片在 y=128、x=152+8i（`oam` 行的 `x`）。**翻页里没有任何一片"滑入"** | `rom_flip2.log`/`rom_flip5.log` 的 f00..f19 逐帧 `oam`；`gSprites` 的 `invisible` 在 f00..f20 全是 0（20 片 × 21 帧），f21 起才全部置 1（`ShowOrHideHpBarObjs(TRUE)`），所以**整段正向翻页里它们都是"可见但被压住"** |
| 2 | 条的**OAM 优先级**每帧在变 | f07/f08 = 2、f09..f11 = 1、f12 起 = 0（硬件 OAM 的 attr2 bits 10-11；`gSprites` 里存的仍是创建时的 2，硬件那份是 `BuildOamBuffer` 之后又被翻页的优先级交换改过的） | 同上 |
| 3 | BG 优先级逐帧 | f00..f08：BG0=0、BG1=2、BG2=1；f09..f11：BG0=1、BG1=2、**BG2=0**；f12 起：BG0=0、BG1=1、BG2=2。**BG0 全程关闭**（DISPCNT=`5E40`，bit8=0） | `flip.py regs`（`BGxCNT` 低两位） |
| 4 | 谁在上面 | 翻页那几帧 BLENDER 顺序是 BG2（0）> OBJ（1）> BG1（2）> BG3（3），同优先级 OBJ 胜 —— 所以**条子被 BG2 压住**，而 BG2 正是"动的那一页" | #2 #3 + 像素（§1.2） |
| 5 | 动的是哪一页、动多少 | 与稳态帧互相关：f09 的 x 181..239 **100%** 等于稳态 INFO 帧在 `x-60` 的像素（偏移 55..65 里 60 是唯一的 1.000）；f10/f11 同理是 120/180；第二半是 180→120→60→0。**方向与端口模型完全一致** | `pageid.py`/相关表；`rom_flip.log` 的 f09..f13、f29..f32 |
| 6 | tilemap 会不会在翻页里改 | **会，但只改两格**：BG2 的 (row 2, col 14) 与 (row 3, col 14)（就是等级/昵称窗那两行最右一格，`2010`）在 f00..f07、f28..f39 是 `2010`，在 **f08..f27 变成 `0000`**（其余 1022 格全程不动；BG1 全程不动） | `flip.py` 的逐帧两格表；对应 `Task_PokeSum_FlipPages` case 1 的 `FillBgTilemapBufferRect_Palette0(2, 0, 0, 2, 15, 2)`（src/pokemon_summary_screen.c:1256-1260），而 case 2 把**进来那页**的整张图 copy 进它要用的层（`PokeSum_CopyNewBgTilemapBeforePageFlip(_2)`，:1828/:1862）—— 所以**出去那页**的层留着挖空，**进来那页**的层是完整的新副本 |
| 7 | `2010` 这一格长什么样 | 8x8 里只有**最右一列**（px 7 = 页面自己的 x 119）是不透明的灰 `606878`，其余全透明 —— 所以它一动就是屏幕上一列 1 px 的竖线 | `vram5.hex` 解出的 tile 0x10（palette 2） |
| 8 | 条子什么时候亮 | `PokeSum_ShowSpritesBeforePageFlip`（:1654）在翻页 task 的 case 0 对"新页 = INFO"的分支调 `ShowOrHideHpBarObjs(FALSE)`（正向翻页分支，条子**全程可见**）；`PokeSum_FlipPages_HandleHpExpBarSprites`（:3109）只在 `curPageIndex == SKILLS && pageFlipDirection == 0`（**反向**翻进 SKILLS）时才滑 —— 本场景两半都不满足，所以条子**从不滑**、只是被上层压住（#1 的 `invisible` 表也印证：正向那 21 帧一片都没藏） | 原作源码 + #1 |

### 1.2 两端逐帧对照（改前的四帧，像素说话）

| 帧 | 真机画什么 | 端口（改前）画什么 | 差在哪一层 |
|---|---|---|---|
| **f09**（正向 Slide 1） | HP 行：168..179 = 底座（SKILLS 页的板）+ 条子露出的部分，**180 起 = 动着的 INFO 页在 x-60 的像素**（`info[120,y]`） | 端口把"两片条子"（168..183）画在滑动层**之上**，所以 179..183 是条子的美术 | 条子的层次：真机在 BG2（prio 0）**下面**、端口在滑动层上面 |
| **f11**（正向 Slide 3，被排除带藏住的那帧） | EXP 行：150..179 = 条子（左帽/标签/填充），**180 起 = INFO 页在 x-180 的像素** | 端口 150..239 整条 EXP 都画出来（k>=3 的整条揭示）→ 原始差 379 px，全在 (150,126,240,138) 带里 | 同上 |
| **f29/f30/f31** | (25,98) 一直是**出去那页（SKILLS）地图**的像素 `(120,128,144)`，直到 f32 才换 | 端口在滑动分支里拿"**进来那页**"的美术重画面板框（`blit_rect(incoming, 0,16,121,84)`），把 (25,98) 画成了 INFO 页的面板深灰 | 面板框那一次重绘根本不该做：滑动的地图在面板区是空的（列 0..13 全是 `0000`），面板本来就是静态层 |
| **f30/f31** | 滑动层在 x 112..119 那一列（`2010` 的竖线）**跟着滑**：f30 落在 239、f31 落在 179 | 端口无条件挖掉滑动地图在 `(0,16,120,32)` 这块里的像素，所以那一列不滑 | 挖空只对**出去那页**的层成立（case 1 的 fill），**进来那页**的层是刚 copy 的新图（#6） |

四种"改法"各自修哪一帧（同一份磁带、同一台端口，逐帧量）：

| 跑法 | f09 | f11(原始) | f29 | f30 | f31 | 合计 |
|---|---|---|---|---|---|---|
| 改前（M1002 的终点） | 25 | 379（带内） | 1 | 15 | 15 | 56 px |
| A：条子挪到滑动层**下面**、两串画满 | **0** | **0** | 1 | 15 | 15 | 31 px |
| B：A + 去掉面板框重绘 | 0 | 0 | **0** | 14 | 14 | 28 px |
| C：B + 无条件不挖（滑动层整张滑） | 14 | 0 | 0 | **0** | **0** | 28 px（前两半的四帧又坏了） |
| D：B + **只在正向翻页**挖 `(0,16,120,32)` | **0** | **0** | **0** | **0** | **0** | **0 px** |

（`/tmp/m1003/dev-base.log`、`devA.log`、`devB.log`、`devC.log`、`devD.log`；
逐帧表见 §3。）A 只碰条子、B 只碰面板框、C/D 只碰挖空 —— 每一处改动对应哪一帧就这样钉住：
**f09/f11 ← 条子的层次**，**f29..f31 的 (25,98) ← 面板框重绘**，**f30/f31 ← 挖空的方向**。

## 2. 端口改动

都在 `crates/firered-app/src/summary.rs`：

| 位置 | 改动 |
|---|---|
| `:1188`-`:1198` `draw_flip` 的 Slide 分支 | 新的一段：`to == Page::Skills && !back` 时把 HP 条（9 片）与 EXP 条整条画在 `draw_art_bg(base)` 之后、`blit_rect(sliding)` **之前** |
| `:1199`-`:1213` 同上 | 删掉原来的"按帧数逐片揭示"（`k == 1` 两片、`k >= 2` 九片、`k >= 3` 才画 EXP） |
| `:1214` 同上 | `let skip = if back { None } else { Some((0, 16, 120, 32)) };` —— 挖空只给**正向**翻页（出去那页的层被 `Task_PokeSum_FlipPages` case 1 挖过），反向翻页的滑动层是进来那页的完整新副本 |
| `:1216`-`:1224` 同上 | 删掉"面板框重绘"（`blit_rect(fb, &incoming, 0, 16, 121, 84, 0, None)`）：滑动的地图在面板区本来就是空的，(25,98) 那种"地图在面板区留下的杂点"必须由**底座**那一页提供 |
| `:609`-`:641` `draw_skills_hp_bar` | `pieces` 参数删掉（唯一非 9 的调用没了）；文档注释改写成"九片一起下，翻页时它整体被上面那页盖住" |
| `:1111`-`:1117` `blit_rect` 的文档 | 挖空的理由改写成"出去那页的层在翻页前被挖空了两行"（M465 那句"等级窗在 BG0 / 地图里带着它的像素"经 M1003 实测不成立：端口抽出的页地图列 0..13 本来就是 `0000`） |
| `:955`-`:959` `draw_art_map` 的文档 | 那句"the two pixels its map carries at x 119..120"改成 M1003 量到的样子：地图在面板上是空的，动的只有它自己那一列 `2010`（x 119 的 1 px 竖线） |

`scripts/visual_oracle.py`：

* `SEQUENCE_EXACT_SCENES` 加上 `summary_flip`（表上方补一段中文注释：四处差异的
  来龙去脉、为什么现在可以逐帧钉）；
* `SCENE_EXCLUDE` 里的 `summary_flip` 整条**删掉**：那张 `(150,126,240,138)` 排除带
  当初是给"EXP 条填充右半晚一帧"（M465）留的，M1003 量到的真因是**条子被压在滑动层
  下面**，改完 f11 的**不过滤**逐帧差就是 **0 px**（§3），带子再留着只会把下一处
  EXP 行的错藏起来。

## 3. 逐帧表（改前 / 改后）

`summary_flip` 40 帧、`diff_stats` 的逐帧 `diff_pixels`（偏移全部 `[0,0]`）：

| 帧 | 改前 | 改后 | | 帧 | 改前 | 改后 |
|---|---|---|---|---|---|---|
| f00 | 0 | **0** | | f20 | 0 | **0** |
| f01 | 0 | **0** | | f21 | 0 | **0** |
| f02 | 0 | **0** | | f22 | 0 | **0** |
| f03 | 0 | **0** | | f23 | 0 | **0** |
| f04 | 0 | **0** | | f24 | 0 | **0** |
| f05 | 0 | **0** | | f25 | 0 | **0** |
| f06 | 0 | **0** | | f26 | 0 | **0** |
| f07 | 0 | **0** | | f27 | 0 | **0** |
| f08 | 0 | **0** | | f28 | 0 | **0** |
| f09 | 25 | **0** | | f29 | 1 | **0** |
| f10 | 0 | **0** | | f30 | 15 | **0** |
| f11 | 0（原始 379，带内） | **0（原始 0）** | | f31 | 15 | **0** |
| f12 | 0 | **0** | | f32 | 0 | **0** |
| f13 | 0 | **0** | | f33 | 0 | **0** |
| f14 | 0 | **0** | | f34 | 0 | **0** |
| f15 | 0 | **0** | | f35 | 0 | **0** |
| f16 | 0 | **0** | | f36 | 0 | **0** |
| f17 | 0 | **0** | | f37 | 0 | **0** |
| f18 | 0 | **0** | | f38 | 0 | **0** |
| f19 | 0 | **0** | | f39 | 0 | **0** |

合计：改前 **56 px / 4 帧 + 带内 379 px**、单帧最大 379（带外 25）；改后
**0 px / 40 帧、原始差也是 0**（`/tmp/m1003/devD.log`，`cmp.py`）。

单测（`cargo test -p firered-app --lib`：**1462 passed / 0 failed / 10 ignored**，
基线 1461 ＋ 1 条新测试）：

| 测试 | 状态 | 钉住的东西 |
|---|---|---|
| `the_page_flip_leaves_the_bars_under_the_moving_page`（新，`summary.rs:1643`） | — | §1.2 四条各一个断言：正向 Slide(1) 的 (180,33) 与 (190,36) = 出去那页在 x-60 的像素（条子在下面）；正向 Slide(3) 的 EXP 行 (190,131) 也是（旧端口整条 EXP 画在上面，这正是被带子藏住的 379 px）；反向 Slide(2)/Slide(3) 的 (239,20)/(179,20) = 进来那页 `2010` 那一列（旧端口无条件挖空 → 是底座那页的板色） |
| `the_flip_slides_one_page_over_the_other`（M465） | 不动 | 面板框重绘删掉之后它仍然过：面板本来就由静态层出，两页的面板像素相同 |

## 4. 门控

（四道门，mGBA 驱动的三道**串行**跑；没有跑 `scripts/battery.sh`——那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1462 passed / 0 failed / 10 ignored**（基线 1461 ＋ 1 条新测试） | — |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | — |
| 视觉 oracle（全 **72** 场景，严格） | **72/72 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（733.1 s）。**72 张场景逐张 0 px —— 这是本仓库第一次全绿**（`comparisons` 里 `diff_pixels` 非零的条目为空）；`summary_flip` **0 px / 0.0%、`worst_frame` 0、`excluded_bands` 无**（排除带已撤） | `/tmp/m1003/oracle-run/report.json`、`/tmp/m1003/oracle-run.log` |
| 内容回归 | **37/37 pass**（`results` 全 `status: pass`） | `/tmp/m1003/content/report.json`、`/tmp/m1003/content.log` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑；`battles: 459`、`whiteouts: 8`、`wall_seconds: 1055.9 s` —— 与 M1002 的 459/8/1054.1 s 一致，说明端口时序/RNG 未受影响） | `/tmp/m1003/playthrough/first-clear-report.json`、`/tmp/m1003/playthrough.log` |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，39 分 57 秒**（证据 `/tmp/m1003/battery/`，日志 `/tmp/m1003/battery-run.log`）—— app_tests 1462 passed / 0 failed / 10 ignored（47s）、data_tests 313（2s）、web_check、content 37/37（67s）、oracle **72 场景严格**（702s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，**非零场景为空、无排除带**）、playthrough 13/13（1055s，459 战 / 8 白屏）、field_move（314s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1003/battery-run.log` |

## 5. 遗留

* **M465/M466/M541/M542 那四份笔记里"条子逐片滑入"的说法被本片推翻**：真机的条子
  从不滑（#1），M542 按 `PokeSum_SetHpExpBarCoordsFullRight` 的 `412+8i`/`396+8i`
  实现的"240 px 逐片 clamp"当然只能更差 —— 那条路（以及"两串共享同一个 d"的推论）
  连同 `PokeSum_FlipPages_SlideHpExpBarsIn` 一起**不属于本场景**：那个函数只在
  **反向**翻进 SKILLS（MOVES→SKILLS）时跑，本场景（INFO→SKILLS、SKILLS→INFO）
  一次都没进过。要量那条滑入，得加一张 MOVES→SKILLS 的翻页场景（现在没有）。
* **`2010` 那一列的"挖空/不挖空"是从两格 tilemap 变化反推的**，没有直接读到
  `Task_PokeSum_FlipPages` 的 case（翻转任务的 `data[0]` 没探）。端口现在按
  **方向**决定挖不挖，等价于"出去那页的层被挖过、进来那页的层是新副本"。若哪天
  出现 MOVES↔SKILLS 的翻页（两边都是 skillsPageBgNum/infoAndMoves 的交叉），
  这条要按"哪个层是新 copy 的"重算，而不是按方向。
* **f11 的排除带撤了**，依据是"不过滤的逐帧差 = 0"（§3）。带子当年掩盖的是
  (150,126,240,138) 那块；现在那块逐字节相同，撤掉不会放宽任何门控 ——
  它是**收窄**了门控（多了 1080 个被门控的像素）。
* **屏幕的"晚一帧"**（M1002 §5 记的那条）在本片里照样露面：我读到的硬件 OAM/
  `BGxCNT` 是**下一帧渲染**用的那份（例如 f09 读到的 BG2 prio=0、条子 prio=1，
  实际画 f09 的是 f08 那份：BG2 prio=1、条子 prio=2 —— 两组的相对关系一样，
  所以结论不变）。将来任何按"逻辑帧"对齐的探针都要记住这条。

## 6. 证据清单（都在 `/tmp/m1003/`）

| 路径 | 内容 |
|---|---|
| `probe/summary_probe.lua`、`summary_probe2.lua`、`summary_probe4.lua` | §1.1 的三个探针（v1 tilemap+OAM；v2/v3 原始 OAM + 精灵数组 + 调色板；v4/v5 修正 64 宽地图的块布局后逐帧整图） |
| `probe/rom_flip.log`、`rom_flip2.log`、`rom_flip3.log`、`rom_flip5.log` | 逐帧读数；`rom_flip.log` 里 `shot fNN` ↔ oracle 的 `rom_summary_flip_fNN.png`（40/40 逐字节相等） |
| `probe/vram5.hex`、`pram5.hex` | 一次 VRAM（96KB）与 BG/OBJ 调色板转储，`bgdecode.py` 用它解 tile |
| `probe/shots/f00..f39.png` | 探针自己截的 40 帧（与 oracle 的 ROM 帧逐字节相等） |
| `probe/tape.txt` | 探针重放的磁带（由当前 `visual_oracle.rom_summary_flip_scene_lines` 生成） |
| `dev.py`、`cmp.py` | 本片的两个回路：单场景重跑（`--port-only` 只跑端口那一半）与逐帧表 |
| `dev-base/`、`devA/`、`devB/`、`devC/`、`devD/` | §1.2 五次跑的 PNG（`shots/`）+ 日志（`dev-*.log`） |
| `pixdiff.py`、`runs.py`、`map.py` | 纯数字像素分析（逐像素差、行内 run-length、区域符号图）；**没有** ReadMediaFile、没有肉眼看图 |
| `pageid.py`、`compose.py`、`bgdecode.py`、`flip.py` | §1.1/§1.2 的分析器：逐帧"这一格是哪一页的"、把真机帧按 BG 层+OBJ 自己合成（解滑动偏移）、tilemap/OAM 表 |
| `oracle-run/` + `oracle-run.log` | §4 的全 72 场景严格跑 |
| `content/`、`playthrough/` | §4 的另两道门控 |
