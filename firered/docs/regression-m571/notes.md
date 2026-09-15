# M571 — 招式动画生命期第二批：按覆盖帧数排序，移植头部模板

日期：2026-09-16。范围：`crates/firered-app/src/{move_anim.rs,main.rs}`、
`scripts/move_animation_differential.py`。

## 0. 一句话

给解释器装上"生命期归因"埋点：逐个把兜底的默认生命期（`DEFAULT_SPRITE_LIFETIME`
= 25、`HIT_SPLAT_LIFETIME` = 8、`MON_MOVE_LIFETIME` = 9）置 0 再跑一遍 356 招，
得到**每个兜底名字真正占用的帧数**，据此排序、逐个按 decomp 源码移植。
本轮移植 22 个名字，覆盖掉全部兜底帧的 **26.1%**（4930 → 3645 帧），
`model_share > 0.5` 的招式 **34 → 20**，全体默认帧占比 **13.8% → 10.1%**；
14 招精测**零退步**（ABSORB 变好），top50 中位差 **+16 → +13**。

## 1. 排序方法（以及为什么不用出现次数）

工具：`./target/release/firered-app --move-anim-lifetime-audit OUT.json`
（M571（一）新增；`spawn_log` 记录每一次 `createsprite`/`createvisualtask`
是不是走了兜底，`zero_all_defaults` / `zeroed` 是反事实开关）。

- **覆盖帧数（`covered_frames`）**：把**只这一个**名字的兜底生命期换成 0，
  重跑 356 招，累加每招的帧数差。它回答的是"移植这一个模板，全局能少多少
  个被猜出来的帧"。
- **出现次数不可用**：出现 80 次的 `gAbsorptionOrbSpriteTemplate` 只占 94 帧，
  而出现 12 次的 `gBowMonSpriteTemplate` 占 180 帧；反过来，出现 8 次的
  `gZapCannonSparkSpriteTemplate` 占 **0 帧**（它从来不在关键路径上——脚本在
  它死之前就 `end` 了）。按次数排序会把 60 多个"占 0 帧"的名字排到前面。
- 反事实用"置 0"而不是"换成真实值"：真实值就是我们要算的东西；置 0 是
  一个可计算的**下界**，差额即该名字占用的帧数。

数字（M571 前有 442 个名字走过兜底路径，其中 **195 个真的占帧数**，合计 4930 帧
= 356 招总帧数 40954 的 12.0%）：

| top N | 覆盖帧数 | 占比 |
|---|---|---|
| 1 | 180 | 3.7% |
| 5 | 575 | 11.7% |
| 10 | 944 | 19.1% |
| 20 | 1424 | 28.9% |
| 25 | 1664 | 33.8% |
| 32 | 1964 | 39.8% |
| 40 | 2233 | 45.3% |
| 50 | 2473 | 50.2% |
| 60 | 2713 | 55.0% |
| 80 | 3193 | 64.8% |
| 100 | 3673 | 74.5% |
| 125 | 4250 | 86.2% |
| 200 | 4930 | 100.0% |

**头部很陡、长尾很厚**：前 10 个名字吃掉 19%，但从第 41 名起每个名字只值
24 帧（一次出现 × 24 帧差），要凑到 60% 得移植 80 个名字、80% 得 125 个。
所以本轮按"头部"收手，把完整排序留在 `template_ranking.txt`。

完整排序（M571 前 442 个名字 + 移植后残留）见 `template_ranking.txt`，
原始审计 JSON 见 `lifetime_audit.json`。

## 2. 移植清单（22 个名字，覆盖 1285 帧）

精灵侧（`sprite_machine`）：

| 模板 | 覆盖帧数 | decomp 依据 | 移植后的生命期 |
|---|---|---|---|
| `gBowMonSpriteTemplate` | 180 | `battle_anim_effects_1.c:4451-4556` AnimBowMon 四变体相链 | args[0] 0/1/2/其余 → 13/7/13/1 帧 |
| `gAbsorptionOrbSpriteTemplate` | 94 | `:2357-2373` AnimAbsorptionOrb_Step | `Countdown { left: args[3] }`（args[3] 数到 0 后再一帧） |

任务侧（`cmd_createvisualtask`）：

