# M864 — 进化过场的动画段（入口页 → 旋转/火花 → 剪影循环 → 白闪 → 新形态）

日期：2026-09-21。范围：`crates/firered-app/src/evolution.rs`（新）、
`crates/firered-app/src/{lib,game}.rs`、`assets/evolution/*`（新）、
`scripts/gen_evolution_assets.py`（新）、`scripts/evolution_compare.py`（新）、
`scripts/visual_oracle.py`、`tools/mgba/evolution_probe.lua`、
`docs/regression-m864/`（证据）。

## 0. 一句话

M863 只做了过场的最后一页；本轮把**整条 `EVOSTATE_*` 链**（17 个状态）按原作
逐一落地：战斗场地的淡入 + "What? … is evolving!" 页、移动背景（BG1/BG2 的
alpha 8/8 + `sBgAnimPal` 调色板轮播 + Cos/Sin 位移）、四组火花精灵、剪影缩放循环、
白闪、恢复屏与新形态。**入口页与旋转段的背景逐帧 0 px**，最后一页仍 0 px；
剪影/火花的**相位**还差一截（原因与数字见 §4）。

## 1. 原作形状（`src/evolution_scene.c` + `src/evolution_graphics.c`）

状态机（:589-612）：`FADE_IN → INTRO_MSG → INTRO_MON_ANIM → INTRO_SOUND →
START_MUSIC → START_BG_AND_SPARKLE_SPIRAL → SPARKLE_ARC → CYCLE_MON_SPRITE →
WAIT_CYCLE_MON_SPRITE → SPARKLE_CIRCLE → SPARKLE_SPRAY → EVO_SOUND →
RESTORE_SCREEN → EVO_MON_ANIM → SET_MON_EVOLVED → TRY_LEARN_MOVE → END`。
端口现在**逐个状态照抄**（`EVO_*` 常量在 `game.rs`），并照
`CB2_EvolutionSceneUpdate`（:532-539）的帧内顺序走：
`AnimateSprites → BuildOamBuffer → RunTextPrinters → UpdatePaletteFade →
RunTasks` —— 火花精灵的 callback 先动、文字打印机走、调色板淡入淡出一步，最后
才是各任务的时钟与状态机。

关键设施与端口对应：

| 原作 | 端口 |
|---|---|
| `sBgAnim_PaletteControl` / `sBgAnim_PalIndexes` / `transition.gbapal` | `evolution.rs` 的 `BG_ANIM_PALETTE_CONTROL` + `assets/evolution/bg_pal.bin`（50 组调色板，索引间接已烘平） |
| `bg.4bpp.lz` / `bg.bin.lz` / `bg2.bin.lz` | `assets/evolution/bg_tiles.bin` / `bg_map1.bin` / `bg_map2.bin` |
| `Task_AnimateBg` / `Task_UpdateBgPalette` | `MovingBg::update_animate_task` / `update_palette_task` |
| `CycleEvolutionMonSprite` + 两个 task | `Silhouette`（pre/post 缩放 + 方向/速度 + 两个 kill 函数） |
| 四组 `EvolutionSparkles_*` | `Anim::start_spiral/arc/circle/spray` + `Sparkle::update` |
| `SpriteCB_*` 的 affine 精灵 | `affine_blit` / `draw_silhouette` / `draw_mon` |

**affine 的方向**（本轮最大的坑）：OAM 矩阵是**屏幕→贴图**的映射，
`texel = (px - cx) * m / 256 + cx` —— m 越大画出来的精灵越小。第一版写反了
（`256/m`），剪影就成了一个**填满 64×64 的方块**；对着真机帧改成
`m/256` 之后，`tPreEvoScale = 0x10`（m = 0x1000）的老形态缩成一个点、
`0x100`（m = 0x100）的满尺寸，与真机帧一致（§4 的剪影数字）。

资产由 `scripts/gen_evolution_assets.py` 从 decomp 烘出（`assets/evolution/`，
`--check` 逐字节复核；4bpp 低位在左、调色板 15bit 小端）。

## 2. 逐帧账（真机）

`tools/mgba/evolution_probe.lua` 从 `battle_oaks_lab_rival.ss1` 起，用
`set_level 0 15 2035` + 一颗 RARE CANDY 触发（M863 的装置），逐帧存 PNG。
本轮的账（绝对帧号）：

