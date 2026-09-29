# M1020 —— 补齐前期缺的 visualtask（第一批：Splash / SmokescreenImpact）

起点 `90a240fd`，改动全部留在工作树（未提交、未 push）。本片把 M1019 冻结的
"缺失 visualtask"清单里最便宜的两个名字落成实现 + 单测，并把**差分数字**量清；

> **一句话结论**：`AnimTask_Splash`、`AnimTask_SmokescreenImpact` 两个名字
> 的 decomp 语义、端口落点、单测都齐了（第 4 层基线从 115 名降到 113 名、
> 556→560 处）；Splash 的 y2 数字与真机逐帧对上了（均值差 10.8 px → 2.7 px），
> 但**像素差分不会动**，原因见 §3.1（端口渲染器丢掉了 y 位移分量，`battle.rs:16243`）。

---

## 1. 每个 task 一节

### 1.1 `AnimTask_Splash`（MUD_SPORT；SPLASH 也用）

**decomp 原文**：`src/battle_anim_effects_2.c:2161-2232`（init + `AnimTask_Splash_Step`），
affine 表 `sSplashEffectAffineAnimCmds`（:525-531：三条 `AFFINEANIMCMD_FRAME`，各 8 帧），
`PrepareAffineAnimInTaskData` / `RunAffineAnimFromTaskData`
（`src/battle_anim_mons.c:1677-1745`）。

* 脚本参数 `[animBattler, hops]`（MUD_SPORT：`createvisualtask AnimTask_Splash, 2, 0, 6`）。
  `hops == 0` 时 **init 自己 `DestroyAnimVisualTask`**，什么都不入队。
* 一个 hop 是 **38 次 body 调用**：
  * case 0（8 帧）：`data[4] += 3; y2 += data[4]` → 3, 6, …, 24；
  * case 1（8 帧）：`y2 += data[4]`（平 24）；
  * case 2（**13** 帧）：`y2 -= 2; data[4] -= 2` 走 12 次，第 13 次 `data[4] == 0` 只切 case；
  * case 3（9 帧）：接着跑 affine，第 9 次读到表的 `END` —— `RunAffineAnimFromTaskData`
    的 END 分支 `y2 = 0`，然后 `--data[2]`：没了就 `DestroyAnimVisualTask`，
    否则 `PrepareAffineAnimInTaskData` + `data[1] = 0` 重开一轮。
* `y2` 就是 `ShakeMon` 家族写的那个字段（`gSprites[gBattlerSpriteIds[]].y2`）。
* **一个不能照抄的语义（§3.2）**：case 0/1/3 里每次都先跑
  `RunAffineAnimFromTaskData`，而它内部的 `SetBattlerSpriteYOffsetFromYScale`
  （`battle_anim_mons.c:1218-1228`）是 **set** y2（不是 add），所以真机的 y2 序列
  = 跳的幅度 **+ 一个几像素的仿射补偿**，不是累加。

**端口落点**：`crates/firered-app/src/move_anim.rs`
* `struct SplashMon` + `impl`（`SplashMon::new/run_affine/step/lifetime`，约 :2050-2185）；
* `TaskMachine::Splash(SplashMon)`（枚举 + `step` 分派）；
* `cmd_createvisualtask` 的新分支（`name == "AnimTask_Splash"`）：`0 hops` 直接
  `pc += 1` 返回；否则取 `shake_slot(ShakeKind::Mon, args[0])`、**在创建帧跑一次 body**
  （对应 ROM 创建帧的 `RunTasks` 那一趟），再 push，`lifetime = 38 × hops`。

**单测**（2 支，名字带 task 名）：
* `anim_task_splash_walks_mud_sports_y2` —— 两轮 hop 的**全部 76 个 y2 值**（`live_mon_shake`）
  逐帧钉死，并断言动画正好在 76 帧收工。
