# M572 — 补三个框架级缺口（锚点坐标 / squash / 子弹精灵）+ 修 GRASS_WHISTLE 回归

日期：2026-09-16。范围：`crates/firered-app/src/{move_anim.rs}`、
`scripts/move_animation_differential.py`。

## 0. 一句话

M571 记下的三个"卡住一批头部模板"的框架缺口本轮全部落地：**锚点坐标模型**
（sBattlerCoords + 回调上下文）、**squash 挤压框架**（`SetSpriteSquashParams`/
`RunSpriteSquash`）、**任务中途创建精灵的子弹通道**（含 decomp 的
`gTasks[..].data[idx]--` 存活计数）。框架落地后收掉 11 个头部模板，
兜底覆盖帧 **3645 → 3088（−15.3%）**、`model_share > 0.5` 的招式 **20 → 19**、
默认帧占比 **10.08% → 8.65%**；**GRASS_WHISTLE 回归修好**（delta +106 → **+57**，
即 M571 前的水平）、14 招精测零退步、top50 中位差仍 **+13**（平均 +16.9 → +16.0）。

## 1. 框架一：锚点坐标模型（提交 `ab8cfac`）

decomp 里所有"精灵从谁的锚点飞出去/飞到谁身上"的判定都读
`GetBattlerSpriteCoord`（battle_anim_mons.c:106-150）：

- `BATTLER_COORD_X`/`X_2` = `sBattlerCoords[IS_DOUBLE_BATTLE][position].x`，
  单打档 = 玩家左 **(72,80)**、对手左 **(176,40)**（`:31-38`）；
- `BATTLER_COORD_Y` = 同表的 y；
- `BATTLER_COORD_Y_PIC_OFFSET` = `GetBattlerSpriteFinal_Y(battler, species, TRUE)`
  （`:232-253`）= 图片 y_offset ± 悬浮高度 + 中心 y，玩家侧的背图 **+8**、
  封顶 **104**。

端口新增 `BattlerAnchor`（x/y/x2/y2 + `coord_x`/`coord_y`/`pic_offset_y`/
`pic_offset_y_default`/`pic_top_y`）与 **`AnimCtx`**——回调能拿到的活状态：
调色板淡变单例、两个锚点、**任务可以往里创建精灵的列表**、存活计数。
`SpriteMachine::step`/`TaskMachine::step` 都改签名；两个 battler 精灵按
**64×64 的 `gOamData_BattlerPlayer`/`gOamData_BattlerOpponent`** 建模，
所以 `CalcCenterToCornerVec` 给 `centerToCornerVecY = -32`
（`sCenterToCornerVecTable` 的 square/64×64 档）。

顺带把 **Lunge/Dip 的位移改成直接写锚点的 x2/y2**（`TranslateSpriteLinearById`
的原样，`mon_sprite_offsets()` 改读锚点），渲染侧行为不变。

**未建模**：图片 y_offset 里的**物种**分量（`gPlayerParty` 的 species）与悬浮
高度。已核对：本轮所有目标模板的**生命期都不依赖它**（音符的 y 轨迹不决定
出屏、岩石的初始 y 用 `centerToCornerVecY` 而非图片偏移），所以留成
`pic_offset_y(is_player)` 的两参形式并在此记账。

## 2. 框架二：squash（提交 `b124f71`）

`BattleAnimHelper_SetSpriteSquashParams` / `RunSpriteSquash`
（battle_anim_mons.c:1831-1866）逐字移植成 `Squash`：
`set(x, y, x_end, y_end, duration)` 写 data[8]/[11]/[12]，
`run()` 每帧推进一步、**最后一帧吸附到终值**、返回剩余帧数（0 = 这一腿走完）。

`AnimTask_EruptionLaunchRocks`（battle_anim_fire.c:754-875）按状态机移植：
**case 0 与 case 1 的贯穿**、t1/t2/t3 三个计时器各自的阈值、敌方攻击者的
`y++`（写进锚点）、32 → 5 → 6 → 24 → 8 帧的挤压链、case 6 等场上岩石清空。
岩石（`AnimEruptionLaunchRock`/`UpdateEruptionLaunchRockPos`，`:862-970`）连同
`sEruptionLaunchRockSpeeds` 的七条速度、**每三帧一次的平方发射加速**、
出屏判定（x ∉ [-8, 248]、y ∉ [-8, 120]）一并移植；初始 y 走
`pic_top_y() + 74（玩家）/44（敌方）`。

## 3. 框架三：子弹精灵（提交 `b124f71`）

