# M582 — 残留头部：硬件淡变 + FlyingSandCrescent + 24/25 帧档批量

日期：2026-09-16。范围：`crates/firered-app/src/move_anim.rs`、
`scripts/move_animation_differential.py`。

## 0. 一句话

M572 记下的两块硬骨头本轮都落地：**硬件淡变单例**（`BeginHardwarePaletteFade`
一族，与软件淡变不是一回事）与 **`gFlyingSandCrescentSpriteTemplate`**（沙带
斜飞）；再按 `template_ranking.txt` 的残留排序批量啃掉 6 个精灵模板 + 5 个
视觉任务。兜底覆盖帧 **3088 → 2652**（−14.1%）、`model_share > 0.5` 的招式
**19 → 17**、默认帧占比 **8.65% → 7.40%**、完全确定招式 **184 → 198**；
14 招精测逐条不变、top50 中位差仍 **+13**。

## 1. 硬件淡变（提交 `74d732e`）

`gPaletteFade` 的硬件分支（palette.c:684-760）与软件分支（`PaletteFade`）是
两套步进：

- `BeginHardwarePaletteFade(blendCnt, delay, y, targetY, reset)` 把
  `delayCounter` 初始化成 `delay`，所以**第一次更新就走 1 个单位**，之后
  每 delay+1 帧再走 1 个；
- 越过 targetY 的那一帧只置 `hardwareFadeFinishing`（并把 y 拨回），
  真正清掉 `active` 的是**下一帧**的 `TransferPlttBuffer → UpdateBlendRegisters`
  ——它在 VBlank 里跑，排在当帧的 `UpdatePaletteFade`（`BattleMainCB2` 里，
  RunTasks 之前）**之前**。

端口的 `HwFade::tick()` 一帧里按真实顺序做这两件事。`AnimTask_HardwarePaletteFade`
（battle_anim_utility_funcs.c:213-227）装成 `TaskMachine::HardwareFade`：
init 里 arm 单例，之后每一步只要单例不 active 就销毁自己——所以任务比淡变本身
多活一帧。

单例放在 `MoveAnim::hw_fade`（与软件淡变各一格；decomp 是同一个 `gPaletteFade`
的两个 `mode`，端口没有招式同时用两者）。

**结果**：ENCORE 182 → 216、FLATTER 105 → 139（两招都是"聚光灯淡出 → 淡入"，
各两次 42 帧的硬件淡变）。

## 2. gFlyingSandCrescentSpriteTemplate（提交 `d80be7a`）

`AnimFlyingSandCrescent`（battle_anim_rock.c:484-523）：沙带在**绝对**位置
x = -64（敌方攻击者且 args[3] 非 0 时翻到 x = 304 并向左飞）起飞，每帧
`data[3] += args[1]`、`x2 += data[3] >> 8`、再把 data[3] 掩到低 8 位
（标准 8.8 定点，`data[]` 是 `s16`，所以负速度的算术右移是对的）。
**只测远端那一侧**：向右飞只看 `x + x2 > 240 + 32`，向左飞只看 `< -32`。

脚本里 SANDSTORM / HEAT_WAVE 各 7 条
`createsprite gFlyingSandCrescentSpriteTemplate, ANIM_ATTACKER, 40, <y>, <vx>, 96, <flip>`
（vx 1984~2816 → 7.75~11 像素/帧，间隔 10 帧连发），最后一条飞 38 帧出屏。

**结果**：SANDSTORM 119 → 128、HEAT_WAVE 121 → 130。

## 3. 24/25 帧档批量（提交 `8542982`）

按 M572 末的覆盖帧排序逐个读源码，本轮收掉：

| 名字 | 覆盖帧 | decomp 依据 | 生命期 |
|---|---|---|---|
| `gHornHitSpriteTemplate` | 52 | `AnimHornHit_Step` | args[2]（clamp [2,0x7F]） |
| `gWebThreadSpriteTemplate` | 44 | `AnimTranslateWebThread` + `InitAnimLinearTranslationWithSpeed` | `(\|dx\| << 8) / args[2]` + 1 |
| `gEyeSparkleSpriteTemplate` | 39 | `AnimEyeSparkle_Step` | 20 帧表 + 1 |
| `gWaterBubbleSpriteTemplate` | 29 | `AnimBubbleEffect_Step` + `sAffineAnim_Bubble` | 0+20 帧 + 1 |
| `gRockFragmentSpriteTemplate` | 28 | `AnimRockFragment` | args[4] 倒计时 |
| `gLargeFlameScatterSpriteTemplate` | 25 | `AnimLargeFlame_Step` | args[2] |
| `AnimTask_AttackerStretchAndDisappear` | 24 | `sStretchAttackerAffineAnimCmds` | 8 + 1 |
| `AnimTask_DefenseCurlDeformMon` | 24 | `DefenseCurlDeformMonAffineAnimCmds` | 16 + 2 |
| `AnimTask_SlackOffSquish` | 24 | `sSlackOffSquishAffineAnimCmds` | 56 + 1 |
| `AnimTask_ShakeAndSinkMon` | 24 | `AnimTask_ShakeAndSinkMon_Step` | args[4] − 1（init 先跑一次） |
| `AnimTask_AttackerFadeFromInvisible` | 24 | `AnimTask_AttackerFadeFromInvisible_Step` | 16 × (args[0]+1) |

**`gWebThreadSpriteTemplate` 的坑**（值得记）：`args[2]` 不是帧数。
`InitAnimLinearTranslationWithSpeed` 把它当"duration"算出每帧速度
`(|dx| << 8) / args[2]` **写回 `data[0]`**（`sTransl_Speed` 与 `sTransl_Duration`
共用 `data[0]`），而 `AnimTranslateLinear` 倒数的正是这个速度——所以 STRING_SHOT
的 18 条 512 是"43 帧"，不是"512 帧"（第一版按 512 写，STRING_SHOT 一度冲到
640 帧，e2e 立刻露馅）。

