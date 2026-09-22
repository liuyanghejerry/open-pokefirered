# M882 — `respawn_objects` 结清（核实：原作**有**自由走动那一半）+ FISSURE 上 oracle

日期：2026-09-22。范围：`crates/firered-app/src/game.rs`（一条新单测）、
`scripts/visual_oracle.py`（新场景 `battle_move_anim_fissure`、把 M881 的驱动器泛化成
`rust_shake_anim_frame`）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（场景数
50 → 51）、`docs/regression-m859/notes.md`（更正）、`docs/regression-m882/`（证据）。

## 1. ① `respawn_objects`：核实结论与调用点清单

**任务书里的结论（"原作没有自由走动那一半"）不成立。** `grep` 三处 `TrySpawnObjectEvents`
确实只有进图两处 + 交还场地一处，但**第三条通路在 `event_object_movement.c` 里**，
它的调用者是逐帧的镜头更新：

```
CB2_Overworld / CB2_OverworldBasic
  → OverworldBasic()                       src/overworld.c:1460-1472（每帧）
    → CameraUpdate()                       src/field_camera.c:357
      → if (deltaX != 0 || deltaY != 0)    :409（镜头跨过 16 px 格的那一帧）
        → UpdateObjectEventsForCameraUpdate(deltaX, deltaY)   :413
          → UpdateObjectEventCoordsForCameraUpdate()          src/event_object_movement.c:2351
          → TrySpawnObjectEvents(x, y)                        :2352
          → RemoveObjectEventsOutsideView()                   :2353
```

**全部调用点**（`grep -rn` 三个符号 + 逐个读所在函数）：

| 符号 | 定义 | 调用点 | 什么时候跑 |
|---|---|---|---|
| `TrySpawnObjectEvents` | `event_object_movement.c:1792` | `overworld.c:2130`（`InitObjectEventsLink` :2125） | 连线进图（`LoadMapInStepsLink` 的 state 3，`overworld.c:1791`） |
| | | `overworld.c:2147`（`InitObjectEventsLocal` :2134） | 普通进图（`LoadMapInStepsLocal` 的 state 4，`overworld.c:1872`，由 `CB2_LoadMap` 驱动） |
| | | `event_object_movement.c:2352`（`UpdateObjectEventsForCameraUpdate` :2349） | **自由走动**：镜头每跨过一格就跑一次（不是每帧） |
| `RemoveObjectEventsOutsideView` | `event_object_movement.c:1819` | `event_object_movement.c:2353`（同一个镜头钩子） | 同上：把 `currentCoords` 与 `initialCoords` **都**在视野外（`pos ± (MAP_OFFSET_W/H + 2)`）的非玩家对象移除 |
| `SpawnObjectEventsOnReturnToField` | `event_object_movement.c:1857` | `overworld.c:2153`（`ReloadObjectsAndRunReturnToFieldMapScript` :2151） | **把场地交还给玩家**：`ReturnToFieldLocal`（`overworld.c:1944` ← `CB2_ReturnToField` :1611）、`ReturnToFieldLink`（:1982）、任务日志回放（:2277） |

两点容易读错的地方：

1. `SpawnObjectEventsOnReturnToField` **不生成对象**：它 `ClearPlayerAvatarInfo()` 之后
   给**已 active 的每个对象**重建精灵（`SpawnObjectEventOnReturnToField`）+ 反射特效
   （:1857-1868）。模板→对象那条规则是 `TrySpawnObjectEvents`，端口没有"精灵被销毁"
   这一层，所以端口对应它的是 `respawn_objects`（模板层），不是这条。
2. `CameraUpdateNoObjectRefresh`（`field_camera.c:434`）里那句 `UpdateObjectEventsForCameraUpdate`
   是**注释掉的**（:490），而它只被 `Overworld_CreditsMainCB`（`overworld.c:2359`，制作人员
   名单）用——所以"有些镜头更新不刷对象"这件事只发生在名单那一段。另外
   `MoveCameraAndRedrawMap`（:428）标着 `// unused`。`SetUpFieldTasks`
   （`field_tasks.c:84`）只建 `Task_RunPerStepCallback`/`Task_RunTimeBasedEvents`，不碰对象。

