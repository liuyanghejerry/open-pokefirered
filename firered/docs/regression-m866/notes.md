# M866 — 招式动画精灵的 `affineAnims` 运行器 + 渲染，以及 Water Gun 的 oracle 逐帧测量

日期：2026-09-21。范围：`scripts/gen_move_anim_sprites.py`（抽取
`affineAnims`）、`crates/firered-data/src/move_anim_gfx.rs`（数据模型）、
`crates/firered-app/src/move_anim.rs`（运行器 + 精灵接线 + 单测）、
`crates/firered-app/src/battle.rs`（OAM 矩阵 + 混色 operand 的展开 + 单测）、
`scripts/visual_oracle.py`（Water Gun 场景接线）、`docs/regression-m866/`（证据）。

## 0. 缺口（M857 §8 自己记下的）

> **水滴的 affine anim**：`gWaterGunDropletSpriteTemplate` 的
> `gAffineAnims_Droplet`（6 帧 −0x10/+0x10 来回）端口没有建模（assets 里只有
> anims，没有 affineAnims）。它的回调/轨迹已经按原作落地、单测覆盖，但**没有
> 上 oracle**——Water Gun 场景要在真机上把水滴抓下来，先得把 affine anim 的
> 采样补齐。

本轮把这条补上：抽取 + 运行器 + 渲染接线 + 单测都做了，**水滴的帧在 oracle 里
已经 0 px**（§6/§7）；但**场景最终没有注册**，卡在一个本轮才发现、与 affine 无关
的**战斗消息流缺口**上（§8）。

## 1. 原作语义（逐行）

`union AffineAnimCmd`（include/sprite.h:100-148）四种命令、三个哨兵 type：

```c
#define AFFINEANIMCMDTYPE_LOOP 0x7FFD   /* struct AffineAnimLoopCmd {type,count} */
#define AFFINEANIMCMDTYPE_JUMP 0x7FFE   /* struct AffineAnimJumpCmd {type,target} */
#define AFFINEANIMCMDTYPE_END  0x7FFF   /* struct AffineAnimEndCmdAlt {type,val} */
#define AFFINEANIMCMD_FRAME(_xScale, _yScale, _rotation, _duration) …
#define AFFINEANIMCMD_END       {.type = AFFINEANIMCMDTYPE_END}   /* ← 没有参数 */
```

`Sprite` 侧的状态与执行（src/sprite.c）：

| 原作 | 行 | 语义（端口逐条照抄） |
|---|---|---|
| `BeginAffineAnim` | 1063-1078 | 只在 `ST_OAM_AFFINE_ON` **且**表的第一条不是 `0x7FFF` 时启动：重置状态、取第 0 条 frame、`ApplyAffineAnimFrame`、`delayCounter = frameCmd.duration`（**已被那一步减过 1**，见 §3 的坑二）、`affineAnimBeginning = FALSE` |
| `ContinueAffineAnim` | 1080-1100 | 每帧：`delayCounter` 非 0 → `AffineAnimDelay`；`affineAnimPaused` → 原地不动；否则 `animCmdIndex++` 后按 type 分派（frame/loop/jump/end） |
| `AffineAnimDelay` + `DecrementAffineAnimDelayCounter` | 1106-1114 / 1285-1290 | 延迟帧**每帧**再叠一次该 frame 的相对量（这就是插值），paused 时既不减计数也不叠 |
| `ApplyAffineAnimFrame` | 1320-1340 | `duration != 0`：**先 `duration--`** 再叠相对量（所以一条 `dur=6` 的 frame 一共叠 6 次）；`duration == 0`：**绝对设值**（xScale/yScale/`rotation << 8`）再走一次"零相对量"（这一步只为重算矩阵） |
| `AffineAnimCmd_frame` | 1172-1178 | 取 frame、`ApplyAffineAnimFrame`（把 `frameCmd.duration` 减到 5）、`delayCounter = frameCmd.duration` = 5——加上 apply 里那一次，`dur=6` 的 frame 正好叠 6 次 |
| `AffineAnimCmd_jump` | 1159-1168 | 游标 = target，**立刻**取落点那条 frame 并 apply，延迟同样 arm 成 `dur - 1` |
| `AffineAnimCmd_end` | 1164-1170 | `affineAnimEnded = TRUE`、游标回退一格、叠一次零相对量 |
| `AffineAnimCmd_loop` / `Begin/ContinueAffineAnimLoop` / `JumpToTopOfAffineAnimLoop` | 1113-1157 | 首过 arm `loopCounter`，之后每过减一；两种都跳到**上一个 LOOP 命令之前**，然后递归 `ContinueAffineAnim` |
| `ApplyAffineAnimFrameRelativeAndUpdateMatrix` | 1292-1305 | 两个 scale 相加、`rotation = (rotation + (rot << 8)) & ~0xFF`；`ConvertScaleParam`（1306-1310）= `0x10000 / scale`；`ObjAffineSet` 出 OAM 矩阵 |
| `AnimateSprites` → `AnimateSprite` | 304-318 / 897-903 | 每帧先跑精灵自己的 callback，再走 `AnimateSprite`（帧表 + affine 运行器）——端口把 `affine.tick()` 放在 `machine.step()` 之后、`age += 1` 之前 |

