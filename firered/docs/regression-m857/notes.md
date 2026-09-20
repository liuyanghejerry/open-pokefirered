# M857 — Poison Sting 上 oracle（逐像素 0）+ 三个"前期就会撞上"的兜底模板落地

日期：2026-09-21。范围：`crates/firered-app/src/{move_anim.rs,battle.rs}`、
`crates/firered-data/src/{move_anim_gfx.rs,easy_chat.rs}`、
`scripts/{gen_move_anim_sprites.py,visual_oracle.py,move_animation_differential.py}`、
`tools/mgba/{visual.lua,stinger_probe.lua}`、`assets/move_anim_sprites.json`。

## 0. 一句话

按 `python3 scripts/blocking_dependencies.py` 的动画层表挑出"前期就会撞上"的三个
兜底模板——Poison Sting 的 `gLinearStingerSpriteTemplate`（43 覆盖帧/6 spawns）、
Water Gun 的 `gWaterGunProjectileSpriteTemplate`（24/1）与
`gWaterGunDropletSpriteTemplate`（24/3）——照原作 `AnimTranslateStinger` /
`AnimThrowProjectile` / `AnimWaterGunDroplet` 实现，并把 **Poison Sting 搬上
oracle**：新增第 42 个场景 `battle_move_anim_sting`（`SCENES` 由 41 变 42），
真机与端口**逐像素 0**
（0.0%，偏移 [0,0]）。审计表里这三个名字消失（379 → 376 个兜底名字），
`WATER_GUN` 从模型的 `model_share` 0.593 掉到 **0.0**。

路上撞出三件必须一起修的事（都直接决定那 0 像素）：StartAnimLinearTranslation
的"存储回调那一帧"、OAM 半透明位（ObjBlend vs ObjNormal）决定谁吃 BLDALPHA、
以及招式显示名（`POISON STING` 不是 `POISONSTING`）。另外修好了
`visual_oracle` 的战斗驱动（M719 之后它其实已经走不到战斗了）。

## 1. 三个回调（按原作形状）

| 模板 | 原作出处 | 回调要点 | 端口落点 |
|---|---|---|---|
| `gLinearStingerSpriteTemplate` | `src/battle_anim_bug.c:350-388`（`AnimTranslateStinger`） | 起点在**攻击方**锚点（`InitSpritePosToAnimAttacker`+`SetAnimSpriteInitialXOffset`，脚本的 `ANIM_TARGET` 只选 subpriority）；终点 = 目标中心 + args[2]/args[3]；`TrySetSpriteRotScale(rot)` 把针转到航线上；`data[0] = args[4]` 交给 `StartAnimLinearTranslation` | `SpriteMachine::LinearFlight` + `MoveAnim::sprite_rot` |
| `gWaterGunProjectileSpriteTemplate` | `src/battle_anim_mons.c:1463-1480`（`AnimThrowProjectile`） | 起点攻击方 + args[0]/args[1]，终点目标中心 + args[2]/args[3]，`data[0] = args[4]`、`data[5] = args[5]`（弧幅），`InitAnimArcTranslation` 后每帧 `y2 += Sin(data[7]>>8, 幅)` | `SpriteMachine::ArcFlight` |
| `gWaterGunDropletSpriteTemplate` | `src/battle_anim_water.c:769-777`（`AnimWaterGunDroplet`） | 起点在**目标**（`InitSpritePosToAnimTarget` 保留 CreateSprite 的坐标，脚本 flag 是攻击方）；终点 = 起点 + args[2] / **args[4]**（原作这里读的是 data[4]，不是 args[3]，照抄）；`data[0] = args[4]` | `SpriteMachine::LinearFlight` |

细节与"为什么这样"：

- **锚点覆盖**（`cmd_createsprite`）：`gLinearStingerSpriteTemplate` 强制
  `ANIM_ATTACKER`、`gWaterGunDropletSpriteTemplate` 强制 `ANIM_TARGET`——两个
  模板的脚本操作数与 `InitSpritePosTo*` 相反，不覆盖的话针会从对手身上起飞。
- **`SetAnimSpriteInitialXOffset`**（battle_anim_mons.c:735-757）：offset 朝
  对面跑（攻击方在左就 +，在右就 −），端口新增 `MoveAnim::initial_x_offset`
  并把结果写进 `AnimSprite.x/y`（原来一律用 argv 原值）。
- **旋转**（`arc_tan2_neg`）：`rot = ArcTan2Neg(dx, dy) + 0xC000`。端口用 f64
  `atan2` 取角——硬件只读 `rot >> 8`（256 桶、1.41°），桶对了就等价；下面 §2
  的实测把这一条钉死在 ROM 自己的像素上（桶 `0xD6`）。