**所以 M859 §7 的判断是对的**（口径要收紧成"每走一格一次，不是每帧"），端口的偏离
（只在 `script_run` 里跑，`game.rs:27452-27466`）是**有意保留**的：自由走动那半会让
`playthrough_frlg.py` 的行走器卡在 m07（M859 的 A/B 实测），要收它得先让行走器的
重规划能应付"刚被放回来的 NPC"。本轮**不动行为**，只把现状钉住 + 更正文档。

端口的另外两条近似（一并记下，本轮没动）：`spawn_npcs` 是**整图**重算（没有原作的
视野窗口过滤），以及端口**没有**"走出视野就移除"这一层（`RemoveObjectEventsOutsideView`
没有对应物：`npcs` 只在脚本/事件里被移除）——所以端口里远处的对象一直活着。

### 1.1 单测

| 单测 | 钉住的 |
|---|---|
| `game::tests::free_steps_do_not_respawn_removed_objects`（新） | `MtMoon_B2F` 的 MIGUEL（模板**没有**旗标，所以真机下一次镜头更新就会把他放回来）被 `removeobject` 之后，玩家在走廊里自由走了 8 步**不会**让他回来；随后 `respawn_objects()` 一跑他就回来（规则本身没问题）。把端口改成"自由走动也跑"这条测试立刻红（`freely walking down the corridor does not bring him back`） |
| `game::tests::lab_entry_scene_runs_the_onframe_choose_starter`（M859，仍在） | 脚本那一半：研究所的 `ChooseStarterScene` 里 `removeobject` + `clearflag` 之后，场景自己带的镜头更新把 OAK 放回 (6,3) |

### 1.2 文档更正

`docs/regression-m859/notes.md` §7 那条"`respawn_objects` 只做了一半"后面加了
M882 核实段落：原作**确实**自由走动也跑（附调用链与行号），端口是有意不收，现状由
上面那条单测钉住。

## 2. ② FISSURE 上 oracle：0 px

### 2.1 原作（探针 + 逐帧）

FISSURE 的动画（`data/battle_anim_scripts.s:2666-2671`）：

```
Move_FISSURE:
	loadspritegfx ANIM_TAG_MUD_SAND
	createvisualtask AnimTask_HorizontalShake, 3, (MAX_BATTLERS_COUNT + 1), 10, 50
	createvisualtask AnimTask_HorizontalShake, 3, ANIM_TARGET, 10, 50
	…
```

* 地形那一半 `args[1] = 10` → 振幅 **13**（和 EARTHQUAKE 一样）；
* battler 那一半是**单个** `ANIM_TARGET` → 只有**敌人**晃，玩家不动；
* `loadspritegfx` 在 `Cmd_loadspritegfx` 末尾把 `sAnimFramesToWait = 1`
  （`src/battle_anim.c:318-330`，等 VRAM 上传那一帧），所以第一次写在**脚本激活后第 6 帧**，
  不是 EARTHQUAKE 的第 3 帧。

探针（`tools/mgba/stinger_probe.lua M857_MOVE=90 M857_PP=10`，dump 见
`docs/regression-m882/rom_fissure_probe.tsv`）逐帧量出来：

```
  index  terrain  foe  player
    111      +0    +0     +0     ← 动画第一帧（探针的 anim=1 起始）
    116      +0    +0     +0
    117     -13    +0     +0     ← 第一次写：+13，两个精灵都还没动
    118     -13    +7     +0     ← 敌人上屏 +7，**玩家仍是 0**（单目标）
    119     +13    +7     +0
    120     +13    -6     +0
    121     -13    -6     +0
```

**踩到的坑（写清楚）：FISSURE 是 OHKO 招式**（`EFFECT_OHKO`，accuracy 30），
`Cmd_tryKO`（`src/battle_script_commands.c:7104-7158`）自己再抽一次
`Random() % 100 + 1 < 30`（SQUIRTLE 是 TORRENT，不是 Sturdy，所以走这条）——
**抽不中就直接跳 `BattleScript_KOFail`，整段动画根本不跑**。第一次探针跑满 240 帧
一个 `anim=1` 都没有，截图里是"CHARMANDER's attack missed!"。
抽签的值跟着驱动走，所以探针那份硬编码驱动**要多加 3 帧**（`M882_PRE=3`）才落在
"KO 成功"那一半；而 oracle 的驱动（`rom_moves_scene_lines` 那条）**一帧都不用加**
（`MOVE_ANIM9_PRE_FRAMES = 0`）——两份驱动的 `Random()` 流本来就差着几帧。
这个数是用 `docs/regression-m882/pre_sweep.py` 扫出来的（pre ∈ {0,2,6,7,8} 会出动画，
{1,3,4,5} 不会）。换 savestate 就得重扫；抽签万一翻面，场景会拿"动画前的画面"去比，
当场红而不是静默通过。

