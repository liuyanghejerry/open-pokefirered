# M1021 —— 把立绘的**纵向位移**接上屏（端口算得出、画不出）

起点 `3197e11b`（M1020 的提交）。改动全部留在工作树（未提交、未 push）。
入口是 M1020 §3.1：`debug_mon_sprite_offsets()` 的纵向分量从来没上过屏。

> **一句话结论**：六处立绘绘制点里的**五处**接上了 `*_sprite_y`，走的是与 x 完全
> 同一条通道（`debug_mon_sprite_offsets()` 里 `mon_shake` + `drawn_mon_sprite_offsets`
> 的**一帧 OAM 滞后**，两条轴共用同一份快照）；地面影子按 ROM 的
> `SpriteCB_EnemyShadow`（只拷 x/x2）**故意不接** y。MUD_SPORT 的像素差分
> **251218 → 159123 px（−36.6%）**，而且"像素变了的 162 帧"与"端口画了非零 y 的
> 162 帧"**逐帧集合相等** —— 端口 y 通道的每一分变化都在屏上。
> 那 14 张冻结场景逐张仍 **0 px**（原因见 §5.1：它们的招式脚本 `amp_y` 一律是 0）。
> **与作业单预期不符的两处**：QUICK_ATTACK 的椭圆 y、JUMP_KICK 的抛物线**都不是
> 立绘 y 通道的事**（§5.3 / §5.4，有真机 sprite 表数字）。

---

## 1. 改了什么

**`crates/firered-app/src/battle.rs`**（唯一的功能改动：五处绘制点 + 一处注释）：

| 绘制点（改后行号） | 路径 | 原来 | 现在 |
|---|---|---|---|
| `:16418` | 训练师立绘（enemy 那张图） | `(py0 + y)` | `+ enemy_sprite_y` |
| `:16477` | 敌方立绘，送出 affine（`blit_affine_mon`） | `enemy_oy + 32 + rise` | `+ enemy_sprite_y` |
| `:16488-16489` | 敌方立绘，收球那条 1:1 resample | `ey = …` | `+ enemy_sprite_y` |
| `:16646` | 我方立绘（back sheet 的 affine） | `player_oy + 32 + rise + player_bob` | `+ player_sprite_y` |
| `:16660` | 我方图标回退（32×32 icon） | `player_oy + y + player_bob` | `+ player_sprite_y` |
| `:16382` | 敌方**地面影子** | `sy0 + y` | **不动**（§2） |

`crates/firered-app/src/move_anim.rs`：**只有单测**（新增 78 行，无功能改动）。

**为什么训练师立绘也吃 `enemy_sprite_y`**：ROM 里对手那半边的立绘就是
`gSprites[gBattlerSpriteIds[1]]`，训练师战换的只是图形；`ShakeMon` 家族写的就是这个
sprite 的 `x2/y2`。端口原来已经用 `enemy_sprite_x` 画它，所以 y 必须一起接。

**没有"另起一套"**：绘制点读的还是那一个 `debug_mon_sprite_offsets()`，x/y 是同一个
函数按同一规则求和出来的（§3）。改完后文件里 `*_sprite_y` 的引用从 1 处变成 5 处。

---

## 2. 六处里为什么**影子**不接 y：ROM 证据

`SpriteCB_EnemyShadow`（`src/battle_gfx_sfx_util.c:907-927`）每帧只拷两样：

```c
shadowSprite->x  = battlerSprite->x;
shadowSprite->x2 = battlerSprite->x2;
```

——**没有** `y`/`y2`。所以跳（Splash 的 y2 到 24）、纵摇（`amp_y`）、受击纵抖，影子
都留在地上。端口原来就只加 `enemy_sprite_x`，是对的；本片只在这一行补了注释
（`battle.rs:16361-16365`），免得下一批把它"顺手补上"。

---

## 3. y 与 x 走的是同一条通道（一帧 OAM 滞后）

