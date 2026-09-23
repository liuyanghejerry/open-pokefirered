# M894 — 兜底表头部的六条招式动画模板按原作落地

日期：2026-09-23。范围：`crates/firered-app/src/move_anim.rs`（六台精灵机 + `AnimCtx`
的 `Random()` 共享流 + `AnimSprite::counted`）、`scripts/move_animation_differential.py`
（独立实现的同步）、`docs/regression-m582/lifetime_audit.json`（刷新）、
`docs/regression-m894/`（证据）。

起点是 M874 之后 `blocking_dependencies.py` 的"动画层"表：`model_dominated_gt50` 只剩
3 条，但**按覆盖帧排的头部**还是六条一条没动的精灵模板 —— `gGrantingStarsSpriteTemplate`
（30 帧）、`gYawnCloudSpriteTemplate`、`gWishStarSpriteTemplate`、
`gVoltTackleOrbSlideSpriteTemplate`、`gSludgeProjectileSpriteTemplate`、
`gSleepLetterZSpriteTemplate`（各 24 帧）。这一片把这六条逐行对照原作实现，**只做这六条**，
每条都落到"时长 + 轨迹 + 精灵生命周期"三件事上。

## 0. 六条回调（原作行号）

| 模板 | 回调 | 行号 | 谁在用 |
|---|---|---|---|
| `gGrantingStarsSpriteTemplate` | `AnimGrantingStars` → `TranslateSpriteLinearFixedPoint` | battle_anim_effects_1.c:4159-4171 | COSMIC_POWER ×2、WISH/REFRESH 的 `GrantingStarsEffect` ×2 |
| `gSleepLetterZSpriteTemplate` | `AnimSleepLetterZ` / `_Step` | :4242-4273 | REST ×3、`Status_Sleep` ×2 |
| `gYawnCloudSpriteTemplate` | `AnimYawnCloud` / `_Step` + `InitYawnCloudPosition` / `UpdateYawnCloudPosition` | battle_anim_effects_3.c:3439-3486 | YAWN ×3 |
| `gWishStarSpriteTemplate` | `AnimWishStar` / `_Step`（`_Step` 每三拍再丢一颗 `gMiniTwinklingStarSpriteTemplate`） | :2077-2160 | WISH ×1 |
| `gVoltTackleOrbSlideSpriteTemplate` | `AnimVoltTackleOrbSlide` / `_Step` | battle_anim_electric.c:900-926 | VOLT_TACKLE ×1 |
| `gSludgeProjectileSpriteTemplate` | `AnimSludgeProjectile` / `_Step` → `InitAnimArcTranslation` / `TranslateAnimHorizontalArc` | battle_anim_poison.c:187-204 | SLUDGE ×1、SLUDGE_BOMB ×10 |

六台机器里五条都是"新机"，只有 Sludge 是**复用**已有机器的：
`AnimSludgeProjectile` 就是 `AnimThrowProjectile` 那一对
（`InitAnimArcTranslation` + `TranslateAnimHorizontalArc`），所以它直接落成
`SpriteMachine::ArcFlight`（M857/M866 给 Water Gun 建的那台），只是起点/终点/振幅换成
`InitSpritePosToAnimAttacker(sprite, 1)` + 目标的 `X_2`/`Y_PIC_OFFSET` + `data[5] = -30`。

## 1. 「创建帧自带一拍」在六条上的落法

M857 以来反复踩的那条坑这次仍然是每条都要单独核：**ROM 里
`CreateSpriteAndAnimate` 先跑 init 回调，再在同一帧的 `AnimateSprites` 里跑一次
`callback`**，而端口的新精灵是"下一 tick 才进 `retain_mut` 的步进循环"。所以凡是 init
回调自己把步进回调装上的模板，机器都要把**这一拍折进构造函数**（`spawned` 那一套），
否则整条时长会晚一帧。六条的折叠状态在 `sprite_machine` 里逐条写了注释：