本轮用到的两个模板（都在原作里指着同一张表）：

* `gWaterGunDropletSpriteTemplate`（src/battle_anim_water.c:336-345）：
  `.oam = &gOamData_AffineDouble_ObjBlend_16x16`、`.affineAnims = gAffineAnims_Droplet`；
* `gAcidPoisonDropletSpriteTemplate`（src/battle_anim_poison.c:142-151）：同一张表；
* 表本体 `sAffineAnim_AcidPoisonDroplet`（src/battle_anim_poison.c:130-140）：
  `FRAME(-0x10, +0x10, 0, 6)` / `FRAME(+0x10, -0x10, 0, 6)` / `JUMP(0)` ——
  所以水滴在整段飞行里 1:1 上下抖 ±0x10（**没有** `END`，靠 `JUMP(0)` 无限循环）。

## 2. 抽取（`scripts/gen_move_anim_sprites.py`）

`parse_templates` 现在读 `.affineAnims`，新增 `resolve_affine_table(sym, cache)`：
`gDummySpriteAffineAnimTable` / 空 → `(None, None)`；否则回表名 + 每个 variant 的
命令列表（`{"op":"frame", x, y, rot, dur}` / `jump{target}` / `loop{count}` /
`end`）。每个模板多一个字段 `"affine": {"table": …, "variants": [...]}` 或
`null`；新增 `--check`（重算并与磁盘上的 JSON 对比）。

一次生成的实际数字：

| 项 | 值 |
|---|---:|
| 脚本用到的模板 | 321 |
| 落进 JSON 的模板 | 312 |
| tag（图块 + 调色板） | 178 |
| gfx blob | 424448 B |
| 兜底（dummy-anim fallbacks） | 0 |
| 没有 affine 动画（`gDummySpriteAffineAnimTable`） | 206（= 197 + 9 个没有图的工具模板） |
| **有真表的模板** | **115** |
| **不同的表** | **87** |
| 命令数（frame/jump/loop/end） | 400 / 57 / 16 / **127** |
| 一张表被多个模板共用 | `sAffineAnims_HitSplat` 7 个、`gGrowingRingAffineAnimTable` 4 个、`sAffineAnims_BasicRock` 4 个 |
| variant 数分布 | 1 个 72 张、2 个 24 张、3 个 8 张、4 个 8 张、5 个 1 张、8 个 2 张 |

**踩到的坑：`AFFINEANIMCMD_END` 没有参数**。旧的正则是
`AFFINEANIMCMD_(FRAME|JUMP|LOOP|END)\(([^)]*)\)`，而 `END` 的宏展开是
`{.type = AFFINEANIMCMDTYPE_END}`、源码里写作裸的 `AFFINEANIMCMD_END,`（没有
括号）——所以 187 处 `AFFINEANIMCMD_END` **一条也没被解析出来**（第一版 JSON 的
`end` 计数是 0）。本轮给它单独一条分支（`…|AFFINEANIMCMD_END\b`）后，数据里
多了 127 条 `end`（只在被引用到的表里）。