### 2.2 端口（逐帧对照）

端口这边用同一个驱动器（M881 的 `rust_earthquake_anim_frame` 泛化成
`rust_shake_anim_frame(shots, pngs, move, stop_frame, terrain_x)`：不带 tap 空隙、
每帧读 state、按动画帧号停帧、校验 `terrain_x`）。逐帧对照（`docs/regression-m882/frame_map_fissure.txt`）：

```
  端口 frame 6  ≡ rom 117 (0 px)   地形 +13 / 双方静止
  端口 frame 7  ≡ rom 118 (0 px)   地形 +13 / 敌 +7 / 玩家 0   ← 场景抓这一帧
  端口 frame 8  ≡ rom 119 (0 px)   …（每 4 帧一轮）
```

端口 frame N ≡ 探针 index N + 111（和 EARTHQUAKE 的 N + 127 同一形状；
`loadspritegfx` 那一帧两边都算，所以相位一致）。

**场景**：`battle_move_anim_fissure`，ROM 侧 `wait PRESS_OFFSET(111) + 6`（落在 index 118），
端口侧停在自己的 frame 7。`--scenes bedroom,battle_move_anim_fissure` → **两张都 0 px，exit 0**
（对比图 `docs/regression-m882/cmp_battle_move_anim_fissure.png`）。

**门控验证**（不是"顺手过"）：把端口的单目标摇晃改成"两侧都晃"
（`HShakeKind::Battlers { all: false }` 里写两个 slot），这个场景立刻红：
**1197 px，bbox `(49,69)-(103,112)`**（玩家那一块）、exit 1。

## 3. ② MAGNITUDE：本轮**没上**，原因（三条实测差距）

任务书点名的那一类确实踩到了。原作这一帧（探针 `M857_MOVE=222 M857_PP=20`，
dump 见 `docs/regression-m882/rom_magnitude_probe.tsv`）：

```
  index 271  动画激活
  index 274  地形第一次写：+12（振幅 = 威力/10 + 3）
  index 275  地形 +12，双方各 +6，消息框是 "MAGNITUDE 8!"（威力 90）
```

`Move_MAGNITUDE`（`battle_anim_scripts.s:3386`）两条分支的摇晃都传 `args[1] = 0`，
所以振幅 = `gAnimMovePower / 10 + 3`；而 `gAnimMovePower` 来自 `gBattleMovePower`，
它在 `CalculateBaseDamage` 里被 `powerOverride`（= `Cmd_magnitudedamagecalculation`
抽出来的 `gDynamicBasePower`，`battle_script_commands.c:8284-8320`）覆盖
（`src/pokemon.c:2396-2401`），再由 `Cmd_attackanimation` 的
`BtlController_EmitMoveAnimation` 送进动画（`battle_script_commands.c:1690`）。
本场抽到 magnitude 8 → 威力 90 → **振幅 12**。

端口这一帧（证据图 `docs/regression-m882/port_magnitude_shake.png`，同一场战斗）：

| | 原作 | 端口 |
|---|---|---|
| 消息框 | **"MAGNITUDE 8!"**（`STRINGID_MAGNITUDESTRENGTH`） | "CHARMANDER used MAGNITUDE!" |
| 振幅 | **12** | **3**（`1/10 + 3`：招式表的 `power = 1`，`assets/pokedex.json`） |
| 摇晃起始 | 脚本激活后 **3** 帧 | 自己的 frame **28**（`AnimTask_IsPowerOver99` + `waitforvisualfinish` 多花了 ~24 帧） |

三条都是端口自己的缺口，各自要单独补：

1. **强度台词**：`printstring STRINGID_MAGNITUDESTRENGTH`（"Magnitude {n}!"）端口
   根本没有这条文本/这个 step——而它**就在被抓的那一帧的消息框里**。