| 模板 | 折叠后（构造即一次调用之后）的初值 |
|---|---|
| GrantingStars | `left = args[5] - 1`、`acc_y = args[4]`、`y2 = args[4] >> 8` |
| SleepLetterZ | `age = 1`、`acc = drift * 2`（第一拍 `data[0] += data[1]` 里 `data[1]` 还是 0） |
| YawnCloud | `age = 1`、两个累加器各走一步、`y2 = Sin(8, 8)` |
| WishStar | `age = 1`、`acc_x = 72`、`x2 = ∓4`、`acc_y = 16` |
| VoltTackleOrbSlide | `gate = 1`（第一拍只走 `case 0` 的计数） |
| SludgeProjectile | `ArcFlight::new(...)` 自带 `spawned()`（与 Water Gun 同一条） |

**唯一不折的是 `gMiniTwinklingStarSpriteTemplate`**：它是 `AnimWishStar_Step` 在
`AnimateSprites` 的遍历中途创建的，落在 `gSprites` 的第一个空槽 —— 槽号通常**小于**
当前遍历下标，所以那一帧的 `AnimateSprites` 不会再回调它，它的第一拍在下一帧。端口
`ctx.spawned` 的约定（本帧创建、下帧首拍）正好对上，见 §3。

## 2. 六条各自的语义要点

### 2.1 GrantingStars —— `TranslateSpriteLinearFixedPoint` 的"常数速度版"

`AnimGrantingStars` 只做四件事：`args[2] == 0` 时把精灵挪到**攻击方**自己的坐标、
`args[0]` 过一遍 `SetAnimSpriteInitialXOffset`、`args[1]` 加在 y 上，然后把
`data[0] = args[5]`、`data[1]/data[2] = args[3]/args[4]`（8.8 的每拍增量）交给
`TranslateSpriteLinearFixedPoint`（battle_anim_mons.c:576-590），`data[6]` 里存
`DestroyAnimSprite`。端口新机 `LinearFixedPoint` 一对一转写：

* 计数 `data[0]` 递减、两个累加器按 s16 加（会回卷）、`x2/y2 = acc >> 8`；
* **计数空的那一拍只装回调**（`swapped`），销毁落在再下一拍 —— 与 `LinearFlight`
  同一套两拍尾巴。

COSMIC_POWER 的两个星是 `…, 0, 0, 32, 60`：`args[3] = 0`、`args[4] = 32`，所以 x2 一直
是 0、y2 每八拍涨 1px，共 60 拍（第 61 拍装回调、第 62 拍销毁）。这也解释了
`covered_frames = 30` 从哪里来：兜底是 25 帧，真值是 61 帧。

### 2.2 SleepLetterZ —— 差的除法与"和式"上升

`AnimSleepLetterZ_Step` 的两行偏移都从"当前状态"读：

```c
sprite->y2 = -(sprite->data[0] / 0x28);   // data[0] 是 0+1+2+… 的和
sprite->x2 = sprite->data[4] / 10;        // data[4] 每拍 ±2
sprite->data[4] += sprite->data[3] * 2;
sprite->data[0] += sprite->data[1];       // data[1] 是拍数
if (++sprite->data[1] > 60) DestroySpriteAndMatrix(sprite);
```

两条都是 **C 的整除（向零截断）**，而对方攻击方的 `data[3] = 0xFFFF` 会让 `data[4]`
一路走负 —— 端口加了 `div_trunc()`（Rust 的 `/` 是向下取整，这里必须分开），
`AnimSleepLetterZ` 里 `sprite->x -= args[0]` 的镜像也照抄，并且**只有**敌方那一份
`StartSpriteAffineAnim(sprite, 1)`（第二张 affine 表）。

寿命：第 61 拍 `DestroySpriteAndMatrix`（= `DestroyAnimSprite`，`gAnimVisualTaskCount`
会减）。REST 的三个 Z 落在 +0/+20/+40 拍，最后一个活到 +100 拍，所以整招从兜底的 73
帧变成 108 帧。

### 2.3 YawnCloud —— 从攻击方走到目标，然后闪四下

`InitYawnCloudPosition(sprite, sprite->x, sprite->y, destX, destY, 64)` 里的
`destX/destY` 是 `Cmd_createsprite` 给的坐标 —— **永远是目标那一侧**（
`GetBattlerSpriteCoord(gBattleAnimTarget, X_2/Y_PIC_OFFSET)`），起点是
`SetSpriteCoordsToAnimAttackerCoords` 换成攻击方。每拍：

