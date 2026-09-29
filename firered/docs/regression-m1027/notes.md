# M1027 —— 前期缺的 visualtask（第二批：4 个名字）

起点 `4e8ce86c`（M1026 的提交）。改动全部留在工作树（未提交、未 push）。

> **一句话结论**：第 4 层把 4 个名字从缺失表里拿掉（`576 处实现 / 155 缺失 / 109 名`，
> 基线 556/175/115），第 1 层 356 招的 Rust/Python 逐招对上。差分上 **PECK 是干净的一招**
> （总差 9929 → 8906，−10.3%，且端口写出的 y2 序列 `2 4 7 4 2` 与真机探针**逐值相同**）；
> **ROCK_TOMB 的地形晃动的 18 帧（rom 8–25）从 655/666 px 变成逐像素 0**
> （那正是这一片新写的那个 register），但同一次改动把脚本的节奏改对了以后，**同一招里
> 落石那几帧的相位跟着移了一格**（净 −12 400 px 里大部分其实是端口尾巴短了 7 帧不再参与比较，
> 见 §3.3）；ENCORE 与 WATER_SPORT 一字不变（前者端口不画窗口，后者本片没做）。

---

## 1. 每个 task 一节

### 1.1 `AnimTask_ShakeBattleTerrain`（ROCK_TOMB / BLAST_BURN / HYPER_VOICE）

**decomp 原文**：`src/battle_anim_normal.c:852-905`（`tXOffset` 那一组宏 + init + `_Step`）。
脚本参数 `[xOffset, yOffset, numShakes, shakeDelay]`（ROCK_TOMB 的两组：
开局 `2,0,10,1`，落石之间的四次 `0,2,3,1`）。

* init 把 `gBattle_BG3_X = args[0]`、`gBattle_BG3_Y = args[1]` **直接写掉**，
  `tTimer = tShakeDelay`，然后**自己调一次 `func(taskId)`**（`normal.c:873-874`）；
* body：`tTimer != 0` 就 `tTimer--`；否就翻两个 register——X 在 `+xOffset`（init 留下的值）
  与 `-xOffset` 之间翻，Y 在 `+yOffset` 与 `0` 之间翻（所以地形只能被**往下**推）——
  再把 `tTimer` 装满、`--tNumShakes`；减到 0 的那一次把两个 register 清零并
  `DestroyAnimVisualTask`。

**端口落点**：`crates/firered-app/src/move_anim.rs`
* `struct ShakeBattleTerrain` + `impl`（`new` = init 含它自己那一次体调用、`step`、`lifetime`）；
* `TaskMachine::ShakeBattleTerrain(..)`（枚举 + `step` 分派）；
* `cmd_createvisualtask` 的新分支：`new(&argv)` 之后再跑一次 `step()`（= 创建帧的
  `RunTasks` 那一趟），被这一趟打死就不入队（`numShakes == 0` 时才可能）；
* `MoveAnim::terrain_x()` 扩成**两个写入者**（`HorizontalShake{Terrain}` 与新任务的
  `bg3_x`，"列表里最后一个写的人赢" = ROM 的单一全局），新增 `MoveAnim::terrain_y()`
  （**渲染器还不用它**，见 §3.2），`game.rs` 的 `battle.anim` 探针多一个 `terrain_y` 字段。

**单测**（1 支，名字带 task 名）：
`anim_task_shake_battle_terrain_toggles_and_restores` —— 第一支 `[2,0,10,1]`：
创建帧就已经翻过（−2），之后每两帧 ±2 共九次可见，第十次在**同一帧**清 0 并自毁
（19 帧）；`yOffset = 0` 时纵向寄存器一动不动。第二支 `[0,2,3,1]`：
`y` 走 `2 → -2 → 0 → 0`（第三次翻的同时清零）；`x` 全 0。

**差分数字（真机 vs 端口，`--moves … --frames 240`）**：

| 口径 | 改前 | 改后 |
|---|---|---|
| 地形第一次晃动的 18 帧（rom 8–25） | 每帧 655/666 px | **每帧 0 px**（逐像素相同） |
| 总差（工具口径，`--align 1`） | 368 214 | **355 814（−12 400）** |
| 端口帧数 / 真机 | 166 / 173 | 159 / 173 |

端口那一侧的逐帧 register（`--monprobe` 的 `monprobe_port`，本片新读）：

