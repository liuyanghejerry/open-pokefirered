# M584 — 263px 继续下收 + 第二招验证（GROWL）

日期：2026-09-16。范围：`scripts/visual_oracle.py`、
`crates/firered-app/src/{battle.rs,game.rs}`。

## 0. 一句话

M583 的 `battle_move_anim` 从 **263px 收到 223px**（残留全部落进斩击精灵的
32×32 矩形里），并新增第 **21** 个场景 `battle_move_anim_growl`
（GROWL，动画第 20 帧，首测 **371px**）——证明这套机制对第二招也成立，
同时暴露出 GROWL 自己的时序缺口。

## 1. 263px 的分块（先定位再修）

| 区域 | px | 归属 |
|---|---|---|
| 敌方精灵区 `(144,16)-(232,88)` | **223** | 斩击精灵（`gScratchSpriteTemplate`）的 32×32 矩形 |
| 玩家精灵区 / 消息框 `(64,141)-(73,146)` | **40** | 消息框的红色"按键继续"箭头（❯） |
| 血条两块 | 0 | M583 的伤害落点修复后已干净 |

## 2. 修的一块：消息等待光标（263 → 223px）

真机的 "X used MOVE!" 在招式动画播放期间**不显示等待光标**（这一帧它属于战斗
脚本，跟 M420 记的送球帧同一条规则）；端口只要 `message_waits_for_a()` 为真就画。

修法：`message_waits_for_a()` 增一条 —— `move_anim.is_some()` 时返回 false
（与送球那条并列）。**263 → 223px**，且送球/行动菜单/招式表/双打四个既有场景
复测仍 0px。单测 `the_move_anim_holds_the_waiting_cursor_off`（撤销即红：
去掉这条分支即 FAILED）。

## 3. 223px 的来源与为什么这轮修不动

223px 全在斩击精灵的矩形里（bbox `(161,39)-(191,64)`）。逐条查过的证据：

- **美术与调色板没问题**：`assets/move_anim_gfx.bin` 里 `ANIM_TAG_SCRATCH` 的
  5 帧（每帧 16 个 8×8 tile，tile 数据是 64 字节/块的索引图）渲染出来与真机的
  `graphics/battle_anims/sprites/scratch.png` **逐帧一致**（`/tmp/m584/cmp_frames.png`）；
- **端口画的是第 2 帧**（探针实测：锚点帧 12 时精灵 `age = 8`，帧表
  4 tick/帧 → f2）；用 `age + 4` 试到 f3 反而**更差**（270px）；
- **两边都在做 BLDALPHA 混合**（端口采样像素 (224,240,176) ≈ 美术的
  (255,255,172) 与浅背景的 12/16 混合）；
- **不是位置**：把锚点从取景工具的合成锚点改到 battler 坐标（M583 已做）
  之后 bbox 只剩精灵矩形本身。

**无法用单帧确定真机画的是哪一帧**：想用"真机自己的招式表帧 vs 动画帧"做掩码
差分取精灵足迹，但战斗背景的 spotlight 环会动，两张真机帧里 62% 的像素都在变
（足迹不可分）。要把这条钉死，需要 dev 期**读真机的精灵动画索引**
（EWRAM 里那张 sprite 表的 `animCmdIndex`／`animFrameCounter` 字段），像 M366
读 `gAnimScriptActive` 那样先定位再量——留给下一刀。

## 4. 第二招场景：`battle_move_anim_growl`（第 21 个场景）

- **选招**：GROWL 是招式表**第二个**条目（Lv5 CHARMANDER 只有 SCRATCH/GROWL）。
  真机的招式表是**两列网格**，取第二项要按 **RIGHT**；端口原来只认 UP/DOWN
  → 本轮给端口的招式表补上 **LEFT/RIGHT**（`HandleMoveSelectInput`，
  battle_controller_player.c:1738，行内与行尾环绕），单测
  `move_select_takes_left_and_right_along_the_grid`（撤销即红：去掉分支即 FAILED）。
- **锚点**：用同一个 dev 探针量 GROWL 的动画窗口——按下后 **107 帧**起
  （SCRATCH 是 115），跑 **64 帧**（14 招表里那次量到 70，驱动不同）；
  场景取动画第 **20** 帧。
- **为什么值得加**：GROWL 是**状态招**——没有伤害、没有斩击，改为一次叫声
  （`SoundTask_PlayDoubleCry`）+ `RoarEffect` 的 6 条噪声线 + `ShakeMon` 对，
  走的是与 SCRATCH 不同的机制（M583 那套伤害落点/命中反馈都在另一条路上）。