* `data[4]/data[5]`（1/16 px 累加器）各加 `data[6]/data[7] = ((dest - start) << 4) / 64`，
  `x/y` 再从累加器 `>> 4` 读回（s16 累加器，端口按 s16 回卷）；
* `y2 = Sin((data[0] * 8) & 0xFF, 8)` —— 8px 的波，周期 32 拍；
* `data[0] > 58` 之后每两拍 `data[2]++`、`invisible = data[2] & 1`，第四次计数
  （第 66 拍）`DestroySpriteAndMatrix`。

端口把"x/y 是绝对坐标"这件事转成渲染器要的锚点相对量：`init = start - 目标锚点`，
`offset() = (x - startX, y - startY + y2)`。`sprite_hidden()` 现在也认这台机的
`invisible`（YawnCloud 与 MiniStar 两种）。

### 2.4 WishStar —— 越界判断在 u32 上，玩家那份靠回卷死

`AnimWishStar` 把精灵钉在攻击方的**反侧屏幕边缘**（敌方攻击方 `x = -16`，我方
`x = DISPLAY_WIDTH + 16 = 256`），y = 0 —— 都是绝对坐标。每拍 `data[0] += 72` →
`x2 = ∓(data[0] >> 4)`，`data[1] += 16` → `y2 += data[1] >> 8`，并且 `++data[2] % 3 == 0`
时 `CreateSpriteAndAnimate(&gMiniTwinklingStarSpriteTemplate, x + x2, y + y2, …)`。
死法写在最后一行：

```c
newX = sprite->x + sprite->x2 + 32;     // u32
if (newX > DISPLAY_WIDTH + 64) DestroyAnimSprite(sprite);
```

`newX` 是 **u32**，所以负值会先回卷再比较：我方那份从 256 一路往左走出屏幕，
`256 + x2 + 32` 变成负数的第 65 拍直接判死；敌方那份是老老实实从左边穿过
`DISPLAY_WIDTH + 64`，**也在第 65 拍**（`16 + (72 * 65 >> 4) = 308 > 304`）。端口照抄
`(*x + *x2 + 32) as u32 <= (DISPLAY_WIDTH + 64) as u32`。

### 2.5 VoltTackleOrbSlide —— 41 拍生长 + 16px/拍滑出，u16 判断

```c
case 0: if (++sprite->data[1] > 40) ++sprite->data[0]; break;
case 1:
    sprite->x += sprite->data[7];
    gSprites[sprite->data[6]].x2 += sprite->data[7];
    if ((u16)(sprite->x + 80) > 400) DestroySpriteAndMatrix(sprite);
```

* 光球落在攻击方的 `X_2`/`Y_PIC_OFFSET`，`data[7] = ±16`（敌方为负）；
* 滑行时**攻击方自己的怪精灵**跟着走（端口写 anchor 的 `x2`，与 Lunge 同一条通道）；
* `(u16)(x + 80) > 400` 是全式先截成 u16：我方在 `x = 328`（第 57 拍）出界，
  敌方在 `x = -96`（第 58 拍）靠回卷出界。
* `StartSpriteAffineAnim(sprite, 1)` 由 init 调，端口在 `last_sprite_variant` 里交给
  `cmd_createsprite` 选 affine 表第 1 套（`cmd_createsprite` 里新增的 `init_variant`
  分支，YawnCloud / SleepLetterZ 也走它）。

### 2.6 SludgeProjectile —— 复用 ArcFlight

起点 = 攻击方（`InitSpritePosToAnimAttacker(sprite, 1)`，**不看脚本给的
createsprite 侧**，所以端口在 `anchor_override` 里把这两条钉在 `ANIM_ATTACKER`），
终点 = 目标的 `X_2`/`Y_PIC_OFFSET`，`data[5] = -30` 是向上 30px 的弧。落成
`ArcFlight::new(args[2], init, start, dest, -30)`。