decomp 的任务会中途 `CreateSprite`，并用 `gTasks[..].data[idx]--` 计数。
端口把这套做成 `AnimCtx` 的两件东西：**`spawned`**（帧末并入精灵表，
下一帧才跑第一次回调）与 **`awaited`**（精灵死亡时回减的存活计数）。

`AnimTask_VoltTackleBolt`（battle_anim_electric.c:985-1076）：case 0 的头位置
（args[0] 四变体：攻击者中心 x / 目标中心 x − 32·side / 出屏 256↔−16）、
case 1 的**每帧一对**（`CreateVoltTackleBolt(...) || CreateVoltTackleBolt(...)`
的短路）、每次调用把 data[3] 推进 ±16px 并按 data[1] 判越界、case 2 等
data[7]（存活螺栓数）归零；螺栓精灵 `AnimVoltTackleBolt`（:1078-1086）
活 **13 次回调**后回减计数。

## 4. GRASS_WHISTLE 回归修好

根因（M571 notes §5）：拿掉两个即时任务后，真正撑住时长的是
`gWavyMusicNotesSpriteTemplate`——它的生命期由**锚点几何**决定。本轮按
`AnimWavyMusicNotes`（effects_1.c:5336-5383）+ `AnimWavyMusicNotes_CalcVelocity`
（:5365-5379，x 方向因子 40）+ `AnimWavyMusicNotes_Step`（:5381-5410，
x ∉ [-16, 256]、y ∉ [-16, 128] 出屏即销毁）移植：

| | M571 前 | M571 后 | M572 后 |
|---|---|---|---|
| GRASS_WHISTLE 计划 | 163 | 114 | **163** |
| delta（ROM 220） | +57 | +106 | **+57** |

音符从玩家锚点 (72, 88) 飞向对手 (176, 40)：`velocX = 40`（1/16 像素每帧）、
`velocY = -18`，第 **74** 步越过 x = 256 出屏——12 个音符（脚本里间隔 4~5 帧
连发）把动画撑到 163 帧。SING 99 → 148、ROAR 113 → 137 一并受益
（后者是 `AnimTask_SlideOffScreen` 真的把对手滑出屏幕）。

## 5. 解锁的头批模板（提交 `4efa163`）

坐标模型让这七个"位置无关、只差瞄准"的回调可以直接读：

| 模板 | 覆盖帧数 | decomp 依据 | 生命期 |
|---|---|---|---|
| `gNeedleArmSpikeSpriteTemplate` | 48 | effects_1.c:3699-3772 | args[4] 倒计时 |
| `gSmallBubblePairSpriteTemplate` | 48 | water.c:779-798 | args[2] 倒计时 |
| `gSparklingStarsSpriteTemplate` | 48 | effects_1.c:4173-4213 | args[5] 倒计时 |
| `gSpecialScreenSparkleSpriteTemplate` | 48 | psychic.c:538-570 + `sAnim_SpecialScreenSparkle` | 1 + 5+5+5+5 帧 |
| `gSpinningSparkleSpriteTemplate` | 48 | mons.c:2188-2198 + `sAnim_SpinningSparkle` | 5×3 + 1 帧 |
| `gMagentaHeartSpriteTemplate` | 48 | effects_2.c:3083-3094 | 第 60 次回调 |
| `gBreathPuffSpriteTemplate` | 44 | effects_2.c:2255-2279 | data[0] = 52 |

加上框架自带的四个名字（`AnimTask_SlideOffScreen` 43、`gWavyMusicNotesSpriteTemplate`
38、`AnimTask_EruptionLaunchRocks` 48、`AnimTask_VoltTackleBolt` 96、
`gEruptionLaunchRockSpriteTemplate`/`gVoltTackleBoltSpriteTemplate`），
本轮共收掉 11 个头部名字，覆盖帧 3645 → 3088 **（−557 帧，正好等于这批名字
在 M571 末的覆盖帧之和）**。

## 6. 数字

| | M571 末 | M572 末 |
|---|---|---|
| `model_share > 0.5` 招式数 | 20 | **19** |
| 走兜底路径的名字 | 404 | **393** |
| 其中真占帧数的 | 175 | **164** |
| 兜底覆盖帧数 | 3645 | **3088** |
| 全体默认帧占比 | 10.08% | **8.65%** |
| 完全由确定模型决定的招式 | 167 / 356 | **184 / 356** |

## 7. 真机对照（`real_machine_compare.txt`）