```
port frame : 5 6 |  7  8   9 10  11 12 … 23 24 | 25 26 27 …
terrain_x  : 0 0 | -2 -2  +2 +2  -2 -2 … -2 -2 |  0  0  0 …
terrain_y  : 0 0 |  0  0   0  0   0  0 …  0  0 |  0  0  0 …   (35-36 起出现 -2，见下)
```

与**真机**（用像素反推：±2 的位移会让那一帧差 655/666 px，0 就说明 register 是 0）
逐帧对上：真机 `rom 8–25` 有位移、`26` 回 0，端口 `port 7–24` 有位移、`25` 回 0 ——
正是本工具 `--align 1` 的那一格（rom j ↔ port j−1）。**相位与长度都逐帧对上了。**

### 1.2 `AnimTask_RotateMonToSideAndRestore`（PECK）

**decomp 原文**：`src/battle_anim_mon_movement.c:812-860`（init）+ `:863-891`（`_Step`），
补偿函数 `src/battle_anim_mons.c:1233-1242`（`SetBattlerSpriteYOffsetFromRotation`）、
`:1208-1220`（`PrepareBattlerSpriteForRotScale`）。PECK 的脚本参数
`[3, -768, ANIM_TARGET, 2]`。

* init：`PrepareBattlerSpriteForRotScale(spriteId, 0)`（借**血条**的 `matrixNum`），
  `data[2] = args[0]`（一条腿几帧），被点名的那只怪不在玩家侧就把 `args[1]` 取负，
  `data[3] = (args[3] != 1) ? 0 : args[0]*args[1]`，`data[4] = args[1]`，`data[6] = args[3]`，
  `data[7] = 1`（**这里写死 1**，于是 `data[3]`/`data[4]` 一律再取一次负）。
  init **不**调 `func(taskId)`；
* body：`data[3] += data[4]` → `SetSpriteRotScale(sprite, 0x100, 0x100, data[3])` →
  `SetBattlerSpriteYOffsetFromRotation`（`y2 = |matrix.c| >> 3`，而 `c = -(0x100*sin)>>8`
  ⇒ `y2 = |Sin(rot >> 8, 256)| >> 3`）；`++data[1] >= data[2]` 时按
  `data[6]`（2 → 掉头把 `data[4]` 取负、`data[6] = 1`；1 → `ResetSpriteRotScale` + 自毁）
  收尾。PECK 因此是 **3 + 3 = 6 次调用**，rotation 走 `-768 -1536 -2304 -1536 -768 0`。

**端口落点**：`move_anim.rs` 的 `struct RotateMonToSide` + `impl`、
`TaskMachine::RotateMonToSide(..)`、`cmd_createvisualtask` 的新分支、
`MoveAnim::mon_rotation()`（rotation 的探针：`Some((slot, rot))`）。
`y2` 写进 M1017 那条共享的每 sprite 偏移（`shakes[slot][1]`），rotation 存在任务里。

**单测**：`anim_task_rotate_mon_to_side_walks_pecks_rotation` —— PECK 的两条腿：
`y2 = 2 4 7 4 2`（**与真机探针逐值相同**）+ `mon_rotation = -768 -1536 -2304 -1536 -768`
+ 第六次调用把 `y2` 与 rotation 一起归零、任务消失、脚本 6 帧收工；
第二段测**镜像**：同一支任务换成"被点名的怪在玩家侧"（`args[1]` 不取负），
rotation 序列变成 `+768 +1536 +2304 +1536 +768`，而 `y2` 因为取绝对值仍是 `2 4 7 4 2`
（真机的正弦表 `-19 -38 -56` ↔ `+19 +38 +56`，幅值相同）。

**差分数字**：真机探针（`--monprobe PECK`，`/tmp/m1027/monprobe_{before,after}/`）
读攻方/目标 sprite 的 `gSprites[].y2`：

```
真机  slot 22 & slot 8 :  f4:2  f5:4  f6:7  f7:4  f8:2   (f9 起 0，任务已自毁)
端口改前              :  全 0（这一支根本没实现，回落到 Fixed 的 25 帧）
端口改后              :  f4:2  f5:4  f6:7  f7:4  f8:2   f9:0
```

**逐值相同**（两个 base 各两个 slot 都一样）。像素上：

| 口径 | 改前 | 改后 |
|---|---|---|
| 总差 | 9 929 | **8 906（−1 023，−10.3%）** |
| 变好的帧 / 变坏的帧 | — | 5 / **0**（f6–f10 各 −198…−213 px） |
| 端口帧数 / 真机 | 30 / 30 | 30 / 30 |