- **`LinearFlight`**：`data[0]` 速度、`data[1]/data[2]` 是 `(|Δ|<<8)/speed`
  带方向位、`data[3]/data[4]` 累加器取 `>> 8`——三处截断都照原作（`u16` 截
  断 + 低位当符号）。
- 渲染侧：`draw_anim_sprite_blended` 按 `rot >> 8` 查 ROM 的 `gSineTable`
  算 OAM 矩阵，逐像素 `sx = ((A*dx + B*dy) >> 8) + w/2`（dx/dy 取 sprite 中心，
  即 `CalcCenterToCornerVec` 的枢轴）。

## 2. ROM 探针：针的逐帧轨迹（`tools/mgba/stinger_probe.lua`）

探针做两件事：把队伍 0 号槽的**第一招**改成 POISON STING（`set_move` 的
算法：`personality ^ otId` 解密 secure 块，按 `GetSubstruct` 的 24 行乱序表找
attacks 子结构（`SUBSTRUCT_CASE` 的参数是**按类型**索引的存储槽号），改
moves[0]/pp[0] 再加密回去并重算 +0x1C 的校验和），然后逐帧 dump
`gAnimScriptActive`（EWRAM `0x02037EE1`）与 `gSprites` 里 `tileTag ==
ANIM_TAG_NEEDLE` 的那条精灵。

真机（`M857_STATE=/tmp/vo-m593/states/battle_oaks_lab_rival.ss1`，与场景同一条
驱动）：招式动画第一帧在**按键起 +137 帧**（SCRATCH 是 115——多出来的 20 帧
就是 "POISON STING" 比 "SCRATCH" 多的五个字母 ×4 帧）；针在脚本第 9 帧生成
（三个 `loadspritegfx` 每个 3 帧）。

针的状态（真机逐帧，`data[0]` 从 19 数到 0）：

| 帧（`f=`） | x2 | y2 | d0 |
|---|---:|---:|---:|
| 24205 | 3 | -2 | 19 |
| 24210 | 22 | -13 | 14 |
| 24215 | 41 | -25 | 9 |
| 24219 | 56 | -34 | 5 |
| 24224 | 75 | -46 | 0 |
| 24225 | 75 | -46 | 0 ← 换回调那一帧 |

- 起点 `x=92, y=98` = 攻击方中心 (72) + args[0] 20、图片偏移 98；
  `d1/d2 = 972/589`（`(|Δ|<<8)/20`，Δ = 76/−46）——端口 `LinearFlight` 逐帧一致；
- `data[0]` 读到 0 之后还有**两帧**位置不动：`AnimTranslateLinear_WithFollowup`
  那一帧只 `SetCallbackToStoredInData6`，真正销毁在**下一帧**。端口原来的
  `Countdown`（含 Dirt 家族）少这一帧，`LinearFlight` 按原作补上（§3.1）。

把真机那一帧的像素拿来拟合：以 sprite 中心 (129, 75)（= 92+37, 98−23）、
`rot >> 8 = 0xD6`、`(A*dx+B*dy) >> 8` 的**向下取整**采样，端口仿真出的针的
像素集合与真机**完全相同**（唯一差异是血条边框那几格）。这条同时钉死了三件
事：旋转桶、矩阵符号约定、采样的取整方式。

## 3. 路上必须一起修的三件

### 3.1 `StartAnimLinearTranslation` 的"存储回调那一帧"

原作的销毁是两拍：`AnimTranslateLinear` 发现 `data[0] == 0` 时只把存在
`data[6]` 的回调装进来，下一次调用才真的销毁——真机的针因此**在屏幕上多停
一帧**（`data[0] = 0` 连着两帧，x2/y2 冻住，§2 的表）。端口新加的
`LinearFlight::step` 用一个 `-1` 哨兵表达这一拍；不吃存储回调的调用方
（`TranslateAnimHorizontalArc`，投掷物）走 `step_direct`，保持原样。

**留下来的同类缺口**：老的 `Countdown` 家族（Dirt / MudSlap / TealAlert /
WeatherBallDown 等 6 个模板，用的是同一个 `StartAnimLinearTranslation` 回调）
仍然少这一帧。本轮没动它们（不在任务范围），但它们是同一个 bug——审计表里
`gSandAttackDirtSpriteTemplate` 一类的覆盖帧数将来会因此变化。

### 3.2 只有"半透明 OAM"才吃 BLDALPHA