| 任务 | 覆盖帧数 | decomp 依据 | 移植后的生命期 |
|---|---|---|---|
| `AnimTask_ShakeTargetBasedOnMovePowerOrDmg` | 104 | `battle_anim_mon_movement.c:872-940` | args[2]×(args[1]+1) |
| `AnimTask_SetGrayscaleOrOriginalPal` | 99 | `battle_anim_dark.c:869-914` | 即时（init 里 Destroy） |
| `AnimTask_MetallicShine` | 96 | `battle_anim_dark.c:769-862` | 3×32 = 96 帧 |
| `AnimTask_BlendBattleAnimPalExclude` | 83 | `battle_anim_utility_funcs.c:75-116` → `StartBlendAnimSpriteColor` | a1+\|a3−a2\|×(a1+1) |
| `AnimTask_MusicNotesClearRainbowBlend` | 72 | `battle_anim_effects_1.c:5317-5325` | 即时 |
| `AnimTask_MusicNotesRainbowBlend` | 72 | `battle_anim_effects_1.c:5289-5316` | 即时 |
| `AnimTask_BlendParticle` | 48 | `battle_anim_utility_funcs.c:163-168` → 同上 | a1+\|a3−a2\|×(a1+1) |
| `AnimTask_DeepInhale` | 48 | `battle_anim_effects_3.c:3400-3432` + `sDeepInhaleAffineAnimCmds:768` | 4+16+4+24+16 = 64 帧 +1 |
| `AnimTask_GrowAndShrink` | 48 | `battle_anim_effects_2.c:533-539,2237-2252` | 12+24+12 = 48 帧 +1 |
| `AnimTask_RemoveSpotlight` | 48 | `battle_anim_effects_3.c:1676-1688` | 即时 |
| `AnimTask_SetAllNonAttackersInvisiblity` | 48 | `battle_anim_utility_funcs.c:719-727` | 即时 |
| `AnimTask_StatusClearedEffect` | 48 | `battle_anim_utility_funcs.c:729-830`（numFadeSteps 10 / fadeStepDelay 2 / duration 30） | 30+30+30 = 90 帧 |
| `AnimTask_WindUpLunge` | 48 | `battle_anim_mon_movement.c:579-620` | args[3]+args[4]+args[6] |
| `AnimTask_CopyPalUnfadedFromBackup` | 42 | `battle_anim_utility_funcs.c:874-892` | 即时 |
| `AnimTask_PainSplitMovement` | 36 | `battle_anim_effects_3.c:2914-2969` | 1+13 = 14 帧 |
| `AnimTask_InvertScreenColor` | 35 | `battle_anim_normal.c` | 即时 |
| `AnimTask_ShakeTargetInPattern` | 32 | `battle_anim_fire.c:1254-1286` | args[0] 帧 |
| `AnimTask_AllocBackupPalBuffer` | 24 | `battle_anim_utility_funcs.c:863-868` | 即时 |
| `AnimTask_FreeBackupPalBuffer` | 24 | `battle_anim_utility_funcs.c:870-874` | 即时 |
| `AnimTask_FreeMusicNotesPals` | 24 | `battle_anim_effects_2.c` | 即时 |
| `AnimTask_StretchTargetUp` | 16 | `battle_anim_effects_2.c` + `sAffineAnims_StretchBattlerUp:904` | 1+10+10+1 = 22 帧 |
| `AnimTask_MoveSeismicTossBg` | 7 | `battle_anim_rock.c` | 120+1 = 121 帧 |

其中 **10 个是"init 里做完副作用就 `DestroyAnimVisualTask`"的即时任务**，
它们此前每个都顶着 25 帧兜底、把整招拖长最多 50 帧——这一批是"零风险纯赚"。

Python 镜像 `scripts/move_animation_differential.py` 同步了以上全部规则，并补上
此前**完全缺失**的 `SoundTask_*` 时间模型（`CRY_HOLD_FRAMES = 45`、
`SoundTask_WaitForCry` 的 spilled 分支），所以 layer-1 全量比对从落后 63 招
降到 **0 招**。

## 3. 数字：model_share 口径（227 → ?）