2. **动态威力**：端口的 `start_move_anim` 用招式表的 `power`（MAGNITUDE = 1），
   要接上 `gBattleMovePower`/`gDynamicBasePower` 那条线（端口已经会抽 magnitude、
   用它算伤害，但那个数没有传到动画）；同一条线也是 MAGNITUDE > 99 时进
   `MagnitudeIntense` 分支的判据——端口的 `AnimTask_IsPowerOver99` 没建模，
   `args[15]` 恒为 0，**Intense 分支在端口永远走不到**。
3. **动画相位**：原作里 `AnimTask_IsPowerOver99` 是"设个 arg 就当场销毁"
   （`battle_anim_ground.c:713-717`），`waitforvisualfinish` 隔 1 帧就过；端口把它当
   未知任务给了兜底寿命，`waitforvisualfinish` 多等 ~24 帧。

就算 1-3 都补了，还有第 4 条：**数字要对上**——原作这次抽到 8（由它的 RNG 流决定，
驱动一动就变），端口的抽签是它自己的 RNG，两边得**碰巧**同桶才可能 0 px。那不是
门控，是运气；所以本轮停在这里，把差距和证据写清（`rom_magnitude_probe.tsv` +
`rom_magnitude_index275.png` 对 `port_magnitude_shake.png`）。**没有**用排除区 /
放宽比例 / 只比局部。

## 4. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1345 passed / 0 failed / 10 ignored**（M881 的 1344 + `free_steps_do_not_respawn_removed_objects`） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure` | **exit 0，四张全 0 px** |
| `python3 scripts/content_regression.py` | **37/37，exit 0** |
| `python3 scripts/playthrough_frlg.py` | **13/13**（①不改行为，跑一遍确认） |
| `python3 scripts/verify_battle_art.py` | 0 diffs（本轮没动美术，顺带确认） |
| `bash scripts/battery.sh --out /tmp/m882/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，28 分 19 秒，exit 0**（日志 `docs/regression-m882/battery.log`；`oracle` 281 s 全 **51 场景**、`playthrough` 789 s 13/13） |

### 4.1 FISSURE 的探针复现命令

```bash
cd tools/mgba && M857_MODE=dump \
  M857_STATE=/tmp/vo-states/states/battle_oaks_lab_rival.ss1 \
  M857_FROM=0 M857_FRAMES=160 M857_MOVE=90 M857_PP=10 \
  M857_OUT=/tmp/m882/fissure.tsv M857_SHOT=/tmp/m882/rom_fissure \
  /tmp/mgba-headless /tmp/m863-rom.gba /tmp/m882/probe_var.lua   # M882_PRE=3
```

（`probe_var.lua` 是 `tools/mgba/stinger_probe.lua` 的临时副本，只多两个环境开关
`M882_PRE`/`M882_GAP`；那份改动**没有**进仓库。）

## 5. 还欠的 / 不确定

* **自由走动那一半仍然没做**（有意）：端口只在 `script_run` 里跑 `respawn_objects`。
  收它的前置条件是让 `playthrough_frlg.py` 的行走器能应付"刚被放回来的 NPC"
  （M859 的 A/B 卡在 m07）。本轮把现状、理由、调用链都钉住了。
* **端口没有视野窗口**：`spawn_npcs` 整图重算、也不移除走出视野的对象；
  原作的 `TrySpawnObjectEvents`/`RemoveObjectEventsOutsideView` 都是视野内的。
  这会让端口比原作"多活几个对象"，目前没有场景能照到。
* **`respawn_objects` 的去重键**仍是 script + 精灵名（M859 §7 已记），不是 localId。
* **MAGNITUDE 的三条缺口**（§3）：强度台词、动态威力、`AnimTask_IsPowerOver99`
  的寿命；补完还要两边抽签同桶。补的时候起手处是
  `crates/firered-app/src/battle.rs` 的 `Step::Attack`（加一个"本回合动态威力"字段）
  与 `start_move_anim`。
* **FISSURE 的抽签依赖驱动**：`MOVE_ANIM9_PRE_FRAMES = 0` 是在当前 savestate + 驱动
  下扫出来的；换 fixture 要重扫（注释里写了）。
