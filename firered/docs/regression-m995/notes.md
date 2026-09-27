# M995 — 高草晃动（`FLDEFF_TALL_GRASS`）

日期：2026-09-27。收掉「开场路线每走一步就该看到的那个效果」——端口此前
**完全没有**（`grep rustle/TallGrass` 在 `crates/` 里零命中）。

## 1. 原作依据

**生成时机**（`DoGroundEffects_OnBeginStep` → `GetGroundEffectFlags_TallGrassOnBeginStep`，
src/event_object_movement.c:8035-8050、:8094-8097）：对象事件开始迈步的那一帧，
`InitNpcForMovement`（:5312-5326）先 `ShiftObjectEventCoords`（:2249-2255：
`previousCoords` = 旧 `currentCoords`、`currentCoords` = 目标格），
`DoGroundEffects_OnBeginStep`（:8737-8751）才读 `currentMetatileBehavior` ⇒
**触发看的是"走进的那一格"**，精灵也生成在 `currentCoords`（`GroundEffect_StepOnTallGrass`，
:8456-8470；出生版 `GroundEffect_SpawnOnTallGrass`，:8443-8455 只多 `args[7] = 1`）。
同一批 `GetGroundEffectFlags_*` 里 `GetGroundEffectFlags_Tracks`（:8112-8125）用的是
`previousMetatileBehavior` —— 脚印落在**离开**的那一格上，正好把两个坐标的语义钉死
（作业单里"触发条件是离开格"是误读：`currentMetatileBehavior` 是目标格的行为，不是当前格）。

**真机实测**（无头 mGBA + `/tmp/vo-states/states/viridian.ss1`，从常磐市往南出城、走
1 号道路的草丛；逐帧读 `gObjectEvents`/`gSprites`/OAM + 截图，都是只读）：

| 项目 | 实测 | 证据 |
|---|---|---|
| 生成格 | 玩家 `cur=(19,14) prev=(19,13)` 的那一帧（f162，从 (19,13) 迈入 (19,14)，两格都是 `MB_TALL_GRASS`）新精灵出现，`data = [3, 19, 14, 0xFF01, 3, 0x1303, 0, 0]` ⇒ **落在走进的那一格 (19,14)**，`data[4]=3`=mapGroup、`data[3]=0xFF01`=localId<<8\|mapNum、`data[5]=0x1303`=Route1 | `/tmp/m995/agent/probe8.log`（f0162）、`probe6.log`、`scan6.txt` |
| 精灵本体 | 模板 `0x083A5420`：`tileTag=0xFFFF`、`palTag=0x1005`（`FLDEFF_PAL_TAG_GENERAL_1`）、oam `0x083A36F0`、图 5 张各 **0x80 字节（2x2 tile = 16x16 px）**、`callback=0x080DB3ED`（`UpdateTallGrassFieldEffect`）；`coordOffsetEnabled=1` | `/tmp/m995/agent/scan9.txt` |
| 动画 | `animCmdIndex` 0→1→2→3→4、每档 `delay` 9..0（**10 帧一档**），f162 起、f212 `animEnded`（正好 50 帧）；播完后只要人还站在格上（`data[7]` 仍为 0）**精灵继续挂着**（f212-f240 一直在，OAM 条目也在） | `/tmp/m995/agent/probe8.log` |
| 出生版（跳台阶落地） | f161 跳下台阶落在 (19,13) 时生成的精灵 `cmd=4`（`SeekSpriteAnim(sprite, 4)`），10 帧后就 `animEnded`（f171）；同一帧还有一个 `FLDEFF_JUMP_TALL_GRASS` 精灵（`images=0x083A5660`） | `/tmp/m995/agent/probe8.log`、`scan9.txt` |
| 落点/优先级 | 两个晃动同时在场（f170）：OAM `x=112 y=64/80 pri=2 pal=13` —— 16x16 的框**正好盖在那一格上**（`SetSpritePosToOffsetMapCoords(..., 8, 8)` 的 8,8 与 16x16 的 `centerToCornerVec = (-8,-8)` 相抵），palette bank 13 的十六色与 `general_1.pal` 逐色相同（含 GBA 5bit 量化） | `/tmp/m995/agent/scan10.txt` |
| 画面 | 逐帧模板匹配（`/tmp/m995/agent/match_grass.py`，模板 = `tall_grass.png` 的 5 帧 + `general_1.pal`，颜色按 GBA 的 5bit 量化）：f163-f166 命中图 1、f173-f178 图 2、f196 图 4、f203 图 0……窗口跟着相机每帧上移 1px，**画面上的窗口 = 该格的框**（`shots4`，例：f173 在 (112,77)，与 f170 的 OAM (112,80) 逐帧上移一致） | `/tmp/m995/agent/shots4/`、`grass_compare.png`、`grass_frame1.png` |
| 出生即生成 | 新对象事件创建时 `triggerGroundEffectsOnMove = TRUE`（:1359、`ResetObjectEventFldEffData` :1938），换图落在草上的对象事件因此走 `OnSpawn` 那一支 | src 行号（本片实现，见 §2） |