端口自己那 5 帧（`sweep_before/ours` vs `sweep_after/ours` 的 `PECK_f005..f009`）
各有 427–607 px 变了，bbox 都是 `(167,36)-(198,74)` = 目标立绘那一块 —— 就是 `y2` 补偿
上屏的结果（M1020 §3.1 那条"y 分量没上屏"的缺口**后来已经补上**，`battle.rs:16418/16477/
16489/16646/16660` 现在都在用 `*_sprite_y`）。剩下的差是**旋转本身**：端口把立绘当平铺画，
`SetSpriteRotScale` 的 −12.6°…+12.6° 没有渲染通道（§3.4）。

### 1.3 `AnimTask_ElectricBolt`（THUNDER_SHOCK / THUNDER_WAVE / THUNDERBOLT）

**decomp 原文**：`src/battle_anim_electric.c:662-744`（init + `_Step`），
分段 sprite 的模板在 `:217-226`（`sElectricBoltSegmentSpriteTemplate`，tag `ANIM_TAG_SPARK`，
callback `AnimElectricBoltSegment` `:659` 一带，15 次回调后自毁）。脚本参数
`[xOffset, yOffset, tall]`。

* init 只把 `data[0]/data[1]` 停在**目标中心 + 偏移**上、`data[2] = tall`；
* body：`data[10]` 从 0 走到 10，一次调用一帧：
  * 偶数状态（0/2/4/6/8）各造 **一个**分段 sprite，位置 `y + 16*(data[10]/2+1)`
    —— 五段叠成一根向下的闪电；
  * `data[10] == 10` 直接自毁（这一帧不造 sprite）。
* 那五段是 `CreateSprite` 造的，**不进** `gAnimVisualTaskCount`（既不压
  `waitforvisualfinish`，也不改任务自己的 11 帧寿命）。

**端口落点**：`struct ElectricBolt` + `TaskMachine::ElectricBolt(..)` + 分支。
**只落账**：11 次调用 / 10 帧（改前回落的 25 帧），**不 spawn** 那五段 ——
模板是文件级 static、不在 `gBattleAnimPicTable` 里，端口资产表没有它的 sheet，
按 M1020 §3.3 的教训（无表模板会画占位 mote，SMOKESCREEN 上实测 +152 px）不硬造。

**单测**：`anim_task_electric_bolt_runs_eleven_calls` —— 前 10 帧任务一直在，
第 11 帧（`data[10] == 10`）自毁、脚本随之 `end`，`sprites()` 为空。

**差分数字**：总差 2 658 704 → **2 658 645（−59，≈0）**；变好 9 帧（−224）、
变坏 5 帧（+165）—— 端口帧数 147 → 146（真机 147）。原因：THUNDER_SHOCK 的脚本在
`createvisualtask AnimTask_ElectricBolt` **之后没有** `waitforvisualfinish`，所以这一支
只影响 `end` 那一道闸与后面 `call ElectricityEffect` 的节拍，11 帧 vs 25 帧的差在整招里
被别的门（`BlendBattleAnimPal` 的 fade、SE 排空）淹掉。**这一支的价值是名字与语义，
不是像素**（和 M1020 的 SmokescreenImpact 同一类）。

### 1.4 `AnimTask_CreateSpotlight`（ENCORE / FLATTER）

**decomp 原文**：`src/battle_anim_effects_3.c:1653-1682`。非比赛分支：
`WININ = WIN0_BG_ALL|OBJ|CLR|WIN1_BG_ALL|OBJ`、`gBattle_WIN1H = WIN_RANGE(0, 240)`、
`gBattle_WIN1V = WIN_RANGE(120, 160)`、`SetGpuReg(WIN1H/WIN1V)`、
`SetGpuRegBits(DISPCNT, DISPCNT_WIN1_ON)`，**同一个回调里 `DestroyAnimVisualTask`**。
比赛分支是另一段 `152..240` 的窗口。

**端口落点**：`cmd_createvisualtask` 里与 `AnimTask_RemoveSpotlight` 同一族的
"自毁助手"分支（`pc += 1; return;`，什么都不入队），带一段注释记下 ROM 的窗口寄存器。

**单测**：`anim_task_create_spotlight_leaves_the_count_alone` —— 创建帧
`visual_tasks` 空、没有计数 sprite、`waitforvisualfinish` 一帧都不等
（脚本 1 + `delay 16` + `end` = 19 帧收工）。