有一条**故意不照抄**：`if (!gBattleAnimArgs[3]) StartSpriteAnim(sprite, 2);` ——
`gSludgeProjectileSpriteTemplate` 的 `sAnims_PoisonProjectile` 只有**一条**表项，这个
"第 3 张动画"是原作的越界读（读到相邻的 `sAnims_*` 数组，具体落到哪张取决于链接
布局）。端口保留第 0 张，并在注释里写明；渲染上 Sludge 的泡只有一张贴图，视觉差别
只在 ROM 那侧的实际布局，见 §8。

## 3. `gAnimVisualTaskCount` 与"没被计数的精灵"

`AnimWishStar_Step` 用 `CreateSpriteAndAnimate` 造的星点是**不进
`gAnimVisualTaskCount`** 的（`Cmd_createsprite` 才 `++`，`DestroySprite` 也不 `--`），
所以 `waitforvisualfinish` / `end` 都看不见它们。端口原来的
`waitforvisualfinish` 判的是 `self.sprites.is_empty()`，直接把两种精灵混在一起 ——
照抄星点会让 WISH 的 `waitforvisualfinish` 白等 59 帧（审计里 WISH 从 191 涨到 325，
差分门第一轮就是这么响的）。这一片加了 `AnimSprite::counted`：

* `Cmd_createsprite` 造的是 `true`；
* 回调/任务用 `CreateSpriteAndAnimate` / `CreateSprite` 造的是 `false`（本次只有星点）；
* `waitforvisualfinish` 与 `Cmd_end` 的"任务都完了"判据都改成
  `!counted_sprite_alive()`。

**没有一起改的**：Eruption 的碎石与 Volt Tackle 的电花（原作也是 `CreateSprite`，
严格说同样不计入），端口保持 `counted: true` —— 它们各自的**发起任务**本身计入
（`createvisualtask` 会 `++`），而那个任务正是要等这些精灵死光才结束，所以
`waitforvisualfinish` 的结束帧两边一致；改它们属于另一笔账（M894 不做，记在这里）。

## 4. 差分同步（`scripts/move_animation_differential.py`）

Python 那份独立实现是**调度模型**（比对逐招总帧数 + SFX 帧戳），六条各自同步：

* `gGrantingStarsSpriteTemplate` → `["count", args[5]]`（`LinearFixedPoint` 的
  `args[5] + 2` 拍与 `["count", n]` 从创建帧起算的拍数**逐拍等价**，注释里写明了）；
* `gSludgeProjectileSpriteTemplate` → `["count", args[2]]` 且**预减一拍**
  （`spawned()` 的创建帧那一拍，与 Water Gun 那条同形）；
* `gVoltTackleOrbSlideSpriteTemplate` → 新机 `["voltorb", state, gate, step, x]`
  （`gate` 从 1 起，`(x + 80) & 0xFFFF <= 400`）；
* `gSleepLetterZSpriteTemplate` → 新机 `["sleepz", rise, age, drift, acc]`（`age` 从 1 起）；
* `gYawnCloudSpriteTemplate` → 新机 `["yawn", age, flash, count, acc_x, acc_y, step_x, step_y]`
  （`age` 从 1 起）；
* `gWishStarSpriteTemplate` → 新机 `["wishstar", acc_x, acc_y, age, x2, y2, mirrored, x]`
  （`age` 从 1 起，死亡判据 `(x + x2 + 32) & 0xFFFFFFFF <= 304`），每三拍往
  `env["spawned"]` 里塞一颗 `["ministar", age, blink]`；
* 星点的 `counted` 语义也在 Python 里落成精灵条目的**第五个槽**：`Cmd_createsprite`
  记 `True`，星点/碎石/电花按端口现状记（星点 `False`，另两条 `True`），
  `waitforvisualfinish` 与 `end` 判"任务都完了"时只看 `True` 的那些。

`--selftest` **ALL PASS**（356 招逐招帧数 + SFX 帧戳一致；decomp 来源抽样 30 条通过；
SFX 表 347 个 id 全在 header 里）。

## 5. 单测（`move_anim.rs` 的 tests 模块，六条各一个）