* `anim_task_splash_ends_after_the_last_hop` —— 6 hops = **228 帧**、最后一个 END 把 y2 清零、
  任务消失；另测 `hops = 0` 不入队、不动 y2。

**差分数字（真机 vs 端口，`/tmp/m1020/probe*`）**：真机 `monsprites` 探针把
攻击方 sprite 的 `y2` 逐帧读出来（一个 38 帧循环），端口侧 `--monprobe` 的
`battle.anim.shake` 是同一字段：

| 口径（38 帧一个 hop） | 改前（端口恒 0） | 改后（端口 = 跳的幅度） |
|---|---|---|
| 与真机 y2 的平均差 | **10.82 px** | **2.71 px** |
| 最大差 | **26 px** | **5 px** |
| 完全相同的帧 | 0/38 | 6/38 |

逐帧（真机 / 端口）：`3/3 7/6 10/9 13/12 17/15 20/18 23/21 26/24 | 26/24 25/24
24/24 24/24 23/24 22/24 21/24 19/24 | 17/22 15/20 … -5/0 | -5/0 … 0/0`（残留就是
§3.2 的仿射补偿，端口不缩放 battler 立绘，读作 0）。**相位（各 chunk 的边界）与真机逐帧一致。**

**整支动画的帧数**：端口 177 → **231**，真机 **232**（M1019 之前量到的是"≥200"，
这次 `--frames 240` 才看到真机的尾巴）—— 差 1 帧，之前差 55 帧。

### 1.2 `AnimTask_SmokescreenImpact`（SMOKESCREEN）

**decomp 原文**：`src/battle_anim_effects_3.c:1199-1207` + `src/battle_anim_smokescreen.c:131-197`
（`SmokescreenImpact`：四个 16×16 象限 sprite 在目标中心 +8/+8 的 ±16 上，各播 3×4 帧的
表，`sprite->animEnded` 时自己销毁 —— 13 次回调；外加一个隐形记账 sprite）。

* init 调 `SmokescreenImpact(...)` 后**同一个回调里就 `DestroyAnimVisualTask`**：
  它**从不**挂 `waitforvisualfinish`（SMOKESCREEN 脚本紧接着 `delay 2` 正说明这点）。
* 五个 sprite **都不进** `gAnimVisualTaskCount`（`CreateSprite` /
  `CreateInvisibleSpriteWithCallback` 都不加），所以 spawn 帧的计数净零。

**端口落点**：`cmd_createvisualtask` 的 `name == "AnimTask_SmokescreenImpact"` 分支：
`pc += 1; return;` —— **不入队任何 task、不 spawn 任何 sprite**（理由见 §3.3）。
分支上方的 doc 注释记下了 ROM 的四个象限与 13 帧寿命。

**单测**：`anim_task_smokescreen_impact_leaves_the_count_alone` —— 创建帧
`visual_tasks` 为空、`counted_sprite_alive()` 为假、没有 spawn 那个模板的 sprite，
且后 20 帧一直如此（= ROM 的计数净零）。

**差分数字**：SMOKESCREEN 端口 112 帧 / 真机 123 帧、总差 **60769 px**，
改后**一字不变**（`/tmp/m1020/sweep_before` vs `sweep_after`）—— 即
"清掉幽灵任务等待"在这一招上**不改变帧数与像素**（12 个黑烟 sprite 的寿命本来就更长，
`waitforvisualfinish` 等的一直是它们）。这一支的价值在"名字不再缺失 + 语义/单测",
**不是**像素。

---

## 2. 门控（全部在改后重跑）