**旧文件不可比**：`docs/audits/2026-09-12/move-animation-capture/model_sensitivity.json`
的 `model_dominated_gt50 = 227` 是 M366 之前那套模型的旧口径（该文件自身
行数统计与 meta 就不自洽：按它自己的行重数是 284，且它 356 招里有 315 招的
`interpreter_frames` 与今天的解释器不同）。生成它的脚本已不在仓库里。
重算一份归档为 `model_sensitivity.json`（本目录）。

新口径（M571 定义，见 `lifetime_audit.json` 的 `meta.definition`）：

| | M571 前 | M571 后 |
|---|---|---|
| `model_share > 0.5` 招式数 | 34 | **20** |
| 走兜底路径的名字数 | 442 | 404 |
| 其中**真的占帧数**的名字数 | 195 | **175** |
| 兜底覆盖帧数 | 4930 | 3645 |
| 全体默认帧占比 | 13.84% | **10.08%** |
| 完全由确定模型决定的招式 | — | 167 / 356 |

> 这里数字下降是**好事**：`model_share` 衡量的是"这一招的时长有多少是被
> 猜测的兜底撑起来的"，移植掉一个模板它就降一次。旧口径的 227 与它不可比。

## 4. 真机对照（`real_machine_compare.txt`）

ROM 侧数据来自 `docs/audits/2026-09-13/move-anim-semantics/`（`gAnimScriptActive`
轮询），delta = ROM 实测 − 解释器计划（正 = 计划偏短）。

14 招精测：**变好 1、不变 12、变差 0**。
ABSORB 174 → 185（ROM 202，delta +28 → +17）。

top50（48/50 有量到）：**中位差 +16 → +13**，平均 +18.6 → +16.9，
±10 内 11 → 13 招、±30 内 26 → 28、±45 内 31 → 33。
最大赢家 HARDEN delta +70 → +3、IRON_DEFENSE +71 → +4（`AnimTask_MetallicShine`
的 3×32 帧此前完全没建模）。

**唯一变差的是 GRASS_WHISTLE（计划 163 → 114，ROM 220，delta +57 → +106）**，
根因已定位、不在本轮范围内：`AnimTask_MusicNotesRainbowBlend` /
`...ClearRainbowBlend` 确实是即时任务（decomp 里 init 就 Destroy），拿掉它们
暴露了**真正撑住 SING/GRASS_WHISTLE 时长的是 `gWavyMusicNotesSpriteTemplate`**
——它的生命期由几何决定（`AnimWavyMusicNotes_CalcVelocity`：速度 = |目标 x −
攻击者 x| / 40 帧，出屏才销毁），解释器目前没有锚点坐标模型。移植它需要先有
"攻击者/目标 sprite 坐标"这一层。留给下一轮。

## 5. 撤销即红

14 条新单测每条都把"单跑一个 spawn → 尾部 SE 落在第几帧"钉死（`spawn_end_frame`），
任一模板改回默认 25 帧这个数就变。人工验证（改回 → 跑 → 改回）：

| 改动 | 用例 | 结果 |
|---|---|---|
| `AnimTask_MetallicShine` 96 → 25 | `metallic_shine_is_three_sweeps` | FAILED（期望 97） |
| `gBowMonSpriteTemplate` 变体表 → 固定 25 | `bow_mon_variant_lifetimes` | FAILED（0 变体期望 14） |
| 从即时名单删掉 `AnimTask_MusicNotesRainbowBlend` | `m571_instant_tasks_never_block` | FAILED（期望 1） |

改回后 `cargo test -p firered-app move_anim` 43 passed。

## 6. 未做的（按覆盖帧数排序，留给下一轮）

`template_ranking.txt` 里标了每个名字本轮移植后的残留覆盖帧数。头部残留：