**寿命**（`UpdateTallGrassFieldEffect`，src/field_effect_helpers.c:292-332）：① 该
`localId/map` 的对象事件不在了；② 那一格不再是高草（`MetatileBehavior_IsTallGrass`）；
③ `data[7] && sprite->animEnded` —— 任一成立 `FieldEffectStop`；否则当对象的
`currentCoords`/`previousCoords` **都不等于**该格时把 `data[7]` 置真（"离开后再播完就停"）。

**对任何对象事件都生成**（`DoFlaggedGroundEffects`，:8697-8706；`MovementType_Player` 与
NPC 走同一套 `UpdateObjectEventCurrentMovement`）。

**证据清单**（都在 `/tmp/m995/`，没有覆盖 `/tmp/m994/`）：`agent/probe8.log`（逐帧
`gObjectEvents`+晃动精灵+OAM，本片的主证据）、`agent/probe6.log`（同样逐帧但只记对象
事件）、`agent/{probe5,probe7}.lua`、`agent/scan{6,8,9,10}.txt`（内存里那些结构的原始
十六进制）、`agent/match_grass.py` + `agent/shots4/`（逐帧画面模板匹配）、
`agent/grass_compare.png`/`grass_frame1.png`（ROM 存的图 vs 源 PNG 的渲染对照）、
`agent/tall_grass_rom.4bpp`（参考仓库的 `gbagfx` 现编 `tall_grass.png` 的产物，与 ROM
里的图数据逐字节相同 —— 用来确认"端口取的就是这张图"）。

## 2. 端口改动

* **素材**（`tools/firered-asset-converter/convert.py`）：`extract_field_effects` 追加
  `tall_grass.bin`（`graphics/field_effects/pics/tall_grass.png` 的 5 帧 × 0x80 = **640
  字节**，`_png_4bpp` 的行优先布局 = 端口渲染器读的那种）与 `tall_grass.pal`（ROM 自己的
  `graphics/field_effects/palettes/general_1.pal`，与工单说的 `FLDEFF_PAL_TAG_GENERAL_1`
  同一个文件；48 字节、量化规则与既有的 pokecenter/hof/dust 一致）；
  `write_field_effects_gen` 追加 `TALL_GRASS_GFX` / `TALL_GRASS_PALETTE`。**只重跑了这两个
  函数**：既有 `pokecenter.bin/.pal`、`hof_monitor.bin/.pal`、`dust.bin/.pal`、
  `field_move_streaks*` 的 md5 前后完全一致。
* **执行 + 绘制**（`crates/firered-app/src/game.rs`）：
  * `GrassRustle { tx, ty, frame, flag, spawn, owner, owner_cur, owner_prev }`
    （`game.rs:139-175`）与 `RustleOwner::{Player, Npc}`——原作的寿命键在
    `data[3]/data[4]`（localId/map）与对象坐标上，端口就用"属于谁 + 它现在/刚才在哪"。
  * `spawn_grass_rustle`（`game.rs:28453` 的判据、`:28472` 的生成）：行为判据 = `MB_TALL_GRASS` 或
    `MB_CYCLING_ROAD_PULL_DOWN_GRASS`（`MetatileBehavior_IsTallGrass`，
    src/metatile_behavior.c:432-438）；`spawn=true` 时若同人同格已有晃动则不重复生成
    （`FindTallGrassFieldEffectSpriteId`）。
  * `tick_grass_rustles`（`game.rs:28516`，每帧在 `tick_npcs` 之前跑一次，调用点 `:77059`）：三条停止条件
    按原作的回调顺序，加 `data[7]` 的置位；`grass_rustle_picture` 是动画的表
    （图 `[1,2,3,4,0]`，出生版从第 5 条命令起）。
  * **生成钩子**：玩家迈步那一帧（`player_update` 里 `actor.update` 前后比较
    `is_moving()`，`game.rs:77445-77449`）、跳台阶落地（`advance_ledge_hop`，`game.rs:24017`，
    走出生版）、NPC 自己迈步（`tick_npcs` 的 AI 决策点，`game.rs:32259`；脚本走位那条
    `:30734` 也在）、以及换图落在草上（`enter_map`，`game.rs:30196`，出生版）。
  * **绘制**：`draw_grass_rustles`（`game.rs:32807`）画在 NPC 之后、玩家之前（与尘土同一层，
    原作 subpriority 就是走路那个对象的：`UpdateGrassFieldEffectSubpriority` →
    `SetObjectSubpriorityByElevation`，src/field_effect_helpers.c:320-332、:1390-1415）。
    落点是**那一格的框**（`tx*16 - cam`）：原作 `SetSpritePosToOffsetMapCoords(..., 8, 8)`
    写的是精灵**中心**，OAM 那一趟再减 16x16 精灵自己的 `centerToCornerVec`(-8,-8)，
    两边正好相抵 —— 实测 OAM 的 x/y 就是格子左上角（§1 第 5 行），照抄 +8 反而会偏半格。
  * 换图清空（`enter_map`，`grass_rustles.clear()`）。