对渲染的实际影响是**零**：运行器把"游标越过表尾"与 `AffineAnimCmd_end` 当同一
件事处理（`ended = true` + 游标回退一格），两者视觉等价；补上之后数据才与
decomp 逐命令一致，`--check` 干净。

```
$ python3 scripts/gen_move_anim_sprites.py --check
used templates: 321
checked
```

## 3. 数据模型 / 运行器 / 渲染接线

**数据模型**（`crates/firered-data/src/move_anim_gfx.rs`）：新增
`AffineOp`（serde `tag = "op"`，四种）与 `AffineGfx { table, variants }`；
`TemplateGfx` 加 `#[serde(default)] pub affine: Option<AffineGfx>`——`None` 与
"只有一条 END 的 dummy 表"在抽取期就分开了（原作 `BeginAffineAnim` 的
`type != 32767` 判断）。

**运行器**（`crates/firered-app/src/move_anim.rs`）：`struct AffineAnim`
（:156）持有 `anim_num / cmd_index / delay / loop_counter / x_scale / y_scale /
rotation / beginning / ended / paused`，方法 `start`(:193) / `op`(:206) /
`apply_frame`(:216) / `add_relative` / `begin` / `step`(:261) /
`jump_to_top_of_loop`(:323) / `tick`(:338) / `matrix`(:350)。

* `apply_frame`：`dur != 0` → 叠相对量 + `delay = dur - 1`（原作"先 `duration--`
  再叠"的那一步）；`dur == 0` → 绝对设值 + `delay = 0`；
* `step`：`delay != 0` 的每帧都再叠一次（paused 时不减不叠）；否则游标 ++ 后
  分派 frame/jump/loop/end（`End` 与 `None` 同路：`ended = true` + 游标 --）；
* `matrix`：`0x10000 / scale` + 正弦表 → 交给
  `battle::obj_affine_matrix_scaled`（原来的 `obj_affine_matrix` 拆出带
  x/y scale 的版本，两条路共用）。

`AnimSprite` 加 `pub affine: Option<AffineAnim>`（:396）：三处构造点里，两处
（测试/非模板路径）是 `None`，`create_sprite` 一处按模板的 `affine` 表取
**variant 0** 建 `AffineAnim::new`（:2490-2493，对应 `StartSpriteAffineAnim` 的
默认 variant）；精灵循环里 `machine.step()` 之后、`age += 1` 之前调
`affine.tick()`（:2013-2015）。

**渲染**（`crates/firered-app/src/battle.rs`）：`MoveAnim::sprite_matrix(sp)`
（`move_anim.rs:1910`）优先给 affine 运行器的矩阵，没有 affine 的精灵回落到
`sp.sprite_rot` → `obj_affine_matrix`。`draw_anim_sprite_blended` 里的采样
（`((a*dx + b*dy) >> 8) + w/2`）本来就是按矩阵写的，所以换矩阵这一处就够——
Water Gun 的水滴因此第一次真的被"斜着采样"。

**踩到的坑（二）：`delayCounter` 该是"减过 1 的 duration"**。原作里
`AffineAnimCmd_frame` / `AffineAnimCmd_jump` 都是

```c
frameCmd.duration 在 ApplyAffineAnimFrame 里被 --   →  delayCounter = frameCmd.duration   /* = dur - 1 */
```

（`ApplyAffineAnimFrame` 收的是**指针**，`frameCmd->duration--` 改的就是调用方的副本；
帧动画那边 `BeginAnim` / `AnimCmd_frame` 里同一条 `if (duration) duration--`，
src/sprite.c:918-925 / 976-980 也是同一个意思。）

端口第一版在 `step` 的两个分支里又写了 `self.delay = dur;`，把 `apply_frame`
已经 arm 好的 `dur - 1` **覆盖回 dur**——于是每条帧被叠加 **7 次**（进来 1 次 +
延迟 7 次），而原作是 6 次。**是"水滴 scale 序列"那条单测抓出来的**：它把
`sAffineAnim_AcidPoisonDroplet` 的逐帧 scale 全钉死，第 13 帧读到 `(0x110, 0xF0)`
而不是 `(0xF0, 0x110)`（多叠了一格）。修掉后序列是