- 14 招精测：**逐条不变**（ABSORB 仍 +17、DIG 仍 −22、增长/缩短都没有）。
- top50（48/50 量到）：**中位差 +13 → +13**，平均 **+16.9 → +16.0**，
  ±10 内 13 → **14**、±30 内 28 → 28、±45 内 33 → 33；**没有一招变差**。
- 最显眼的一条是 GRASS_WHISTLE（+106 → +57，见 §4）。

## 8. 测试

`move_anim` 用例 43 → **53**（+10）：

- M572 锚点带的对侧映射与 `pic_offset_y` 的 +8/封顶；
- `AnimTask_SlideOffScreen`：目标滑出 50 帧、玩家滑出 28 帧、三个非法 args[0] 不阻塞；
- 音符精灵 75 帧；**GRASS_WHISTLE 回归 163 帧**（并断言音符全部出屏）；
- `Squash` 腿的帧数与终值吸附；`AnimTask_EruptionLaunchRocks` 放出 7 颗岩石、
  80 帧内等干净（含峰值 7 的断言）；
- `AnimTask_VoltTackleBolt` 两条变体：11 颗螺栓 20 帧、17 颗 23 帧（含峰值断言）；
- 七个解锁模板的表驱动帧数（17/22/61/12+32/12/12/54）。

**撤销即红**（人工各改一次）：音符速度置 0 → 音符与 GRASS_WHISTLE 两条 FAILED；
挤压腿 32 → 31 → Eruption 用例 FAILED；螺栓寿命 13 → 25 → 两条螺栓用例 FAILED；
把解锁模板改回默认 25 帧 → 表驱动用例 FAILED。

`scripts/move_animation_differential.py --selftest`：**三层全 PASS**
（356 招 frames + SFX 逐条相同）。本轮顺带修掉复算器里一个真实差异：
**C 的整数除法朝零截断、Python 的 `//` 向下取整**——squash 的步长
`(y_end − y)/duration` 与音符的 `velocY` 都吃这条，已加 `cdiv()` 统一。

## 9. 电池与证据

三电池全跑（每次先 `rm -rf` 输出目录）：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **21/21 pass**（第一次跑后 12 个场景 `ConnectionRefusedError`
  ——debug server 掉线，同一二进制原样重跑 21/21，是环境抖动不是回归） |
| `playthrough_frlg.py` | **m01–m05 全 pass** |
| `visual_oracle.py` | **19 场景全 pass**：18 个 **0px** + `summary_flip` **26px（0.0677%）**，
  校准 **3/3**（ROM 自比对 0px、端口自比对 0px、注入 64px 被抓） |

| 产物 | 内容 |
|---|---|
| `lifetime_audit.json` | `--move-anim-lifetime-audit` 原始输出（393 个残留兜底名字 + 356 招 model_share） |
| `template_ranking.txt` | 完整排序（M571 末 404 名字 × 覆盖帧数 + 本轮残留） |
| `model_sensitivity.json` | 新旧两端口径对照 |
| `real_machine_compare.txt` | 14 招 + top50 的 M571→M572 逐条对照 |
| `move_anim_selftest.txt` | 差分自测三层输出 |
| `content_report.json` / `playthrough_report.json` / `visual_report.json` / `battery.log` | 三电池 |

## 10. 仍未做（下一刀）

- **图片 y_offset 的物种分量**：`BattlerAnchor::pic_offset_y` 现在只有 ±8 与封顶，
  没算 species 的 y_offset/elevation。本轮目标里没有一招的生命期依赖它，
  但"精灵停在猴身上/猴图中心"这类**几何位置**的招式需要它（`InitSpritePosToAnimTarget`
  的 `respectMonPicOffsets` 分支只是位置，不影响寿命）。
- **`gFlyingSandCrescentSpriteTemplate`（48）**：`x + x2 > 240+32` 出屏销毁，
  但它每帧把 `data[3] >> 8` 累进 x2、`x` 起点是 ±64/304——坐标都在手了，
  差的是把它写成步进机；本轮没排上。
- **24 帧档（约 100 个一次性多相动画）**：仍按 M571 的排序表躺着，
  单个只值 24 帧。
- **`AnimTask_HardwarePaletteFade`（48）**：硬件淡变的步进/收尾（`UpdateBlendRegisters`）
  与现有软件淡变单例不同，仍需要单独一个单例模型。
- 双打档的 `sBattlerCoords[TRUE]`（四个槽）没有建模：招式动画只在单打里跑。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `ba903df`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `move_animation_differential.py --selftest`
**三层 PASS**、`cargo test -p firered-app` **994 通过 / 0 失败**、`-p firered-data`
**261 通过**。