| 测试 | 钉住的东西 |
|---|---|
| `granting_stars_drift_up_and_expire` | 落点（攻击方锚点 + `SetAnimSpriteInitialXOffset`）、每八拍 1px、第 61/62 拍的两拍尾巴、`spawn_end_frame == 62`、敌方攻击方的镜像 |
| `sludge_projectile_arcs_from_the_attacker` | `anchor_override = ANIM_ATTACKER`、第一拍 `(2, -4)`（弧的 -2 叠在线性 -2 上）、第 20 拍的 -30 + -23、x 端点的 83（537/256 的截断）、第 41 拍销毁 |
| `volt_tackle_orb_grows_then_slides_off` | 41 拍原地长、之后 16px/拍、**攻击方自己的怪精灵同步位移**、我方第 57 拍 / 敌方第 58 拍出界、`spawn_end_frame == 57` |
| `rest_letter_z_drifts_and_expires` | 落点 `(4, -10)`、`y2` 第 11 拍才到 -1（和式除 40）、`x2` 第 6/11 拍走到 1/2（除 10）、第 61 拍销毁、`spawn_end_frame == 61` |
| `yawn_cloud_walks_to_the_target_and_flashes_out` | 第一拍 1/64 步、第 64 拍到目标、波的第 8 拍波峰（+2 = 走位 -6 + 波 8）与第 16 拍零点、闪光的 60/61/62 拍相位、第 66 拍销毁、`spawn_end_frame == 66` |
| `wish_star_crosses_the_screen_and_sheds_starlets` | 我方从 256 起 `x2 = -45`（第 10 拍）、第 16 拍 `y2` 首度 +1、每三拍多一颗星点、第 65 拍**回卷判死**、敌方同在第 65 拍从右边缘出界 |
| `wish_stars_starlets_blink_and_fade_uncounted` | 星点 `age 0..=60` 共 61 拍、闪烁相位 `[0,0,1,1,0,0]`、最后两拍（59/60）的"亮→灭"、**不进** `waitforvisualfinish`（`spawn_end_frame == 65` 而不是 65 + 59） |

## 6. 审计前后

证据：`docs/regression-m894/blocking_dependencies_before.md` /
`blocking_dependencies_after.md`（脚本层与动画层的原文）、
`lifetime_audit_head.json`（HEAD 里那份审计）与 `lifetime_audit_after.json`
（本次刷新后，已写回 `docs/regression-m582/lifetime_audit.json`）。

| 指标 | before | after |
|---|---:|---:|
| `fallback_names` | 364 | **357** |
| `model_dominated_gt50` | 3 | 3 |
| `moves_total` | 356 | 356 |

从兜底表里**消失的七条**：

| 名字 | 覆盖帧（before） | 说明 |
|---|---:|---|
| `gGrantingStarsSpriteTemplate` | 30 | 本次 |
| `gYawnCloudSpriteTemplate` | 24 | 本次 |
| `gWishStarSpriteTemplate` | 24 | 本次 |
| `gVoltTackleOrbSlideSpriteTemplate` | 24 | 本次 |
| `gSludgeProjectileSpriteTemplate` | 24 | 本次 |
| `gSleepLetterZSpriteTemplate` | 24 | 本次 |
| `AnimTask_IsPowerOver99` | 24 | **不是本次** |

`AnimTask_IsPowerOver99` 那一行是"审计表陈旧"：`docs/regression-m582/lifetime_audit.json`
最后一次提交在 M877，M892（`AnimTask_IsPowerOver99` + MAGNITUDE 那条链）之后没有再刷。
所以 `MAGNITUDE` 的 143 → 118 帧同样是 M892 的账，不是本片。本片相关的逐招：

| 招数 | 帧数（HEAD 审计 → 现在） | `model_frames` | `model_share` |
|---|---|---:|---|
| REST | 73 → **108** | 24 → 0 | 0.329 → 0 |
| SLUDGE | 90 → **105** | 24 → 0 | 0.267 → 0 |
| YAWN | 171 → **211** | 24 → 0 | 0.14 → 0 |
| WISH | 191 → **266** | 39 → 0 | 0.204 → 0 |
| REFRESH | 193 → **229** | 15 → 0 | 0.078 → 0 |
| VOLT_TACKLE | 224 → **255** | 39 → 15 | 0.174 → 0.059 |
| COSMIC_POWER | 250 → 250 | 46 → 30 | 0.184 → 0.12 |