**差分数字**：ENCORE 的 `total_px` 与端口帧数**一字不变**（161 400 / 216）。
原因是端口**不画窗口平面**：这一支在真机上把 120–160 那条带子交给 WIN1，
端口两层立绘/场地都是自己 blit 的，没有 window 概念 —— 和 M1020 §1.2 一样，
价值在"名字不再缺失 + 语义/单测"，不在像素。**注意**：ENCORE 的
`createvisualtask AnimTask_CreateSpotlight` 后面紧跟 `waitforvisualfinish`，所以
改前那 25 帧是被 `AnimTask_HardwarePaletteFade`（`248,3,0,10,0` = 30 帧）盖住的，
改后没有多出来的空等 —— 端口帧数因此不动。

---

## 2. 门控（全部在改后重跑）

| 门 | 命令 | 结果 |
|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1495 passed / 0 failed / 10 ignored**（基线 1491 + 本片 4 支） |
| 单测 data | `cargo test -p firered-data --lib` | **321 passed / 0 failed**（基线 321） |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**；第 1 层 `356 moves, frames + SFX identical`；第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves) — baseline 2026-09-29: 556 impl / 175 miss / 115 names`，并打出 `6 name(s) since implemented: AnimTask_CreateSpotlight,AnimTask_ElectricBolt,AnimTask_RotateMonToSideAndRestore,AnimTask_ShakeBattleTerrain,AnimTask_SmokescreenImpact,AnimTask_Splash`（**基线文件未改**） |
| 招式差分 | `move_anim_sweep.py --moves ENCORE,ROCK_TOMB,PECK,THUNDER_SHOCK,WATER_SPORT --frames 240 --states /tmp/m1027/sweep_before/states --output /tmp/m1027/sweep_{before,after}` | 见 §1 各节 / §3.3（真机侧串行，两趟 24 s / 42 s） |
| 真机 sprite 探针 | `move_anim_sweep.py --monprobe --moves PECK,ROCK_TOMB --frames 40 …` | PECK 的 `y2` 真值（§1.2）；ROCK_TOMB 的端口 `terrain_x/y` 逐帧（§1.1） |
| 视觉 oracle（15 场景） | `visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim{,_pound,_sting,_watergun,_growl,_jumpkick,_stringshot,_earthquake,_earthquake_terrain,_fissure},battle_throw,battle_oak_page,battle_transition` | **15/15 逐张 0 px**、`strict_ok`/`calibration_ok` 都 true（见 §2.1） |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1027/content` | **37/37 pass**（见 §2.1） |
| **电池** | 父代理复核跑（本片源码） | **全部阶段 PASS、29 分 35 秒**；`oracle` 900 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 279 s / **16/16**、`move_anim` 四层 PASS。证据 `/tmp/m1027/battery/`，日志 `/tmp/m1027/battery-run.log` |

**阈值/断言一个都没放宽**，`--align` 用默认，基线文件没动，"变差"的帧照原样写在 §3.3。

### 2.1 oracle / 内容回归

* **视觉 oracle（15 场景）**：`/tmp/m1027/oracle/report.json`（最终源码那一趟在
  `oracle_final/`）—— **15/15 逐张 0 px**、`strict_ok=true`、`calibration_ok=true`
  （`rom_self_zero 0` / `ours_self_zero 0` / `injection_detected 64 px`），
  188 s。这一组里没有 ROCK_TOMB/PECK/ENCORE/THUNDER_SHOCK/WATER_SPORT 任何一招
  （15 张是 bedroom/battle_turn/battle_move_anim{,_pound,_sting,_watergun,_growl,
  _jumpkick,_stringshot,_earthquake,_earthquake_terrain,_fissure}/battle_throw/
  battle_oak_page/battle_transition），所以"逐张 0 px"是**预期**而不是"没生效"。
* **内容回归**：`37/37 pass`（`/tmp/m1027/content/report.json`，
  `calibration: false` 是这条工具自己的既有字段含义，不是本片的失败）。

---

## 3. 踩到的坑 / 与作业单预期不符的地方

### 3.1 "创建帧跑几次体"是这一片唯一真正难判的语义，用像素判

ROCK_TOMB 的第一支 `[2,0,10,1]` 的相位给了答案：**创建帧跑两次体**（init 自己那一次 +
同帧 `RunTasks` 那一次），第二次就是那次翻 register。端口现在的写法：

* init 自己调 `func(taskId)` 的（ShakeMon 家族、Splash、**ShakeBattleTerrain**）→
  `new()` 里跑第一次、`cmd_createvisualtask` 里再跑一次；