`Cmd_setalpha`（battle_anim.c:933-942）写的是
`BLDCNT = BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_ALL`——**第一目标位是空的**，
它只设置混合系数与第二目标。真正决定"谁被混合"的是 OAM 的 `objMode`：
`ST_OAM_OBJ_BLEND` 的精灵与背景按 BLDALPHA 混合，`ST_OAM_OBJ_NORMAL` 的精灵
直接画自己的调色板。

证据（同一次真机采样）：针（`gOamData_AffineNormal_ObjNormal_16x16`）在
`setalpha 12,8` 生效期间画出来是**原始调色板值** `82/255/165`；SCRATCH 的
斩击（`ObjBlend`）则明显是混合后的颜色。端口此前把 `setalpha` 对所有 anim
精灵一视同仁，针就被洗淡了一层（82 → 184）。

修法：`gen_move_anim_sprites.py` 从 `src/data/battle_anim.h` 的 `gOamData_*`
里读出 `objMode`，写进 assets 的每个模板（新字段 `blend`），渲染时
`if !tg.blend { blend = None }`。312 个模板里只有 `blend=true` 的才混合，
现有场景（SCRATCH 191px、GROWL 9px）复测不变。

### 3.3 招式显示名（`gMoveNames`）

真机消息框写的是 `CHARMANDER used POISON STING!`，端口原来把标识符直接画出来
（下划线没有字形 → `POISONSTING!`）。`gMoveNames`（src/data/text/move_names.h）
与标识符的差别不只是"下划线换空格"：`DOUBLESLAP` / `SOLARBEAM` / `SAND-ATTACK`
/ `X-SCISSOR` / `WILL-O-WISP` 等 22 条都不按那个规则。

端口手里已经有这张表的内容——easy chat 的 MOVE_1/MOVE_2 两组就是同一批名字，
于是 `firered_data::easy_chat::move_display_name` 用"去掉分隔符后相等"做映射
（354 条全部命中），战斗消息与招式表的两个渲染点改用它。SCRATCH/GROWL 这类
单词招式完全不变（两个场景复测仍是 0px / 9px）。

**还欠的**：其他会打印招式名的地方（升级学招提示、summary 招式页、AI 用道具
消息等）还没接——它们现在仍画标识符，只有多词招式才看得出来。

## 4. oracle 场景 `battle_move_anim_sting`

配方（照 M583/M584 的形状）：

- ROM 侧：`rom_move_anim_sting_scene_lines` —— 走位 → 39 次翻页 → FIGHT →
  90 帧 → 选招（`set_move 0 40 35` 把第一招换成 POISON STING，必须插在
  **load 之后、战斗开始之前**）→ `wait 133 + N` → shot；
- 端口侧：`rust_enter_rival_battle(..., moves=["POISON_STING","GROWL"])`
  （同一场对手战，只是换招式）+ FIGHT + 81 帧 + A 选第一招，然后**闭环**等到
  `anim.frame >= 19` 抓帧。

帧对齐：端口 tick N 与真机动画第 N 帧等价（端口的第一次 tick 是脚本第 0 帧），
真机自己的 `shot` 抓到的是**落后帧计数器一帧**的帧缓冲，两者合起来
`wait = 133 + N`（SCRATCH 场景是 110 + N，它的偏移是 115）。N = 19 时针在
半程（x2 = 37），屏幕上是"只有针是新东西"的那一档。

实测（2026-09-21，`docs/regression-m857/`）：**0.0%（0px，偏移 [0,0]，
无 bbox）**。

## 5. 顺带修好：`visual_oracle` 的战斗驱动

`rust_enter_rival_battle` 原来靠"传送到对手面前按 A"进战斗。M719 之后原地图的
对手脚本只在 `VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB` 上分支（说的是
"Gramps isn't around"），真正的战斗在那张地图的**踩线**（`(6,8)` 的
`…_RivalBattleTriggerMid` → `…_RivalBattle` → `trainerbattle_earlyrival`）。
也就是说这条驱动在 M719 之后其实已经进不了战斗（oracle 从 M683 起没再整体跑
过，所以一直没暴露）。

修法：注入改成原作的两条 story 状态（`set_var VAR_STARTER_MON 2`、
`VAR_MAP_SCENE_… 3`）+ 传送到 (6,7) 再走一格踩线，然后按 A 翻页到战斗。
影响到的 5 个场景（`battle_oaks_lab_rival` / `battle_moves` / `battle_sendout` /
`battle_move_anim` / `battle_move_anim_growl`）本轮复测：
`battle_oaks_lab_rival` / `battle_moves` / `battle_sendout` 都 **0px**，
`battle_move_anim` 191px（与 M683 记的同一档，仍是 pass），GROWL 9px。

## 6. 审计表前后（`--move-anim-lifetime-audit`）