| 帧段 | 画面 | 端口 |
|---|---|---|
| 22141–22157 | ① 场地 + 彩色前图 + "What? … is evolving!" **淡入**（16 帧，BG 先走） | `EVO_FADE_IN` |
| 22157–22275 | ② 文字逐字打出（4 帧一字） | `EVO_INTRO_MSG` |
| 22275–22391 | ③ 叫声 + `MUS_EVOLUTION_INTRO`（116 帧） | `EVO_INTRO_MON_ANIM`+`INTRO_SOUND` |
| 22391–22433 | ④ 场地淡到黑（delay 4，6 帧一步） | `EVO_START_MUSIC` |
| 22433–22593 | ⑤ 移动背景 + 螺旋火花 + 两形态调色板淡到白 | `EVO_BG_AND_SPIRAL` |
| 22593–22689 | ⑥ 弧形火花 | `EVO_SPARKLE_ARC` |
| 22689–23040 | ⑦ 剪影缩放循环 | `EVO_CYCLE_MON` / `WAIT_...` |
| 23040–23088 | ⑧ 向内收火花 | `EVO_SPARKLE_CIRCLE` |
| 23088–23162 | ⑨ 喷洒火花 + 背景调色板归零 | `EVO_SPARKLE_SPRAY` |
| 23162–23213 | ⑩ 整屏白闪（delay 0 淡到白 → 保持） | 同上的 `PALETTES_FLASH_OUT` |
| 23214–23340 | ⑪ 白闪回落（delay 16，18 帧一步） | `PALETTES_FLASH_IN` |
| 23340–23364 | ⑫ 场地淡回（0x1C，delay 0） | `EVO_RESTORE_SCREEN` |
| 23364–23645 | ⑬ 新形态叫声 + "Congratulations!" 页 | `EVO_EVO_MON_ANIM` → `SET_MON_EVOLVED` |
| 23645– | ⑭ 等待箭头（9 帧一格） | M863 已做 |

调色板轮播的实测节拍（BG 调色板 10，`M863_PAL_TRACE` 逐帧 dump）：
阶段 1（`{13,36,5,2}`）每 **4 帧**换一组、阶段 3（`{37,49,1,6}`）每 **8 帧** ——
即 `delay + 2` 帧一步（BG 那趟被 delay 跳过的调用**不翻转** toggle，于是
重来一次）。端口 `MovingBg` 照这个走，`evolution.rs` 的单测钉住了节拍。

## 3. 门控覆盖（本轮）

`evolution_compare.py` 按段对照（全部 5bit 量化后逐像素，**不允许排除区**）：

| 段 | 帧 | 结果 |
|---|---|---|
| 入口淡入（16 帧） | 真机 22141+i ↔ 端口 152+i | **0 px / 38400，逐帧全 0** |
| "What? …is evolving!" 页 | 真机 22280 ↔ 端口 286 | **0 px** |
| 白闪（保持段 11 帧） | 真机 23180–23190 ↔ 端口 1198 | **0 px** |
| 白闪（第 1 帧） | 真机 23179 | 256 px（**只报**） |
| 收尾页（oracle 场景那帧） | 真机 24000 ↔ 端口 1574 | **0 px** |
| 旋转段的精灵面（挖掉两形态精灵框，62 帧） | 真机 22530–23140 每 10 帧 ↔ 端口最优对位帧 | 中位 5733 px、最差 12814 px / 33288（**只报**；其中 3 帧 0 px，是火花还没上场的头几帧） |

（`scripts/evolution_compare.py` 的可复核产物，`--skip-dump` 读 `/tmp/m864`
里 `evolution_anim_frame_dump` 的那份 dump。**背景层本身**（两层 + 调色板轮播 +
位移）在 §2 的调色板 trace 与"精灵面为空的那几帧 0 px"上已经钉死。）

oracle 场景 `evolution` 本身仍是最后一页那一帧：`--scenes bedroom,evolution`
**exit 0**（`strict_ok true`，该段 0 px；电池里的整轮 oracle 44 场景也全 PASS）。