* init **不**调、但第一次体调用就写东西的（**RotateMonToSideAndRestore**、**ElectricBolt**）
  → `new()` 不跑，`cmd_createvisualtask` 跑那一次（= ROM 的 `RunTasks` 趟）；
* init 不调、且第一次调用是**空操作**的（`AnimTask_HorizontalShake`，`++tDelay > 1`
  之前什么都不写）→ 端口一次都不跑，屏上结果与 ROM 相同（M881 的两个 0-px oracle 帧）。

判据是像素：ROCK_TOMB 的 18 帧在"创建帧两次体"的写法下**逐像素 0**；
RotateMon 的 `y2` 序列在"创建帧一次体"的写法下与真机探针**逐值相同**。

### 3.2 纵向那条通道（`gBattle_BG3_Y`）还没有渲染器

端口的地形资产是 **272×160**（`assets/battle_terrain/index.json`：只有左右各 16 px 的
余量），`blit_bg` 也只做水平位移。所以 `AnimTask_ShakeBattleTerrain` 的 y 半边
**数字对、画面上没有**（ROCK_TOMB 的四次 `0,2,3,1` 因此一点像素都动不了）。
这一条与 `battle.rs:16125-16140` 的注释是同一件事。**下一批入口**：把
`terrain.bin` 加出上下各若干行的余量（生成侧），`blit_bg` 加 `dy`，
再把 `terrain_y()` 接上去；ROCK_TOMB/HYPER_VOICE/BLAST_BURN 的 y 晃动才有像素可比。

### 3.3 ROCK_TOMB：地形对了，落石的相位跟着移了一格（净差里有一半是尾巴）

`move_anim_sweep.py` 的逐帧账（`/tmp/m1027/sweep_{before,after}/report.json`）：

| 口径 | 改前 | 改后 |
|---|---|---|
| 总差 | 368 214 | 355 814（−12 400，−3.4%） |
| 变好的帧 / 变坏的帧 | — | 48 / 52（−18 029 / +16 282） |
| 端口帧数 | 166 | **159**（真机 173） |

* **真正变好的是任务自己驱动的 18 帧**（rom 8–25：655/666 → 0，约 −11 970 px）；
* 端口尾巴短了 7 帧（166 → 159），那 7 帧（改前 2 058/1 905/727/2 000…）**不再参与比较**，
  总差里约有 10 600 px 是这一笔 —— 也就是说"总差下降"里不全是变好；
* 变坏的 52 帧全在**落石**那几个窗口（rom 46–56 / 66–76 / 86–96 / 111–122，
  每帧 +444 或 +888，bbox 都是 `(144..209, 45..74)` 那 25×23 px = 一块石头）。
  机制：改前那一支没实现，回落成 **25 帧**的 `Fixed`，比真机（19 帧）**多按住脚本
  7 帧**，落石的 `createsprite` 也跟着晚 7 帧；这一片的正确长度一上去，
  石头就提前了 7 帧 —— 而石头的落点本来就有端口自己的近似（`gRockTombRockSpriteTemplate`
  的弧线），**改前的"对齐"是两个错互相抵消**。留下的是"落石的相位 + `waitforvisualfinish`
  的两帧轮询节奏"这条既有账（§4.3）。

**没有**为了让总数好看去回调任务长度：18 帧逐像素 0 是硬证据，石头那一侧记在这里。

### 3.4 PECK 剩下的那部分差是"立绘旋转"没有渲染通道

端口的立绘是平铺 blit（`battle.rs` 的 `*_sprite_x/y` + `debug_mon_sprite_offsets`），
`SetSpriteRotScale(0x100,0x100,rot)` 那一下没有对应物，`PrepareBattlerSpriteForRotScale`
借的**血条 `matrixNum`** 端口里也没有（M1020 §3.2 关于 `matrixNum` 归属的疑问在这里又出现
一次：真机 `SetBattlerSpriteYOffsetFromRotation` 读的就是 `healthBoxesData[].matrixNum`）。
所以 PECK 的 8 906 px 里，剩下的就是 ±12.6° 的旋转本身。**要动 `battle.rs` 的立绘通道，
先停下写设计**（作业单的边界），这一片没碰。

### 3.5 THUNDER_SHOCK 的闪电分段没有资产

`sElectricBoltSegmentSpriteTemplate` 是文件级 static（tag `ANIM_TAG_SPARK`），
**不在** `gBattleAnimPicTable` 里 ⇒ `assets/move_anim_sprites.json` 的 312 个模板里没有它
（和 M1020 §3.3 的 SMOKESCREEN 四象限同一类）。本片只落账、不 spawn：
spawn 会画五段占位 mote，而它**不进** `gAnimVisualTaskCount`，对帧数与
`waitforvisualfinish` 一点贡献都没有，纯粹是往画面里加噪声。