同一份代码只回退本轮改动量的对照（`/tmp/m857/audit-pre.json` vs
`docs/regression-m857/lifetime_audit.json`）：

| 口径 | 之前 | 之后 |
|---|---:|---:|
| 兜底名字 | 379 | **376** |
| `model_dominated_gt50` 招数 | 17 | **16** |
| `gLinearStingerSpriteTemplate` | 43 帧 / 6 spawns / 2 招 | **不在表里** |
| `gWaterGunProjectileSpriteTemplate` | 24 / 1 / 1 | **不在表里** |
| `gWaterGunDropletSpriteTemplate` | 24 / 3 / 1 | **不在表里** |
| `WATER_GUN` 的 model_share | 0.593 | **0.0** |
| `POISON_STING` 的 model_share | 0.229 | **0.0** |
| `SPIKE_CANNON` 的 model_share | 0.322 | **0.0** |

其余 376 个兜底名字的 `covered_frames` 逐条不变（只有这三个名字被移除，
没有新增）。三个招的脚本总帧数随之变化：WATER_GUN 81 → 117（投掷物 41 帧 +
三个水滴各 57 帧，替代原来一律 25 帧的兜底）、POISON_STING 105 → 101、
SPIKE_CANNON 59 → 55。

## 7. 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1285 passed / 0 failed**（基线 1282 + 3 条新回调测试） |
| `cargo test -p firered-data --lib` | **312 passed**（基线 311 + 1 条显示名测试） |
| `python3 scripts/move_animation_differential.py --selftest` | 三层 **PASS**（Python 侧独立模型同步了三个回调） |
| `python3 scripts/boot_compare.py --output /tmp/m857-boot` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/m857-title` | verdict: **pass** |
| `python3 scripts/main_menu_compare.py --output /tmp/m857-menu --rom-sav ...` | verdict: **pass**（menu 两态 0；no_save 层门控过） |
| `python3 scripts/content_regression.py` | **37/37 pass** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m857-playthrough` | **pass**（13/13 里程碑、467 场战斗、6 次白屏、505.6 s） |
| `python3 scripts/visual_oracle.py --output /tmp/m857-final --scenes bedroom,battle_move_anim_sting` | 校准 3/3（ROM 自比 0、端口自比 0、注入 64px）；bedroom 0px、**battle_move_anim_sting 0px**，两条都 pass |
| 多场景复跑（`/tmp/m857vo2`，7 个场景） | `battle_oaks_lab_rival` / `battle_moves` / `battle_sendout` 0px、`battle_move_anim` 191px（M683 的同一档）、`battle_move_anim_growl` 9px，全部 pass |

证据目录：`notes.md`（本文）、`lifetime_audit.json`（`--move-anim-lifetime-audit`）、
`visual_report.json`（最终那条只加新场景的 oracle 运行）、
`visual_report_multiscene.json`（7 场景复跑）、`rom_needle.tsv`（探针逐帧 dump）、
`frames/`（真机与端口那一帧）、`battery.log`（上面这张表的原始输出）。

## 8. 还欠的 / 不确定

- **`Countdown` 家族的一帧差**（§3.1）：Dirt / MudSlap / TealAlert /
  WeatherBallDown / FireSpread / RockFragment / SparklingStars 等仍按老模型，
  它们用同一个 `StartAnimLinearTranslation` / `TranslateSpriteLinear*` 回调，
  应该也少一帧（各招总帧数会变）。本轮按"不扩到 17 个"的要求没动。
- **`gSlideMonToOffsetAndBackSpriteTemplate`**（32 帧/4 spawns/1 招）在新表的
  第三名，属于可选项，没做。
- **招式显示名的其他渲染点**（§3.3）。
- **水滴的 affine anim**：`gWaterGunDropletSpriteTemplate` 的
  `gAffineAnims_Droplet`（6 帧 −0x10/+0x10 来回）端口没有建模（assets 里只有
  anims，没有 affineAnims）。它的回调/轨迹已经按原作落地、单测覆盖，但**没有
  上 oracle**——Water Gun 场景要在真机上把水滴抓下来，先得把 affine anim 的
  采样补齐。
- **`battle_move_anim`（SCRATCH）仍 191px**：M683 记的两个候选（subpriority/
  绘制顺序、BLDALPHA 的目标层）本轮没碰；它不是本轮目标，且判决仍是 pass。
- 探针 `tools/mgba/stinger_probe.lua` 只 dump `gSprites` 的 x/y/x2/y2/data 与
  `gAnimScriptActive`；OAM 矩阵没有单独 dump（拟合是在 Python 里做的，
  §2）。