（COSMIC_POWER 的总帧数没变是因为它的尾巴由 `delay 40`/调色板淡出兜着；VOLT_TACKLE 剩
的 15 帧来自 `gElectricPuffSpriteTemplate` 等其它未落地模板。REFRESH 是
`GrantingStarsEffect` 的调用者之一。）

## 7. 新场景

本片**没有**新增 oracle 场景（`SCENES` / `battery.sh` / `docs/TEST_REGRESSION.md`
因此都没有动），原因逐条写在 §9 第 1 条。四条既有关卡场景照要求跑了，见 §8。

## 8. 六步电池（实测）

按"先跑最敏感的"的顺序，全部为实际重跑的数字：

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo build -p firered-app --release` | OK（无 error；只有既有的 warning） |
| 2 | `cargo test -p firered-app --lib` | **1371 passed / 0 failed / 10 ignored** |
| 2 | `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| 3 | `python3 scripts/playthrough_frlg.py --output /tmp/m894-playthrough` | **13/13，exit 0**（`docs/regression-m894/playthrough.log`） |
| 4 | `python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_fissure --output /tmp/m894-oracle` | **exit 0，四场逐帧 0 px**（`visual_oracle_4scenes.log`） |
| 5 | `python3 scripts/content_regression.py --output /tmp/m894-content` | **37/37，exit 0**（`content_regression.log`） |
| 6 | `bash scripts/battery.sh --out /tmp/m894-battery` | **21 个阶段全 PASS，exit 0**（31 分 56 秒） |

第 3 步的细节：`{"status": "pass", "reached": ["m01"…"m13"], "milestones_total": 13,
"battles": 467, "whiteouts": 6}`。

第 4 步的细节：`bedroom` / `battle_move_anim_sting` / `battle_move_anim_jumpkick` /
`battle_move_anim_fissure` 全部 `diff_pixels = 0`（`diff_pixels_no_exclude` 也是 0，
没有用排除区），校准通过。

第 6 步（全量电池，21 个阶段，`docs/regression-m894/battery.log`）：

```text
app_tests          PASS      48s   firered-app 单测（1372 passed / 10 ignored，那一次探针测试还在）
data_tests         PASS       2s   firered-data 单测（313 passed）
web_check          PASS       4s   firered-web 编译检查
content            PASS      64s   内容回归（37/37）
oracle             PASS     449s   视觉 oracle：全 58 场景，严格模式
playthrough        PASS     843s   主线里程碑通关（13/13）
boot / title / menu / field_move / level_up / dex / evolution     全 PASS
coverage / coverage_calibrate / story_text / pokemon_data / trainers_data /
field_moves_table / move_anim（招式动画差分自检三层 ALL PASS）      全 PASS
blocking           REPORT     0s   阻塞依赖报表（只产出）
总时长 31 分 56 秒；PASS: 全部阶段通过；EXIT=0
```

电池里那一次 `oracle` 是**全 58 场景**（比第 4 步的四场更宽）：逐场
`diff_pixels = 0`、`diff_pixels_no_exclude = 0`（58 场无一非零），校准
`calibration_ok = true`、`strict = true`。

电池之后又单独复跑了两次（因为删掉探针测试改了源码指纹）：

* `cargo test -p firered-app --lib` → **1371 passed / 0 failed / 10 ignored**
  （1372 是含探针测试时的数，删掉后 1371；都远高于 1364 的底线）；
* `python3 scripts/move_animation_differential.py --selftest` → **ALL PASS**
  （`docs/regression-m894/move_anim_selftest.txt`）。

## 9. 没做到 / 不确定