```
tick  1..6   0xF0→0xA0（第一条 frame 叠 6 次）
tick  7..12  0xB0→0x100（第二条 frame 叠 6 次，回到 1:1）
tick 13      0xF0 …（JUMP(0) 重启第一条）
```

`x + y == 0x200` 在整段里恒成立（只换两轴）。对 oracle 的抓帧**没有影响**：水滴
是在第 44 帧抓的、而它起飞才 4~5 帧（第一条 frame 还没走完），6 步与 7 步在这
之前完全一样——所以 §6 的数字改前改后逐项相同（这也是为什么这个 bug 需要单测
才抓得住，而不是靠截图）。

## 4. 单测

`crates/firered-app/src/move_anim.rs`（6 条）：

* `affine_anim_frames_add_and_jump_restarts`：`dur != 0` 叠、`dur == 0` 设、
  `JUMP` 之后按落点那条重来；
* `droplet_affine_table_wobbles_the_scales`：**拿 assets 里那张真表**逐帧钉死
  scale 序列（0xF0→0xA0 / 0xB0→0x100 / JUMP 重启 / `x + y == 0x200`）——
  §2 末尾那个"7 步 vs 6 步"的 bug 就是它抓出来的；
* `affine_anim_zero_duration_sets_the_scales`：零时长是**设值**不是叠加；
* `affine_matrix_converts_scales_and_rotation`：`0x200` → `0x80`、
  四分之一转交换两轴；
* `droplet_templates_carry_the_shared_affine_table`：Water Gun / Acid 两个模板
  都指着 `gAffineAnims_Droplet`（3 条命令），dummy 表的模板 `affine` 为 `None`；
* `water_gun_spawns_its_wobbling_droplets`：整条 WATER_GUN 脚本跑完，3 只水滴、
  每只都带 affine 运行器、总帧数 ≥ 100（M857 的审计值是 117）。

`crates/firered-app/src/battle.rs`（1 条，M866 新增）：

* `anim_alpha_blend_expands_its_operands_mgbas_way`：§7 的算术（`(180, 49)` 在
  `setalpha 12,8` 下必须是 ROM 的 160，而不是端口原始值的 159）。

原有的三条 affine 表寿命测试（`grow_and_shrink_runs_its_affine_table` 50 帧、
`deep_inhale_runs_its_affine_table` 66 帧、`stretch_target_up_runs_its_affine_table`
23 帧）现在走的也是这个运行器（`RunAffineAnimFromTaskData` 的 `affineAnimEnded`）。

## 5. ROM 侧的测量

探针：`tools/mgba/stinger_probe.lua`（M857 的工具，直接读 EWRAM 的
`gAnimScriptActive` 与 `gSprites`）。同一份 savestate
（`battle_oaks_lab_rival.ss1`）、同一段驱动：

```
M857_MODE=dump M857_STATE=/tmp/m859-full/states/battle_oaks_lab_rival.ss1 \
  M857_FROM=<按下那一帧> M857_FRAMES=140 M857_MOVE=55 M857_PP=25 M857_TAG=10155 \
  M857_OUT=/tmp/m866/rom_wg.tsv /tmp/mgba-headless <rom.gba> tools/mgba/stinger_probe.lua
```

| 招 | `M857_MOVE` | dump 里第一个 `anim=1` 落在第几帧 | 用途 |
|---|---:|---:|---|
| POISON STING | 40 | **133** | 校准：与 M857 场景的 `MOVE_ANIM3_PRESS_OFFSET = 133` 逐帧相同 |
| WATER GUN | 55 | **119** | 本场景的 `MOVE_ANIM4_PRESS_OFFSET = 119` |
| BUBBLE BEAM | 61 | 125 | 交叉验证（换个招，偏移跟着变，说明量的是消息长度而不是常数） |