## 3. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1448 passed / 0 failed / 10 ignored**（基线 1441 ＋ 新增 7 条；最后只改了一个形参名，改完又跑了一遍，同样 1448） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| 视觉 oracle（全 70 场景，严格） | **70/70 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（证据 `/tmp/m995/oracle/report.json`；校准三闸 `rom_self_zero`/`ours_self_zero` 0px、`injection_detected` 64px） |
| 内容回归 | **37/37 pass**（51.2 s，证据 `/tmp/m995/content/report.json`） |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑；`battles: 459`、`whiteouts: 8`、`wall_seconds: 1061.7 s` —— 与 M994 的 459/8/1067 s 一致，说明本片没有改动任何时序/RNG） |
| golden/trace | **未动**（本片不改走路/朝向前后的帧账，`sight.jsonl` 与 `smoke.jsonl` 都逐字节未变） |
| 电池 21 阶段 | **全部 PASS，39 分 48 秒**（证据 `/tmp/m995/battery/`，日志 `/tmp/m995/battery-run.log`）—— app_tests 1448 passed / 0 failed / 10 ignored（48s）、data_tests 313（2s）、web_check、content 37/37（70s）、oracle 70 场景严格（695s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`）、playthrough 13/13（1061s）、field_move（294s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 |

### 3.1 新增单测（7 条）

| 测试 | 钉住的东西 |
|---|---|
| `a_step_into_tall_grass_rustles_the_tile_it_enters` | 迈步那一帧、格是**目标格**、`frame=0`、出生版为假、图 1 |
| `the_rustle_runs_its_pictures_ten_frames_apart_and_stays_until_the_walker_leaves` | 每 10 帧换图（1→2→4→0）、50 帧 `animEnded` 后**不消失**（人还在格上） |
| `the_rustle_stops_once_the_walker_has_left_and_the_shake_is_over` | 离开 1 格不算（`previousCoords` 还指着它）、2 格才置 `data[7]`、之后撑到动画播完才停 |
| `a_rustle_stops_when_its_tile_is_no_longer_tall_grass` | 停止条件② |
| `an_npc_stepping_into_tall_grass_rustles_it_too` | NPC 也生成（Route 1 那个左右晃的男孩） |
| `a_ledge_landing_in_tall_grass_plays_the_short_spawn_variant` | 出生版：`SeekSpriteAnim(sprite,4)` = 图 0、10 帧就停 |
| `the_rustle_is_drawn_under_the_walker` | 落点（框 = 那一格）、绘制顺序（玩家不透明处玩家赢、透明处露出晃动） |

## 4. 遗留

* **对象事件"出生"在草上的那一半只接了玩家换图**：NPC 在换图时若正好站在草上，原作的
  `OnSpawn` 会给它一个短晃（`ResetObjectEventFldEffData` 会置
  `triggerGroundEffectsOnMove`），端口只在 `enter_map` 里给玩家补了这一支；NPC 的
  spawn 分支没接（可见性很低：短晃只有 10 帧，且玩家换图时通常不在那片草上）。
  → **M1001 已收**（`enter_map` 给每个在场上、站在草上的 NPC 补出生版，脚本
  `addobject` 也算一次对象事件创建）；同一片还更正了本片的两处口径：
  * 出生版的 `data[7]` **不是** 1（那个 1 只在 `gFieldEffectArguments[7]`，用来挑
    `SeekSpriteAnim(sprite, 4)`），所以出生版和步进版一样是人走开才停
    （docs/regression-m1001 §1.4）；
  * **"离开"的判据**：本片 §1 写的"`previousCoords` 还指着它就不算离开"只成立于
    **迈步中间**——落地那一帧 `ShiftStillObjectEventCoords`
    （src/event_object_movement.c:2294-2297，`UpdateMovementNormal` :5339 调它）会把
    `previousCoords` 收成 `currentCoords`，所以"走开一格"的那只晃动在**落地那一帧**
    就该置 `data[7]`，不是等到下一步（docs/regression-m1001 §1.5；本片那条
    `the_rustle_stops_once_the_walker_has_left_and_the_shake_is_over` 已按新口径改写）。
* **连接过图与晃动**：原作在连接过图时玩家对象不重建、晃动精灵靠
  `UpdateTallGrassFieldEffect` 的贴图修正跟着保留一帧；端口 `enter_map` 一律清空
  （与 `FieldEffectStop` 的换图语义一致，差别只在"过连接那一帧正有一个晃动在播"）。
* **动态改地块**：原作停止条件②让"草被改成别的地块"立刻停；端口读的是自己的
  `GameMap::behavior_at`，`setmetatile` 类的脚本写入同样生效（已有单测钉住），但
  **`overlay`/动画地块**这类"表现上不是草、行为码仍是草"的情况两边都不会停。
* **`scripts/visual_oracle.py` 仍没有草丛场景**（本片没来得及加）：本片的画面证据是
  实测那一侧的直接比对（§1 的模板匹配 + OAM 读值），不是 oracle 的逐场景门控。