1. **没有新增 oracle 场景**。六条里每条都过了一遍"真机上能不能造出来"，结论与原因：

   * `gSleepLetterZSpriteTemplate`（REST）本来是首选：整条脚本只有三个 Z 精灵，
     没有背景切换、没有怪形变、没有调色板混合。卡在**真机侧造不出来**：
     `BattleScript_EffectRest` 的 `trysetrest` 在满血时直接跳
     `BattleScript_AlreadyAtFullHp`（data/battle_scripts_1.s:741），**动画根本不播**；
     而 `battle_oaks_lab_rival.ss1` 存档里我方是满血，`visual.lua` 的现有夹具
     （`set_move`/`set_level`/`give_pokemon`/`bag_item`）里没有写队伍 HP 的命令
     （药水那场是反过来"把 HP 降下来的那一侧"由移植侧 `give_pokemon(hp=…)` 造、
     真机侧靠存档原本就带伤）。要造这一场得先给 `visual.lua` 加一条改队伍 HP 的
     夹具，那已经超出"顺手加一条场景"的范围。
   * `gWishStarSpriteTemplate`（WISH）其次：脚本里只剩它自己和
     `GrantingStarsEffect` 的两个星（都已落地）。但 `AnimWishStar_Step` 每三拍丢的
     `gMiniTwinklingStarSpriteTemplate` **不在 `assets/move_anim_sprites.json` 里**
     （生成器只收脚本 `createsprite` 点名的模板，回调自造的模板一条都没收：
     Eruption 的碎石、Volt Tackle 的电花、这颗星点），端口只能画成 3x3 的色块，
     真机是 8x8 的星 —— 逐帧比对必然不是 0 px。
   * `gGrantingStarsSpriteTemplate`：它只出现在 COSMIC_POWER 与 WISH/REFRESH 里。
     COSMIC_POWER 的脚本还带 `fadetobg BG_COSMIC` + `AnimTask_StartSlidingBg` +
     `AnimTask_BlendNonAttackerPalettes`（后两条还在兜底表里，24 帧），真机与端口的
     背景/怪配色必然不同。
   * `gYawnCloudSpriteTemplate`（YAWN）：脚本开头的 `AnimTask_DeepInhale` 是对**怪精灵**
     做整段 affine 形变，端口没有渲染它。
   * `gVoltTackleOrbSlideSpriteTemplate`（VOLT_TACKLE）：脚本带 `monbg` + `setalpha` +
     `AnimTask_BlendBattleAnimPal(F_PAL_BG …)`（整块背景压黑），而且同一招里还有
     4 个 `gElectricPuffSpriteTemplate` 仍在兜底（19 帧）。
   * `gSludgeProjectileSpriteTemplate`（SLUDGE）：`!args[3]` 时原作会
     `StartSpriteAnim(sprite, 2)` —— 表里只有一项，这是**越界读**，真机显示哪一张
     取决于相邻数组的链接布局；端口与真机的贴图因此无法保证一致（见 §2.6）。
     同一招的 `AnimTask_ShakeMon` 与六颗毒泡都已落地，但这条越界读没法逐帧对齐。

   四条现有场景（`bedroom`/`battle_move_anim_sting`/`_jumpkick`/`_fissure`）照要求
   跑了，见 §8 的数字。

2. **星点的贴图**：`gMiniTwinklingStarSpriteTemplate` 没进资产（生成器只收脚本点名的
   模板），端口把它画成色块（`move_anim_tag_color`）。它的**生命周期与闪烁相位**是照
   原作落地的（§5 最后一个测试），视觉上是本片唯一明知不齐的地方 —— WISH 现在会多出
   ~20 个 3x3 色块。要补齐得改 `scripts/gen_move_anim_sprites.py`（回调自造模板的
   白名单 + `oam.tileNum += 4/5` 那两张 8x8 底图）并重生成
   `assets/move_anim_sprites.json`；本片按"别贪多"没有动资产。

3. **`counted` 只用在星点上**（§3）：Eruption 的碎石与 Volt Tackle 的电花严格说也是
   `CreateSprite` 造的、不计入 `gAnimVisualTaskCount`，端口仍旧计进
   `waitforvisualfinish`。这是 M894 之前就有的近似，本片没有越过"发起任务自身也计入、
   结束帧一致"这层去改它。

4. **affine 的第一拍**：YawnCloud / VoltOrbSlide / SleepLetterZ 三条在 init 里
   `StartSpriteAffineAnim`，端口按既有约定（非 splat 模板）把 affine 的 `begin` 放在
   创建后的下一 tick，比原作晚一帧。三条的 affine 表都会在 60 拍内跑完并停在终值上，
   所以"末值"只差一帧的累加量；本片没有动 M866 定下的这条约定（改了会牵动 droplet
   的既有 oracle）。