（原始 dump 在 `rom_watergun_probe.tsv` / `rom_poisonsting_probe.tsv` /
`rom_bubblebeam_probe.tsv`；`f=20210 set_move slot0 move 10 -> 55 (PP 25, checksum F832)` 是补丁那一行，
紧跟其后的 `f=24002 anim=0` 才是 dump 的第 0 帧））

抓帧：`M857_SHOT=/tmp/m866/romshots2` 写了 `f0000..f0209.png`（`f0000` 是按下
那一帧），对应关系是**动画第 N 帧 = `f(119+N)`**。场景取 `MOVE_ANIM4_FRAME = 44`，
即 ROM 的 `f0163` —— 那一帧水滴飞在半路、正在抖。

## 6. oracle：结果与卡点

局部跑（`--scenes bedroom,battle_move_anim,battle_move_anim_growl,
battle_move_anim_sting,battle_move_anim_watergun`，`bedroom` 是校准要求）：

| 场景 | diff | 判决 |
|---|---:|---|
| bedroom（对照） | 0 px | pass |
| battle_move_anim（SCRATCH） | 182 px（M857 时是 191） | pass |
| battle_move_anim_growl | 9 px | pass |
| battle_move_anim_sting | 0 px | pass |
| **battle_move_anim_watergun** | **549 px**（bbox `[76,138,205,152]`） | **needs_review** |

**关键**：549 px 的 bbox 全在消息框的第二行（y 138-152）里——**画面（y < 96）
一个像素都不差**。也就是说 M866 自己的东西（affine 运行器 + OAM 矩阵 + 混色）
在真机帧上是 0 px，红的是别的东西（§8）。证据：`oracle_move_anims.json`、
`frames/cmp_battle_move_anim_watergun.png`（探针自己出的合成对照，左 ROM、
右端口、下面带 DIFF 行）、`frames/rom_battle_move_anim_watergun.png` /
`frames/ours_battle_move_anim_watergun.png`（两边各自的原始帧）、以及
`frames/text_cmp.png`（消息框放大：上面 ROM、下面端口）、`frames/drop_zoom.png`
（水滴放大）。

## 7. 8 px 的根因：混色 operand 的展开方式（本轮修掉）

第一次跑（水滴帧还是 8 px 红）时，8 个像素全在水滴自己的 bbox
`(171,50)-(176,57)` 上，每个都是"某一通道恰好差一个 5-bit 步长"。把它们逐个
解出来，两边用的是**同一个 src、同一个 dst**，差别只在展开方式：

| 像素（通道） | ROM | 端口（改前） | src5 | dst5 | 硬件 5-bit | mGBA 8-bit | 端口 8-bit |
|---|---|---:|---:|---:|---:|---:|---:|
| (176,50) G | 160 | 159 | 22 | 6 | 19 | **160** | 159 |
| (175,51) R | 168 | 167 | 22 | 8 | 20 | **168** | 167 |
| (174,53) R | 168 | 167 | 22 | 8 | 20 | **168** | 167 |
| (175,55) G | 152 | 151 | 16 | 13 | 18 | **152** | 151 |
| (173,56) G | 152 | 151 | 16 | 13 | 18 | **152** | 151 |
| (174,56) R | 232 | 231 | 17 | 31 | 28 | **232** | 231 |
| (171,57) R | 232 | 231 | 17 | 31 | 28 | **232** | 231 |
| (172,57) R | 232 | 231 | 17 | 31 | 28 | **232** | 231 |

* mGBA（oracle 的参照系）把 5-bit 展开成 8-bit 用 `(v << 3) | (v >> 2)`
  （v=25 → 206、v=30 → 247，帧里到处都在）；
* 端口的 palette 走的是 gbagfx 的 `v * 255 / 31`（v=25 → 205、v=30 → 246）；
* 两者差 1 个 8-bit 单位，平时被 oracle 的 5-bit 量化吃掉，但**混色的除法一
  截断就会跨一个 5-bit 桶**（159/160 正好卡在 `>>3` 的边界上）。