| 门 | 命令 | 结果 |
|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1482 passed / 0 failed / 10 ignored**（基线 1479 + 本片 3 支） |
| 单测 data | `cargo test -p firered-data --lib` | **320 passed / 0 failed**（基线 320） |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全绿**；第 4 层 `560 sites implemented, 171 missing / 113 names`（基线 556 / 175 / 115），并打出 `2 name(s) since implemented: AnimTask_SmokescreenImpact,AnimTask_Splash`（**基线文件未改**） |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1020/content` | **37/37 pass** |
| 招式差分 | `python3 scripts/move_anim_sweep.py --moves MUD_SPORT,SMOKESCREEN,QUICK_ATTACK --frames 240 --states /tmp/m1017/sweep_final/states --output /tmp/m1020/sweep_{before,after}` | 见 §2.1（真机侧串行，两次各 ~15 / ~36 秒） |
| 视觉 oracle（单场景） | 见 §4 遗留 —— 未跑 | — |
| **电池（21 阶段，最终源码）** | `bash scripts/battery.sh --out /tmp/m1020/battery` | **全部阶段 PASS**、**54 分 16 秒**；`oracle` 909 s（**79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 1712 s（**16/16、452 战 / 17 白屏**，与前几片同一组数字）、`move_anim` **四层**自检 PASS；证据 `/tmp/m1020/battery/`、日志 `/tmp/m1020/battery-run.log` |

### 2.1 差分表（改前 / 改后，同一批真机帧）

| 招式 | 真机帧 | 端口帧 改前→改后 | 对比帧数 改前→改后 | 最差帧 px 改前→改后 | 总和 px 改前→改后 |
|---|---|---|---|---|---|
| MUD_SPORT | 232 | **177 → 231** | 177 → 231 | 1994@rom133 → 1994@rom133 | 210280（前 177 帧同窗）→ 210280 |
| SMOKESCREEN | 123 | 112 → 112 | 112 → 112 | 1352@rom111 → 1352@rom111 | 60769 → 60769 |
| QUICK_ATTACK | 29 | 29 → 29 | 28 → 28 | 2525@rom11 → 2525@rom11 | 28994 → 28994 |

**像素为什么一个数都没动**：§3.1。数字侧确实动了：MUD_SPORT 的 y2 序列（§1.1 表）
与端口动画长度（177→231 vs 真机 232）。

---

## 3. 踩到的坑 / 与作业单预期不符的地方

### 3.1 端口渲染器**画 x 位移、丢 y 位移**（本片最主要的发现）

`crates/firered-app/src/battle.rs:16243-16246`：

```rust
let (enemy_sprite_x, enemy_sprite_y, player_sprite_x, player_sprite_y) =
    self.debug_mon_sprite_offsets();