`debug_mon_sprite_offsets()`（`battle.rs:3848`）一次给出
`(enemy_x, enemy_y, player_x, player_y)`，四项都是**同一个函数**同一规则求和：

* `debug_dash_offsets()`（只有 x）；
* `debug_hit_offsets()`（y 目前恒 0 —— 受击抖是血条的事，`M583`）；
* `move_anim.mon_shake()` —— 读 `drawn_shakes`（**上一帧**的写）；
* `move_anim.drawn_mon_sprite_offsets()` —— 读 `drawn_offsets`（**上一帧**的写）。

`MoveAnim::tick()` 开头一次性 `drawn_shakes = shakes`、`drawn_offsets = battlers[..].x2/y2`
（`move_anim.rs:3386-3400`），两条轴用的是**同一份快照**；`ShakeMon`/`ShakeMon2`/
`ShakeMonInPlace` 的三个 `_Step` 里 `o[0]`（x2）与 `o[1]`（y2）也是同一套算术
（`move_anim.rs:1989-2030`）。所以绘制点只要读这个函数，就自动满足"该滞后的一帧也滞
后"，不需要任何额外处理。

---

## 4. 门控（全部在改后重跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1485 passed / 0 failed / 10 ignored**（基线 1482 + 本片 3 支） | `/tmp/m1021/app_tests_final.log` |
| 单测 data | `cargo test -p firered-data --lib` | **320 passed / 0 failed** | `/tmp/m1021/data_tests.log` |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**；第 4 层 `560 sites implemented, 171 missing / 113 names`（与 M1020 同一组数字，本片没动清单） | `/tmp/m1021/selftest.log` |
| 视觉 oracle（14 场景 + bedroom 校准） | `python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,battle_move_anim_pound,battle_move_anim_sting,battle_move_anim_watergun,battle_move_anim_growl,battle_move_anim_jumpkick,battle_move_anim_stringshot,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure,battle_throw,battle_oak_page,battle_transition --output …` | **15/15 pass、strict_ok、needs_review 空**，逐张 **0 px**（改前/改后都一样；`battle_transition_trainer` 不在这一组） | `/tmp/m1021/oracle_before/`、`/tmp/m1021/oracle_after/` |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1021/content` | **37/37 pass** | `/tmp/m1021/content/report.json` |
| 招式差分 | `python3 scripts/move_anim_sweep.py --moves MUD_SPORT,QUICK_ATTACK,TACKLE,POUND,JUMP_KICK --frames 240 --states /tmp/m1017/sweep_final/states --output …` | 见 §5 | `/tmp/m1021/sweep/`、`/tmp/m1021/sweep_before/` |
| **电池（21 阶段，最终源码）** | `bash scripts/battery.sh --out /tmp/m1021/battery` | **全部阶段 PASS**、**55 分 38 秒**；`oracle` 934 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px —— 本片改的是绘制点，全量场景逐张没被改坏）、`playthrough` 1786 s（**16/16、452 战 / 17 白屏**，与前几片同一组数字）、`move_anim` 四层自检 PASS | 证据 `/tmp/m1021/battery/`，日志 `/tmp/m1021/battery-run.log` |

**阈值/断言一个都没放宽**（oracle 一律严格；`SEQUENCE_EXACT_SCENES` 未动）。

### 4.1 改前那一趟是怎么来的

* **oracle 改前**（`/tmp/m1021/oracle_before/`）：本片启动时先原样跑了一遍那组场景，
  当时 `target/release/firered-app` 还是 **10:07:20** 建的、不含本片改动的二进制，所以
  那一趟就是**真改前**（`strict_ok=true`、15 张全 0 px）。
* **招式差分改前**（`/tmp/m1021/sweep_before/`）：把 `debug_mon_sprite_offsets()` 的返回
  临时改成 `(enemy_x, 0, player_x, 0)`（= 改前渲染器能看到的东西：y 恒 0）重跑一遍，
  量完立刻还原（工作树里没有留下任何 TEMP 痕迹，`git diff` 只有那五处 `+ *_sprite_y`）。
  同一份"改前"配置下新单测**红**（§7）。

### 4.2 15 张场景逐张（改前 / 改后，单位 px；都带 `bedroom` 校准）

| 场景 | 改前 | 改后 | | 场景 | 改前 | 改后 |
|---|---|---|---|---|---|---|
| bedroom（校准） | 0 | 0 | | battle_move_anim_stringshot | 0 | 0 |
| battle_turn | 0 | 0 | | battle_move_anim_earthquake | 0 | 0 |
| battle_move_anim | 0 | 0 | | battle_move_anim_earthquake_terrain | 0 | 0 |
| battle_move_anim_pound | 0 | 0 | | battle_move_anim_fissure | 0 | 0 |
| battle_move_anim_sting | 0 | 0 | | battle_throw | 0 | 0 |
| battle_move_anim_watergun | 0 | 0 | | battle_oak_page | 0 | 0 |
| battle_move_anim_growl | 0 | 0 | | battle_transition | 0 | 0 |
| battle_move_anim_jumpkick | 0 | 0 | | （`battle_transition_trainer` 不在这一组，旧账 2 px） | — | — |

两趟都是 `strict_ok=true`、`calibration_ok=true`、`needs_review=[]`
（改前 186.4 s / 改后 193.0 s，逐帧窗口全在）。

---

## 5. 差分表（改前 / 改后，同一批真机帧、同一 `--align 1`、同一 240 帧上限）

| 招式 | 真机帧 | 端口帧 | 对比帧 | 最差帧 px 改前→改后 | 总和 px 改前→改后 |
|---|---|---|---|---|---|
| **MUD_SPORT** | 232 | 231 | 231 | 1994@rom133 → **1745@rom149** | **251218 → 159123（−92095，−36.6%）** |
| QUICK_ATTACK | 29 | 29 | 28 | 2525@rom11 → 2525@rom11 | **28994 → 28994（0）** |
| TACKLE | 38 | 23 | 23 | 1272@rom6 → 1272@rom6 | 12503 → 12503（0） |
| POUND | 30 | 15 | 15 | 727@rom7 → 727@rom7 | 3179 → 3179（0） |
| JUMP_KICK | 50 | 35 | 35 | 1272@rom9 → 1272@rom9 | 9724 → 9724（0） |

即：**只有 MUD_SPORT 的像素动了**（它的 Splash `y2` 是本片唯一进过画面的一支
纵向位移）；其余四招的招式脚本里立绘位移**本来就没有 y**（§5.1），所以逐字节不变。
`TACKLE`/`POUND`/`JUMP_KICK` 的"改前"数字是本片自己量的（M1020 只量过前两招）。

### 5.1 为什么那 14 张冻结场景与其余四招一个像素都不动

把每张场景/每招的脚本读一遍（`data/battle_anim_scripts.s`），它们对**立绘**的位移
一律 `amp_y = 0`，或干脆是横向震动：

| 场景 / 招式 | 立绘位移那一行 | y |
|---|---|---|
| POISON_STING（`battle_move_anim`/`_sting`） | `AnimTask_ShakeMon2, 2, ANIM_TARGET, 2, 0, 5, 1` | 0 |
| WATER_GUN | `AnimTask_ShakeMon2, 5, ANIM_TARGET, 1, 0, 8, 1` | 0 |
| GROWL | `AnimTask_ShakeMon2, 2, ANIM_TARGET, 1, 0, 9, 1` | 0 |
| POUND | `AnimTask_ShakeMon, 2, ANIM_TARGET, 3, 0, 6, 1` | 0 |
| JUMP_KICK | `AnimTask_ShakeMon, 5, ANIM_TARGET, 5, 0, 7, 1` | 0 |
| EARTHQUAKE / FISSURE | `AnimTask_HorizontalShake, …`（x2/x 只有） | 0 |
| STRING_SHOT | 没有立绘位移（只有 sprite） | — |

所以"逐张仍是 0 px"不是"没生效"，是**那些帧的 y 本来就该是 0**。

### 5.2 MUD_SPORT：像素变化 = 端口画的 y，逐帧集合相等

`--monprobe`（`/tmp/m1021/monprobe/`）把端口每帧 `battle.anim.off` 的
`player` 分量读出来（= `debug_mon_sprite_offsets()` 的 y，就是绘制点用的那个数）：

* 端口"画了非零 player y"的帧：**162** 帧（帧号 5…221）；
* 差分里"像素变过"的帧：**162** 帧（rom 6…232）；
* 两边按 `align=1` 对齐后**集合完全相等**（多一个/少一个都没有）。

逐 38 帧一个 hop 的 y 序列（端口第 5 帧起）：
`3 6 9 12 15 18 21 24 | 24 ×8 | 22 20 18 16 14 12 10 8 6 4 2 0` —— 正是 M1020 §1.1
量到的 Splash `y2` 的**跳的幅度**（仿射补偿那几像素仍未建模）。

再按 20 帧一段看（rom 窗口，px 总和）：

| rom 帧 | 改前 | 改后 |
|---|---|---|
| 1–20 | 15588 | **3852** |
| 21–40 | 20249 | **16441** |
| 41–60 | 23536 | **10445** |
| 61–80 | 20508 | 18166 |
| 81–100 | 24496 | **10405** |
| 101–120 | 21661 | 19904 |
| 121–140 | 33002 | **18629** |
| 141–160 | 28291 | 26244 |
| 161–180 | 25549 | **12219** |
| 181–200 | 12455 | 9375 |
| 201–220 | 19726 | 7169 |
| 221–240 | 6157 | 6274 |

（同一个 hop 里"y=0 的那 11 帧"两版逐字节相同 —— 对得上 §5.2 的集合相等等式。）

**残余为什么还有 159123 px**（本片没查完，留给下一批）：MUD_SPORT 的端口动画是
231 帧 vs 真机 232（M1020 已量）；生成 Splash 立绘的
`SetBattlerSpriteYOffsetFromYScale` 仿射补偿端口没建模（M1020 §3.2 拟合失败）；
MUD_SPORT 自己的 sprite/背景层是否还有差要看差分 bbox 才能分。**没有**放宽任何阈值。

### 5.3 与作业单预期不符之一：QUICK_ATTACK 一动不动

真机 sprite 表（`/tmp/m1021/monprobe/report.json` → `monprobe.QUICK_ATTACK`）：

```
base 0202063C slot 6: x2 = -24 -17 0 16 24     y2 = 2 6 11 12
```

—— 真机的**椭圆确实有 y**（`AnimTask_TranslateMonEllipticalRespectSide, 2, ANIM_ATTACKER,
24, 6, 1, 5`，`data/battle_anim_scripts.s:2794`；`AnimTask_TranslateMonElliptical_Step`
**同时**写 `x2 = Sin(...)` 与 `y2 = -Cos(...) + 高`，`battle_anim_mon_movement.c:351-355`）。

但端口这一支任务的落点是 **`TaskMachine::Fixed`**（`move_anim.rs:5262-5269`）：只按
`args` 算**帧数/寿命**，**一次 x2/y2 都不写**。端口探针因此读到：

```
PORT QUICK_ATTACK: off 非零帧只有 4 帧，全是 enemy [5, 0]（ShakeMon 的 x=5），
                    player（椭圆那一方）从头到尾 0 —— x 也没有。