修法（`battle.rs` 的 `draw_anim_sprite_blended`）：混色前把两个 operand 都按
mGBA 的方式重新展开——`expand5`（先把 8-bit 读回 5-bit，再 `(v<<3)|(v>>2)`），
混色本身仍按原式 `(src*EVA + dst*EVB)/16` 截断（这条 12/8 的式子与硬件 5-bit
域里的 `(12s+8d)>>4` 在 operand 是 8 的倍数时完全等价）。上表第三列起就是
**8 个像素逐个解出来的数**，8/8 全中。

**为什么跟 mGBA 而不是跟硬件**：硬件的真值（上表"硬件 5-bit"列）反而与端口
改前同桶（19/19），mGBA 是那个"多一格"的；但 oracle 的判据就是 mGBA 的截图，
而端口本来就在 8-bit 域里做这个混色（M679 定的 `(src*EVA + dst*EVB)/16`），
所以让 operand 的展开跟着 mGBA 才是自洽的。改了之后：水滴帧 8 px → **0 px**，
SCRATCH 的斩击 191 px → **182 px**（也在同一档误差里），growl / sting 的
数字**没动**（9 / 0），bedroom 仍是 0。

（§3 末尾那个"7 步 vs 6 步"的 affine 修正之后，这一组数字**逐项重测仍相同**：
抓帧那一刻水滴只起飞了 4~5 帧，第一条 frame 还没叠完，6 步与 7 步在这之前没有
差别。）

## 8. 为什么场景没有注册：消息流缺口（本轮新发现）

把混色修掉之后，Water Gun 场景只剩**消息框**的 549 px。逐帧看两边的框：

* ROM：`CHARMANDER used` / `WATER GUN!`，从动画第 11 帧起就不再变；
* 端口：`CHARMANDER used` / `WATER GUN! It's not very effective!`。

原因是端口把"招式名"和"效果文字"塞进了同一行
（`battle.rs:4490-4505` 的 `self.message = vec![…, format!("{}! {}", move_label(move_name), extra)]`），
而原作的顺序是（data/battle_scripts_1.s:248-272）：

```
attackstring            ← "{攻方} used\n{招式}!"（行 2 只有招式名）
ppreduce
critcalc / damagecalc / typecalc
attackanimation
waitanimation           ← 等动画脚本自己跑完
…
resultmessage           ← 这里才印 "It's not very effective…"
```

`resultmessage` 是一条独立命令（`Cmd_resultmessage`，
src/battle_script_commands.c:1930-2017；文字 `sText_NotVeryEffective` =
"It's not very effective…"）——**在动画结束、扣完血之后**才出现。

同一个缺口还有第二个症状：**端口的实机动画会在 ~62 帧被杀掉**。drive 自己的
log（`port_frames.json`）里 `Move_WATER_GUN` 只走到第 61 帧，接着就是
`Move_STRUGGLE`（下一击的动画把它顶掉了）；而

* 端口自己的 WATER_GUN 脚本是 **117 帧**（`water_gun_spawns_its_wobbling_droplets`
  单测 + M857 的审计值）；
* ROM 在抓到的最后一帧（`f0207`，动画第 88 帧）画面还在动（与 `f0000` 的场区
  差 134 px）。

也就是原作脚本里的 `waitanimation` 端口没有对应物——战斗流程按消息时钟推进，
动画只是被"顺手换掉"。所以：

* 场景只能抓到动画第 44 帧（再往后端口就没有水滴了；最初写的 190 帧是
  `AssertionError: battle_move_anim_watergun: never reached Move_WATER_GUN frame 190`）；
* 就算抓到了，消息框的内容也不同。

两条都属于**战斗消息流**（M867 级别）而不是本轮范围，所以
`scripts/visual_oracle.py` 里把场景**接线保留、注册去掉**（`SCENES` 里没有
`battle_move_anim_watergun`），常量旁边写了这条卡点的原文，等 `resultmessage`
+ `waitanimation` 落地后把它加回 `SCENES` 就是一条现成的 0 px 门控。

## 9. `blocking_dependencies.py` 前后对比

`python3 scripts/blocking_dependencies.py --out …`（本轮前后各一次；前 =
`/tmp/m857-deps.md`，后 = 电池里的 `blocking_dependencies.md`）：