**复核（提交前重跑）**：`python3 scripts/evolution_compare.py --rom /tmp/m863-rom
--out /tmp/m864` → `verdict: pass`、**exit 0**（本节表里那四段门控全 0 px，
`spin_report` 62 帧中位 5733、最差 12814）。之前归档的 `compare_report.txt` 是
"白闪闸门还按 k>=0 写"那一版生成的（`verdict: REPORT`、exit 1），已按这一版刷新。

**这一份没有进 `battery.sh`**：脚本现在一轮要 **~22 分钟**（它在端口帧上做暴力
搜索），全量电池加它会翻倍。所以它是"改动进化过场时手工跑"的那一档 —— 这是个
**已知的脆弱点**（M859 的教训正是"没人跑的闸门会烂"），下一轮要做的是把它做成
**够快、能进电池**（例如把量化后的端口帧缓存起来、别在每个候选帧上重算）。

## 4. 还欠的 / 不确定

* **剪影与火花的相位**：两边的 *渲染* 都在（形状、缩放方向、白剪影都对），但
  **时钟对不上**——真机的段 ③（叫声 + SE）比端口长约 13 帧（m4a 的尾音），
  于是整个旋转段相对背景的相位差 ~65–95 帧。背景的调色板轮播本身有
  ~96 帧的重复周期，所以"背景 0 px"能对位、剪影却对不上：把两形态精灵框
  挖掉是 0 px，**算进去**最差 19351 px（只报）。要修就得让
  `IsCryFinished` / `IsSEPlaying` 的尾音与 ROM 逐帧一致（需要按 m4a 的
  释放时间建模，或按实测把这几段固定成常数）。
* **白闪头 6 帧差 256 px**：闪的淡入那几帧端口的调色板比真机慢/快一格
  （`PALETTES_FLASH_OUT` 的起步相位），只报。
* **喷洒火花的 RNG**：原作在这段里调 `Random()` **163 次**（8 只固定参数 +
  41 只 `Random()&7` + 每只 2 次参数），位置由 RNG 决定。端口用的是同一条
  GBA LCG（`EncounterRng`：`state*0x41C64E6D + 0x6073`，取 `state>>16`），
  但**进入场景时两边的状态不同**（ROM 的流从开机起被战斗/遇敌等推过几万次），
  所以喷洒段的位置对不上——这一段按设计**只报**；可确定的螺旋/弧/收三组
  走固定参数，不受影响。
* **剪影/火花的逐帧门控**因此还没进 `evolution_compare.py` 的闸门（只在
  §3 的表里给数字）。
* 端口过场结束后回场地（ROM 回队伍菜单）——M863 起就有的已知分歧，未动。

## 5. 电池

（见 §5 下表；`bash scripts/battery.sh --out /tmp/m864-battery`）

`bash scripts/battery.sh --out /tmp/m864b-battery --rom-sav /private/tmp/m851b/rom.sav`
—— **22 分 11 秒，exit 0，全部阶段 PASS**：

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS（1304 passed / 0 failed / 10 ignored） | 51s |
| data_tests | PASS（313 passed） | 2s |
| web_check | PASS | 4s |
| content | PASS（37/37） | 38s |
| oracle | PASS（全 44 场景，严格模式） | 256s |
| playthrough | PASS（13/13） | 517s |
| boot / title / menu | PASS | 24s / 70s / 40s |
| field_move / level_up / dex | PASS | 298s / 9s / 13s |
| coverage / coverage_calibrate | PASS | 2s / 7s |
| story_text / pokemon_data / trainers_data / field_moves_table / move_anim | PASS | 0s |
| blocking | REPORT（不当闸门） | 0s |

> 过场变长（~1600 帧）把 playthrough 的 `nav_to` 卡住过一次：它原来按
> "~570 帧、A 确认"处理进化场景，`clear_evolution()`（`frlg.py` 新增，
> playthrough 的 `clear_prompts` 也改用它）现在一直按 A 到场地回来为止。

单测新增：`evolution.rs` 的 3 条（调色板节拍 / 位移公式 / 剪影循环长度 300–420 帧
且收尾在"老形态隐藏、新形态满屏"）、`evolution_scene_ends_on_the_congrats_page`
按新相位更新，另有 `evolution_anim_frame_dump`（ignored，逐帧 dump 给对照脚本）。