```

`enemy_sprite_y` / `player_sprite_y` **在整个文件里只出现在这一行**（`grep -n
"enemy_sprite_y\|player_sprite_y" battle.rs` → 只有 16243），立绘的绘制点用的是
`*_sprite_x`（:16378/:16413/:16472/:16483/:16641/:16655）。也就是说：
`debug_mon_sprite_offsets()`（= 走位 + 受击抖 + `ShakeMon` 家族 + `Splash` 的 y2）
的**纵向分量根本没有上屏**。

* 后果：MUD_SPORT 的端口截图**逐字节不变**（我直接比过
  `sweep_before/ours/MUD_SPORT_f010/020/040.png` → `identical`），尽管
  `battle.anim.shake/off` 已经按真机的 y2 在动。
* 这是**既有的**缺口（M1017 的抖动是靠 `--monprobe` 的**数字**钉的，从没被像素验过；
  受击抖的 `enemy_hit_y` 同样被丢）。**本片没有改 `battle.rs`**：改它会把
  `battle_turn` / `battle_anim*` 这些已冻结的像素场景一起改掉（受击纵向抖动、
  `TranslateMonElliptical` 的 y2 都会上屏），风险不是本片能承担的范围。
* **下一批入口（一行级）**：把 `*_sprite_y` 加到那几处绘制点，然后重跑
  `battle_move_anim_earthquake*`、`battle_turn`、`battle_move_anim` 与
  `move_anim_sweep --moves MUD_SPORT,QUICK_ATTACK`；预期 MUD_SPORT 的
  `total_px` 大幅下降（y2 已经对了），QUICK_ATTACK 的椭圆位移 y 也会一起变对。
  若是"某场景反而变差"，那就是端口 y 通道本身还有别的错（`drawn_offsets` 与
  `drawn_shakes` 的**一帧 OAM 滞后**在两条通道上是分开维护的，`battle.rs` 只按
  x 混用）。

### 3.2 Splash 的 y2 不是累加：`SetBattlerSpriteYOffsetFromYScale` 会 **set** y2

第一版按"`y2 += data[4]` 一直加"算，得到 case 0 结束就 +108、case 1 结束 +300 ——
真机探针的 y2 一个数都不超过 26。真机序列（MUD_SPORT，攻击方 sprite，38 帧循环）：

```
f4…: 3 7 10 13 17 20 23 26 | 26 25 24 24 23 22 21 19 | 17 15 … -5 | -5 -4 … 0 | (3 帧 0)
```

原因：case 0/1/3 每帧先跑 `RunAffineAnimFromTaskData`，它内部
`SetBattlerSpriteYOffsetFromYScale` 是 **`y2 = (var - var2) / 2`**（var =
`MON_PIC_HEIGHT - GetBattlerYDelta*2`，var2 = `(var<<8) / gOamMatrices[m].d`），
把上一帧的累加**洗掉**；之后的 `+= data[4]` 落在补偿值上。所以真机 y2 = 跳的幅度 + 补偿。
端口不缩放 battler 立绘 ⇒ 补偿读作 0 ⇒ 端口序列就是跳的幅度（§1.1 表，差 ≤5 px）。
**没有**照抄补偿：我拟合过 `d = 0x10000/yScale` 的写法，24 个采样点里只有 22 个对得上
（最接近的一组还要把仿射的 yScale 取反、y_offset 取 12 而不是数值表里的 10），
说明真机那个 `gOamMatrices[m].d` 走的不是端口 `ConvertScaleParam` 这条直路
（很可能 battler 的 matrixNum 是与血条共用的那个矩阵）。**要复现补偿，得先量清
matrixNum 的归属**，别照公式硬写。

### 3.3 SmokescreenImpact 的四个象限：资产表里没有这张表

`gSmokescreenImpactSpriteTemplate` 的 sheet 走 `LoadCompressedSpriteSheetUsingHeap`
（`battle_anim_smokescreen.c:15-23`，tag `TAG_SMOKESCREEN`），**不在**
`gBattleAnimPicTable` 里，所以 `scripts/gen_move_anim_sprites.py` 生成的
`assets/move_anim_sprites.json`（312 个模板）里没有它。

我先按"照 ROM spawn"实现了一版（4 个 13 帧 sprite、`counted=false`），量到
**SMOKESCREEN 的差从 60769 涨到 60921（+152 px）**——渲染器对无表模板会画
占位"mote"（`battle.rs:16862-16879`）。因为这四个 sprite **不进计数**（对帧数、
对 `waitforvisualfinish` 一律无影响），多出来的只有占位像素，于是改成
"不 spawn，注释 + 笔记记下"。**下一批入口**：把这张 on-demand sheet 纳入
`gen_move_anim_sprites.py`（或单独生成一张 tag），再把它 spawn 出来。

### 3.4 第 1 层（Python 重算）必须同步

`move_animation_differential.py` 里的 `PyInterpreter` 是**独立实现**：加了 Rust 实现
却没同步 Python 时，第 1 层立刻红（MUD_SPORT rust=231 / python=177，SKETCH 与
SPLASH 各差一截）。已按同一口径补：
`AnimTask_Splash → ["fixed", 38*hops - 1, 0]`（创建帧那一次由 Rust 自己跑，入队的是剩下
的 227 次）、`AnimTask_SmokescreenImpact → (None, 0)`。第 1 层回到
`356 moves, frames + SFX identical`。**清单里其它名字若也要实现，记得改两处。**

### 3.5 `tick()` 在动画 `end` 之后不再推进 sprite

写单测时踩到：脚本 `end`（`active = false`）之后 `MoveAnim::tick` 直接早退，
sprite 的寿命就冻在那里。测 sprite 寿命的脚本要留够 `delay` 让动画活着
（`AnimTask_SmokescreenImpact` 那支最后改成 `delay 20`）。真机上这些不计数的
sprite 会在 `end` 之后继续播完 —— 端口这一处差异记为**已知近似**（本片没动）。

### 3.6 QUICK_ATTACK（`AnimTask_TraceMonBlended`）—— 本片**没做**，留给下一批

decomp 已读清（`src/battle_anim_utility_funcs.c:230-283`）：`data[0]=args[0]`（battler）、
`data[2]=args[1]`（间隔）、`data[3]=args[2]`（拖影寿命）、`data[4]=args[3]`（个数）；
每 `args[1]` 帧 `CloneBattlerSpriteWithBlend(args[0])` 克隆一次、`data[5]++`，
`data[4]` 减到 0 且 `data[5] == 0`（最后一个克隆死掉）时才
`DestroyAnimVisualTask`。**没做的原因**：克隆是**battler 立绘本体**的副本
（`CloneBattlerSpriteWithBlend` = 整个 `gSprites[]` 结构复制 + `ST_OAM_OBJ_BLEND`），
端口没有"画一份立绘"的 sprite 通道；而 QUICK_ATTACK 现在 29 帧 vs 真机 29 帧、总差
28994 px，贸然加一个更长的任务生命期只会把帧数推向错的一侧。**下一批入口**：
先做 §3.1 的 y 通道（或一个"立绘副本" sprite kind），再实现它。

---

## 4. 遗留 / 下一批入口（按性价比）

1. **`battle.rs` 的 y 位移上屏**（一行级，收益最大）：见 §3.1。做完 MUD_SPORT 的
   像素差分才有意义；顺带修受击纵向抖与 `TranslateMonElliptical` 的 y。
2. **`AnimTask_TraceMonBlended`**（QUICK_ATTACK / AGILITY / AERIAL_ACE）：需要一个
   "立绘副本" sprite kind；语义见 §3.6。
3. **SmokescreenImpact 的四个象限**：见 §3.3（资产管线）。
4. **Splash 的仿射补偿**：见 §3.2（要先量 `matrixNum` 的归属）。
5. 清单里剩下的名字（M1019 的 113 名）里，下一档便宜的：
   `AnimTask_AnimateGustTornadoPalette`（GUST，调色板循环，端口有 blend 通道）、
   `AnimTask_RotateMonToSideAndRestore`（PECK，同样卡在"立绘旋转"上，
   与 §3.1 的 y 通道是同一类"battler 立绘的变换没上屏"问题）。

## 5. 证据清单（`/tmp/m1020/`）

| 路径 | 内容 |
|---|---|
| `sweep_before/`、`sweep_before.log` | 改前逐招差分（真机 PNG + 端口 PNG + `report.json`） |
| `sweep_after/`、`sweep_after.log` | 改后同一批（`--frames 240`，真机 232/123/29 帧） |
| `probe/`、`probe.log` | 真机 `monsprites` 逐帧 sprite 表（`rom/*.sprites.tsv`）—— Splash 的 y2 真值 |
| `probe_port/`、`probe_port.log` | 端口侧同一批帧的 `battle.anim.shake/off`（Splash 的 y2 端口值） |
| `content/`、`content_regression` 输出 | 37/37 |
| `tests_final.log` | 两包单测的收尾输出（1482 / 320） |

未跑：`visual_oracle.py` 的单场景（父代理要求全量由它自己跑；本片的像素结论
被 §3.1 挡住，跑单场景也只能看到"MUD_SPORT 不变"——已在 §3.1 给出直接的文件级证据）。