| 项 | M857 | M866 |
|---|---:|---:|
| `fallback_names` | 380 | **380** |
| `model_dominated_gt50` | 17 | **17** |
| `gWaterGunProjectileSpriteTemplate` | 24 帧 / 1 spawn / 1 招 | **24 / 1 / 1** |
| `gWaterGunDropletSpriteTemplate` | 24 帧 / 3 spawns / 1 招 | **24 / 3 / 1** |
| `gSludgeProjectileSpriteTemplate` | 24 / 11 / 1 | **24 / 11 / 1** |

动画层那张表**逐行相同**（只有并列名的排序不同）。这是预料之中的：那份审计量
的是**兜底寿命**（没移植的回调/任务）占了多少帧，而 affine 动画属于"已经移
植"的部分——本轮补的是采样，不是兜底。所以这一轮的成果**不该**在这张表上体现，
表没动才是对的。

## 10. 电池（全量）

`cargo build -p firered-app --release && bash scripts/battery.sh --out /tmp/m866-battery
--rom-sav /private/tmp/m851b/rom.sav`（21 个阶段，全部串行；这一轮跑的**就是最
终代码**——§3 那个"6 步 vs 7 步"的修正在内）：

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS（**1311 passed / 0 failed / 10 ignored**） | 54s |
| data_tests | PASS（**313 passed**） | 3s |
| web_check | PASS | 2s |
| content | PASS（37/37） | 34s |
| **oracle（44 场景，严格）** | **PASS** | 258s |
| playthrough | PASS（13/13） | 484s |
| boot / title / menu | PASS | 25s / 69s / 40s |
| field_move / level_up / dex | PASS | 293s / 10s / 13s |
| evolution | PASS | 21s |
| coverage / coverage_calibrate | PASS | 1s / 7s |
| story_text / pokemon_data / trainers_data / field_moves_table / move_anim | PASS | 0s / 0s / 0s / 1s / 0s |
| blocking | REPORT（不当闸门） | 0s |
| **合计** | **exit 0** | **21 分 55 秒** |

电池里的 oracle 明细（`battery.log` 与 `oracle/`）：

| 场景 | diff | 判决 |
|---|---:|---|
| bedroom / battle_oaks_lab_rival | 0 / 0 px | pass |
| battle_move_anim（SCRATCH） | 182 px | pass |
| battle_move_anim_growl | 9 px | pass |
| battle_move_anim_sting | 0 px | pass |
| calibration（rom_self / ours_self / 注入检出） | 0 / 0 / 64 px | ok |

（Water Gun 场景不在 `SCENES` 里，所以电池的 44 场景与 M865 一致；它的数字在
§6 的局部跑里。）

## 11. 还欠的 / 不确定

* **战斗消息流**（§8）：`resultmessage` / `waitanimation` 两条都在原作的
  battle script 里，端口没有；修之前 Water Gun（以及任何"效果文字 + 长动画"的
  招）都不可能拿上 oracle 门控。这是场景没注册的唯一原因。
* **affine 旋转没有真机证据**：`matrix()` 的旋转走 `rotation >> 8` 的正弦表，
  单测覆盖了，但被引用的 115 个模板里没有一个在真机帧上单独验过旋转
  （POISON STING 的针是回调 `TrySetSpriteRotScale` 转的，不是 affine 表）；
  水滴那张表里 `rot` 恒为 0。
* **`paused` 路径只有单测**：`affineAnimPaused` 只有回调会置位，端口还没有
  哪个回调置过它。
* **`end` 命令**现在进了数据（127 条），但运行器里 `End` 与"越过表尾"是同路
  的，所以这条路径仍然只被单测显式走到；真正的差别要等某个表的 `END` 后面还
  有命令（原作里没有）。
* **场景的 ROM 抓帧**依赖 `/tmp/m859-full/states/battle_oaks_lab_rival.ss1`
  这个 savestate 与 `/tmp/m866/romshots2` 的 PNG（重抓一次约 2 分钟，命令在
  §5）；换机器后要重跑探针。