```

**结论**：QUICK_ATTACK 的椭圆 x 与 y **一起**没上屏，"接 y 通道"救不了它；要修得先把
`AnimTask_TranslateMonElliptical*` 的两行写实现（下一批入口，§8.1）。这也是为什么
它的总和一个数都没变（不是"改了没用"，是那条路根本没在这个任务里）。

### 5.4 与作业单预期不符之二：JUMP_KICK 的抛物线不在立绘上

真机 sprite 表（`monprobe.JUMP_KICK`）：

```
slot 18: x2 = 3 6 9 12 15 19 22 25 28 31   y2 = -15 -14 -12 -11 -9 -7 -6 -4 -3 -1   ← 脚（sprite）
slot 20: x2 = 4 8 12 16                     y2 = 0                              ← 进攻方立绘（横冲）
```

* 那条"抛物线"是 `gJumpKickSpriteTemplate`（`data/battle_anim_scripts.s:6605` 的
  `createsprite gJumpKickSpriteTemplate, ANIM_ATTACKER, 2, -16, 8, 0, 0, 10, …`）
  ——**一只脚 sprite**，不是立绘；
* JUMP_KICK 对**立绘**的位移只有两处，都是横向：进攻方的
  `gHorizontalLungeSpriteTemplate, ANIM_ATTACKER, 2, 4, 4`（:6603，就是 slot 20 的
  4/8/12/16）与目标的 `AnimTask_ShakeMon, 5, ANIM_TARGET, 5, 0, 7, 1`
  （`amp_y = 0`，只有 x）。

端口的 off 序列也一致：player `[4,0] [8,0] [12,0] [16,0] …`（横冲）、enemy `[5,0]`，
**y 全是 0**。所以 JUMP_KICK 逐字节不变是**对的**。（真正带立绘纵向的
`gSlideMonToOffsetSpriteTemplate, …, 0, -24, 0, 0, 8` 在 `Move_HI_JUMP_KICK`，
不是这一招。）

---

## 6. 单测

新增 3 支（app 单测 1482 → **1485**）：

| 测试名 | 位置 | 钉住什么 |
|---|---|---|
| `battle::tests::the_foe_sprite_rides_the_vertical_shake_one_frame_late` | `battle.rs:36114-36219` | **像素级 + 滞后级**：ABSORB（`AnimTask_ShakeMon, 5, ANIM_TARGET, 0, 5, 5, 1`，纯 y）逐帧断言 (a) 绘制点读的 `(x,y)` 就是 `mon_shake()` 的**drawn** 对；(b) 这一帧画的是**上一帧的写**（y 与 x 同一条滞后）；(c) 从帧缓冲里**找出敌方 64×64 立绘落在哪个 dy**，在"写入帧还在滞后"时读 0、在"上屏帧"读 5 |
| `move_anim::tests::shake_mon_amp_y_walks_the_same_half_wave_one_frame_late` | `move_anim.rs:6574-6618` | M1017 那支逐帧序列测试的 **y 版**：`amp_x = 0, amp_y = 3` 的 `ShakeMon` 写出 `0 0 3 3 0 0 3 3 0 0 0`、画出 `0 0 0 3 3 0 0 3 3 0 0`，x 全程 0；`ShakeMonInPlace` 的 y 走 `-2 2 2 -2 -2 0` / `0 -2 2 2 -2 -2` |
| `move_anim::tests::shake_mon2_amp_y_mirrors_x_frame_for_frame` | `move_anim.rs:6621-6650` | `amp_x == amp_y` 时两轴**同帧同值**：每一帧 `live.x == live.y`、`drawn.x == drawn.y`、且 `drawn(N) == live(N-1)` |

**"改前会红"的反证**（两条都实测过）：

1. 把 `debug_mon_sprite_offsets()` 的 y 临时清零（= 改前行为）：
   `the_foe_sprite_rides_the_vertical_shake_one_frame_late` 红，报
   `left: (0, 0) right: (0, 5)`，行号是**那次那版**的 `battle.rs:36186`（断言文本
   "the offsets the draw uses are the shake layer's *drawn* pair"，现在落在 `:36188`）。
2. **只**把 §1 表里第 3 行（敌方 resample 的 `+ enemy_sprite_y`）临时关掉（其余四处
   保留）：同一支测试红在**像素断言**上，报
   `assertion left == right failed: …at the drawn y  left: 0  right: 5`
   —— 即这支测试钉的确实是"绘制点把 y 画出去"，而不只是"函数返回了 y"。
   （两次临时改动都当场还原，最终工作树 `git diff` 只有五处 `+ *_sprite_y`。）

---

## 7. 怎么复核（父代理用）

```
cd firered
git diff --stat                      # battle.rs 五处 + 注释、move_anim.rs 只有单测
cargo test -p firered-app --lib      # 1485 / 0 / 10
cargo test -p firered-data --lib     # 320 / 0
python3 scripts/move_animation_differential.py --selftest          # 四层 PASS
python3 scripts/content_regression.py --output /tmp/x-content      # 37/37
python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,battle_move_anim_pound,battle_move_anim_sting,battle_move_anim_watergun,battle_move_anim_growl,battle_move_anim_jumpkick,battle_move_anim_stringshot,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure,battle_throw,battle_oak_page,battle_transition --output /tmp/x-oracle
```

---

## 8. 遗留 / 下一批入口

1. **`AnimTask_TranslateMonElliptical*` 的两行写**（`move_anim.rs:5262` 目前只当帧数）：
   `x2 = Sin(data[5], 宽)`、`y2 = -Cos(data[5], 高) + 高`，收尾清 0
   （`battle_anim_mon_movement.c:351-368`）。端口已有 `trig::sine_table` 与
   `TaskMachine::Fixed` 的寿命账，QUICK_ATTACK 29 帧的窗口也现成；做完 QUICK_ATTACK
   的 `total_px` 才有意义（本片证明"光接 y 通道"对它无效）。**真机脚本里点名这支
   任务的招式共 18 招**（`AnimTask_TranslateMonElliptical[RespectSide]`，全部带非零
   椭圆高）：QUICK_ATTACK / AGILITY / AERIAL_ACE / COUNTER / DOUBLE_EDGE /
   FAINT_ATTACK / OUTRAGE / PETAL_DANCE / ROLLING_KICK / STEEL_WING / STRENGTH /
   SUBMISSION / SWORDS_DANCE / TAIL_WHIP / VITAL_THROW / WHIRLWIND / WING_ATTACK /
   WRAP —— 这一处修完是"一整族招式同时上屏"，性价比比本片高。
2. **Splash 的仿射补偿**（M1020 §3.2 未解）：MUD_SPORT 残余 159123 px 里有一大块是它。
3. **MUD_SPORT 端口 231 帧 vs 真机 232 帧**：M1020 就有的 1 帧差，本片没动。
4. 受击纵抖 `enemy_hit_y/player_hit_y` 在端口恒 0（`battle.rs:3825-3839` 只给 x）；
   本片把**绘制点**接通了，但那条通道的值本身还没建模 —— 真机是否存在"受击纵抖"
   要先量（M583 的注释说它是血条的 x 抖）。
5. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。

---

## 9. 证据清单（`/tmp/m1021/`）

| 路径 | 内容 |
|---|---|
| `oracle_before/`、`oracle_before.log` | 改前那组 15 场景（10:07:20 的 release 二进制），逐张 0 px |
| `oracle_after/`、`oracle_after.log` | 改后同一组，逐张 0 px（strict_ok） |
| `sweep_before/`、`sweep_before.log` | 五招改前（y 通道临时清零），`report.json` 逐帧 px |
| `sweep/`、`sweep.log` | 五招改后（MUD_SPORT 251218→159123 的原始逐帧表） |
| `monprobe/`、`monprobe.log` | 真机 `gSprites` 的 x2/y2 表 + 端口每帧 `battle.anim.off`（§5.2/§5.3/§5.4 的数字） |
| `app_tests_final.log`、`data_tests.log` | 1485 / 320 |
| `content/report.json`、`content.log` | 内容回归 37/37 |
| `selftest.log` | 四层自检 |
| `app_tests.log` | 门控那一趟的 app 单测（1485，与最终源码那次一致） |