## 4. 数字

| | M572 末 | M582 末 |
|---|---|---|
| `model_share > 0.5` 招式数 | 19 | **17** |
| 走兜底路径的名字 | 393 | **380** |
| 其中真占帧数的 | 164 | **152** |
| 兜底覆盖帧数 | 3088 | **2652** |
| 全体默认帧占比 | 8.65% | **7.40%** |
| 完全由确定模型决定的招式 | 184 / 356 | **198 / 356** |

## 5. 真机对照（`real_machine_compare.txt`）

- 14 招精测：**逐条不变**（ABSORB +17、DIG −22、其余原样）。
- top50（48/50 量到）：**中位差 +13 → +13**、平均 +16.0 → +15.6、±10 内
  14 → **15**、±30 内 28 → 28、±45 内 33 → 34。
- **一处如实变差**：TICKLE 151 → 147（delta +53 → +57）。根因是
  `gWaterBubbleSpriteTemplate` 的真实寿命 21 帧比 25 帧兜底短——和 M571 的
  GRASS_WHISTLE 是同一类：**兜底常数偶然在替未建模的时长背书**。这轮把水泡
  写实了，TICKLE 里就少了 4 帧；要补回来得找出 TICKLE 脚本里真正撑时长的东西
  （notes §7 记账）。

## 6. 测试

`move_anim` 用例 53 → **57**（+4，含前面两条硬骨头的 3 条）：

- `HwFade` 的更新次数（3/0→10 = 42 次、delay 0 的 0→16 = 18 次、收尾后
  `active` 为假）+ 三个实参下任务的生命期（43/43/19）；
- `gFlyingSandCrescent` 的两条实参（9px/帧 → 39 帧、11px/帧 → 32 帧）；
- 批量表的 12 行（web thread 44 / eye sparkle 22 / water bubble 22 /
  rock fragment 14 / large flame 21 / horn hit 11 / stretch 10 / defense curl 19 /
  slack off 58 / shake-and-sink 30 / fade-from-invisible 33 与 65）。

**撤销即红**（人工各改一次）：把 `HwFade` 的收尾挪进过冲那一帧 → 硬件淡变两条
FAILED；把沙带的判定写成两端都测 → FAILED；把批量表里任一条改回 25 帧 → FAILED。

`--selftest` 三层全 PASS（356 招 frames + SFX 逐条相同）。

## 7. 电池与证据

见 `battery.log`；三份原始 JSON 同目录。

| 产物 | 内容 |
|---|---|
| `lifetime_audit.json` | `--move-anim-lifetime-audit` 原始输出（380 个残留名字 + 356 招 model_share） |
| `template_ranking.txt` | 完整排序（M572 末 393 名字 × 覆盖帧数 + 本轮残留） |
| `model_sensitivity.json` | 新旧口径对照 |
| `real_machine_compare.txt` | 14 招 + top50 的 M572→M582 逐条对照 |
| `move_anim_selftest.txt` | 差分自测三层输出 |
| `content_report.json` / `playthrough_report.json` / `visual_report.json` / `battery.log` | 三电池 |

## 8. 仍未做（下一刀）

按 M582 末的覆盖帧排序（`template_ranking.txt` 的 `M582后` 列）：

| 名字 | 覆盖帧 | 卡在哪 |
|---|---|---|
| `gJumpKickSpriteTemplate` | 44 | `AnimJumpKick → AnimSlideHandOrFootToTarget → AnimTravelDiagonally` 是一条"先定位再沿对角线飞再销毁"的链，要连 `AnimTravelDiagonally` 一起读 |
| `gLinearStingerSpriteTemplate` | 43 | `AnimTranslateStinger` 有多重镜像/角度分支 |
| `gEndureEnergySpriteTemplate` | 40 | **做了也没收益**：sEndureEnergyAnimCmds 是 4+12+4+4 = 24 帧，真实寿命恰好等于 25 帧兜底 |
| `gSlideMonToOffsetAndBackSpriteTemplate` | 32 | 精灵把**锚点**的 x2/y2 存下来、平移再放回（`InitSpriteDataForLinearTranslation` + 自己的 x2 反馈），需要新的步进机 |
| `AnimTask_FrozenIceCube` / `AnimTask_RolePlaySilhouette` / `AnimTask_MonToSubstitute` / `AnimTask_AcidArmor` / `AnimTask_CreateSurfWave` | 各 24 | 都会创建自己的精灵或加仿射层，得连它们的精灵一起读（RolePlay 还要物种信息——`pic_offset_y` 的物种分量，M572 记的那个缺口） |
| `AnimTask_AirCutterProjectile` / `AnimTask_WaterSpoutRain` / `AnimTask_Rollout` / `AnimTask_TormentAttacker` / `AnimTask_GlareEyeDots` / `AnimTask_Flash` | 各 24 | 多相步进机（发射/循环/闪烁），逐个读源码 |
| `AnimTask_GetRolloutCounter` / `AnimTask_IsPowerOver99` / `AnimTask_FlashAnimTagWithColor` / `AnimTask_SetCamouflageBlend` / `AnimTask_ShakeBattleTerrain` | 各 24 | 依赖对战状态量（rollout 计数、招式威力、地形）或写入调色板，端口现在按中立默认走 |
| 其余约 110 个名字 | ≤24 | 同上，`template_ranking.txt` 有完整名单 |

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `e87565e`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **23/23**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1054 通过 /
0 失败**、`-p firered-data` **270 通过**、`move_animation_differential.py --selftest`
**三层 PASS**（356 招帧数与 SFX 与 Python 镜像逐条一致）。