- **首测 371px（0.9661%）**，bbox `(85,33)-(107,112)`：这是**玩家一侧的精灵
  列**——端口在同一个"动画帧 20"上已经画出 `RoarEffect` 的橙色谱线，真机还没到
  那一步。根因是 **GROWL 的脚本时长两边不同**（端口 95 帧 vs 真机 64 帧；
  14 招表里 GROWL 的 delta 也是 −25），端口把 `SoundTask_PlayDoubleCry` 按
  45 帧的 CRY_HOLD 建模，比真机的叫声长。这不是渲染问题，是**叫声任务的时长
  模型**问题 —— 与 M571 记的"SE 收尾等待未建模"是同一族，留给下一刀。
- 为了让第二招从**同一状态**起步（真机场景是从 savestate 载入的满血行动菜单），
  harness 把"进战斗到行动菜单"抽成 `rust_enter_rival_battle()`，第二招的捕获
  跑在**自己的 Game 实例**上（否则它会接着第一招那一回合打，血条差 4 点）。

## 5. 数字

| | M583 | M584 |
|---|---|---|
| `battle_move_anim`（SCRATCH 第 12 帧） | 263px（0.6849%） | **223px（0.5807%）** |
| `battle_move_anim_growl`（GROWL 第 20 帧） | — | **371px（0.9661%）** |
| 其余 18 场景 | 0px | 0px |
| `summary_flip` | 26px | 26px |
| 校准 | 3/3 | 3/3 |

招式动画侧的既有基线不动：`--move-anim-lifetime-audit` 逐招帧数与 M583
**完全相同**（380 个兜底名字、17 个 `model_share > 0.5`）；14 招精测逐条 delta
不变；`move_animation_differential.py --selftest` 三层 PASS。

## 6. 测试

- `the_move_anim_holds_the_waiting_cursor_off`（game.rs）：招式动画播放期间
  `message_waits_for_a()` 必须为假，动画结束后回来。撤销即红已实测：把
  `move_anim` 那条分支改成 `false &&` 后该测试 FAILED
  （`game.rs:34623` 的断言）。
- `move_select_takes_left_and_right_along_the_grid`（game.rs）：FIGHT 开表后
  RIGHT → 1、LEFT → 0。撤销即红已实测：把 Right/Left 两个分支改成 `false &&`
  后该测试 FAILED（`game.rs:34661`）。
- 既有 **1325**（app 1055 + data 270）→ **1327**（app 1057 + data 270）。

## 7. 电池与证据

见 `battery.log`；三份原始 JSON + 帧证据同目录。

| 产物 | 内容 |
|---|---|
| `battery.log` | 三电池逐条 + 21 个 oracle 场景 |
| `content_report.json` / `playthrough_report.json` / `visual_report.json` | 三电池原始输出 |
| `lifetime_audit.json` | `--move-anim-lifetime-audit`（逐招帧数与 M583 相同） |
| `move_anim_selftest.txt` | 差分自测三层输出 |
| `frames/` | 两个招式场景的两侧原始帧与对比图 |

## 8. 仍未做（下一刀）

- **斩击精灵的帧**（223px）：需要 dev 期读真机的 sprite 表（`animCmdIndex` /
  `animFrameCounter`）来定死真机画的是哪一帧；现有一切证据只说明"不是位置、
  不是调色板、不是混合"。
- **GROWL 的叫声任务时长**（371px 的主因）：端口 `SoundTask_PlayDoubleCry` 的
  CRY_HOLD_FRAMES=45 比真机的叫声窗口长，导致同一动画帧上端口的脚本跑在前面；
  要对叫声重采样或按 `IsCryPlaying` 建模。
- **`AnimSpriteOnMonPos` 的 `respectMonPicOffsets` 全量核对**（M583 记的）：
  本轮仍未接 args[3] 的 `var`。
- **血条滚动的逐帧相位**：场景仍是单帧，`MoveHPBar` 的滚动过程没逐帧比过
  （`summary_flip` 那种序列场景是现成做法）。
- **第三招**：SCRATCH（斩击+伤害）、GROWL（状态+叫声）之后，下一个值得挑的是
  多精灵+调色板类（EMBER）或两回合类（DIG）——EMBER 需要给 Lv5 的御三家配招，
  得先做一个给精灵加招的 setup 夹具。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `be17ba1`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **23/23**、playthrough **m01–m05**、visual **21 场景**（18×0px +
`battle_move_anim` **223px**、新场景 `battle_move_anim_growl` **371px**、
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1057 通过 /
0 失败**、`-p firered-data` **270 通过**。