| 名字 | 残留帧数 | 为什么本轮没做 |
|---|---|---|
| `AnimTask_VoltTackleBolt` | 96 | 状态机 + 创建 `gVoltTackleBoltSpriteTemplate` 子弹精灵，任务寿命由子弹的 `data[7]` 归零驱动，要先移植子弹 |
| `AnimTask_EruptionLaunchRocks` | 48 | 依赖 `BattleAnimHelper_SetSpriteSquashParams`/`RunSpriteSquash` 这套挤压动画框架（durations 32/6/8/… 交错） |
| `AnimTask_HardwarePaletteFade` | 48 | 硬件淡变（`BeginHardwarePaletteFade`）的单例步进与软件淡变不同（每 delay+1 帧走 1 单位、`UpdateBlendRegisters` 收尾），现有 `PaletteFade` 是软件淡变模型，直接复用会算错 |
| `gFlyingSandCrescentSpriteTemplate` | 48 | 回调是带状飞行的 `AnimFlyingSandCrescent`，寿命跟轨迹挂钩 |
| `gMagentaHeartSpriteTemplate` | 48 | `AnimMagentaHeart` 多相 |
| `gNeedleArmSpikeSpriteTemplate` | 48 | 40 次 spawn 但真值 ≈ 24 帧，收益 1.2 帧/spawn |
| `gSmallBubblePairSpriteTemplate` | 48 | 同上 |
| `gSparklingStarsSpriteTemplate` | 48 | 同上 |
| `gSpecialScreenSparkleSpriteTemplate` | 48 | `AnimWallSparkle` 多相 |
| `gSpinningSparkleSpriteTemplate` | 48 | 同上 |
| `AnimTask_SlideOffScreen` | 43 | 销毁条件是"精灵 x 出屏"（`> DISPLAY_WIDTH+32`），同样卡在没有坐标模型 |
| `AnimTask_StatusClearedEffect` 之后的 24 帧档（约 100 个名字） | 各 24 | 大多是一次出现的多相动画，逐个读源码的性价比低于先把坐标/挤压/子弹三个框架补上 |

三个"框架级"缺口（**坐标模型、squash 框架、子弹精灵**）各自会解锁一批头部
模板，是下一轮最划算的切法；纯靠逐个读源码只能啃到 24 帧档。

## 6.5 记账勘误（M571（六））

`push_task` 的 `default_lifetime` 标记原先只区分"走了早返回的即时分支"与"没走"，
而 cmd_createvisualtask 的**所有** `else if` 分支（含已移植的那些）都汇到同一个尾巴
`push_task(..., true)`，于是**已移植的任务被标成了兜底**——`templates[]` 里因此
混进 26 个不再占帧数的名字（本轮 12 个 + 之前里程碑移植的 14 个），
`meta.fallback_names` 虚高。覆盖帧数与 `model_share` 不受影响（它们来自反事实重跑，
不读这个标记），但排序表会误导下一轮。

修法：加 `last_task_default`（与精灵侧的 `last_sprite_default` 对称），只在真正的
`else` 兜底分支置位，尾巴读它。修后重算：走兜底路径的名字 **442 → 404**，
其中**真的占帧数**的 **195 → 175**，覆盖帧数仍是 4930 → 3645、
`model_share > 0.5` 仍是 34 → 20、356 招的帧数与 `no_default_frames` 逐条不变。

## 7. 电池与证据

三电池全跑（每次先 `rm -rf` 输出目录）：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **21/21 pass**（wall 25.4s） |
| `playthrough_frlg.py` | **m01–m05 全 pass**（Route 1 草丛两次 whiteout 重试后过） |
| `visual_oracle.py` | **19 场景全 pass**：18 个 **0px** + `summary_flip` **26px（0.0677%）**，校准 **3/3**（ROM 自比对 0px、端口自比对 0px、注入 64px 被抓） |

逐条明细见 `battery.log`，原始 JSON 为 `content_report.json` /
`playthrough_report.json` / `visual_report.json`。

| 产物 | 内容 |
|---|---|
| `lifetime_audit.json` | `--move-anim-lifetime-audit` 原始输出（404 个残留兜底名字 + 356 招 model_share） |
| `template_ranking.txt` | 完整排序（442 名字、覆盖帧数、覆盖曲线、本轮残留） |
| `model_sensitivity.json` | 新口径重算（meta 里写明与旧 227 不可比） |
| `real_machine_compare.txt` | 14 招 + top50 的真机对照（前 / 后 / 判定） |
| `move_anim_selftest.txt` | `move_animation_differential.py --selftest` 三层输出 |
| `content_report.json` / `playthrough_report.json` / `visual_report.json` / `battery.log` | 三电池 |

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `db36a54`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑
`scripts/move_animation_differential.py --selftest`（356 招 + 30 抽样）**三层全 PASS**、
`cargo test -p firered-app` **984 通过 / 0 失败**、`-p firered-data` **261 通过**。