---

## 4. 遗留 / 下一批入口（按性价比）

1. **立绘旋转通道**（PECK 的剩余差 + `RotateMonSpriteToSide` 那一族现在还是纯帧数）：
   要么给 `battle.rs` 的立绘加一个 OAM 矩阵采样（`move_anim.rs` 里 `sprite_matrix`
   那套已经有旋转采样），要么先只做"rotation 上屏 + y2 补偿已经有了"。
2. **地形 y 余量**（§3.2）：`terrain.bin` 加行、`blit_bg` 加 `dy`、`terrain_y()` 接上 ——
   一次性打开 ROCK_TOMB / BLAST_BURN / HYPER_VOICE 三招的 y 晃动。
3. **落石/`waitforvisualfinish` 的节奏**（§3.3）：端口 `waitforvisualfinish` 的
   2 帧轮询与 ROM 的 `Cmd_waitforvisualfinish`（每帧重判）差一帧；这是**几十招共用**的
   节奏，动它要把全量差分重跑一遍，应当单独一片。
4. **按名字点名的剩下几个**（第 4 层 109 名里，前期 13 招这一组还差）：
   `AnimTask_WaterSport`（WATER_SPORT：要 `InitAnimArcTranslation` /
   `TranslateAnimHorizontalArc` 那条弧线运动 + `AnimWaterSportDroplet` 两条 callback +
   `task->data[8]` 的活水滴计数，是一整条粒子系统）、`AnimTask_Teleport`、
   `AnimTask_Withdraw`、`AnimTask_RapinSpinMonElevation`（RAPID_SPIN）、
   `AnimTask_AnimateGustTornadoPalette`（GUST 的调色板循环）、
   `AnimTask_ElectricChargingParticles`（CHARGE）。
   WATER_SPORT 在扫表里**两端都是 240 帧、尾部 0 px**（`total_px` 81 358 全在前期），
   想动它得连弧线运动一起做。
5. `SoundTask_PlaySE1/2WithPanning` 的"播放器"语义（M1020 §3 的老账）没碰。
6. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。

---

## 5. 证据清单（`/tmp/m1027/`）

| 路径 | 内容 |
|---|---|
| `sweep_before/`、`sweep_before.log` | 改前五招逐帧差分（真机 PNG + 端口 PNG + `report.json`），**states 也是这一趟造的**（`/tmp/m1017/sweep_final/states` 已不在） |
| `sweep_after/`、`sweep_after.log` | 改后同一批（`--frames 240`，真机 76/173/30/147/240 帧） |
| `monprobe_before/`、`monprobe_after/` | `--monprobe` 的真机 `gSprites` 表（PECK 的 `y2` 真值，两趟逐字节相同）与端口逐帧 `battle.anim`（ROCK_TOMB 的 `terrain_x/terrain_y`） |
| `selftest.log` | 四层自检（第 1 层 356 招帧数+SFX 全等；第 4 层 576/155/109） |
| `oracle/`、`oracle.log` | 15 场景视觉 oracle（第一次跑；`oracle_final/`、`oracle_final.log` 是**最终源码**上重跑的那一趟，两趟都是 15/15、0 px） |
| `content/`、`content.log` | 内容回归 37/37 |
| `app_tests.log`、`data_tests.log` | 1495 / 321（最终源码） |

**两条口径说明**（免得读者对不上）：

1. `/tmp/m1017/sweep_final/states` 已经不在，`sweep_before` 那一趟**自己重造了 states**
   （`move_anim_sweep.py` 的 `build_rom_states`，~3 分钟），改后的两趟都用它，
   所以两份报告是同一批真机帧。
2. `sweep_after` / `monprobe_after` 跑的时候，`ElectricBolt` 结构体上还留着一个
   **从没被读过**的 `tall` 字段（随后删掉了，`cargo test` 与 `oracle_final` 是删掉之后的
   源码）。它是一个 dead field、不参与任何分支，所以那些差分数字对最终源码同样成立；
   若父代理要一个"二进制与源码逐字节对应"的差分，重跑
   `move_anim_sweep.py --moves ENCORE,ROCK_TOMB,PECK,THUNDER_SHOCK,WATER_SPORT`
   即可（~42 秒，states 已在 `sweep_before/states`）。
