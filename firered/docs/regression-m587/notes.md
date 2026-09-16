# M587：地图脚本清障（按依赖表顶部逐个收）

M586 把每张图的 `<Map>_MapScripts::` 表接进执行层后，先做了一张**阻塞依赖表**
（`scripts/blocking_dependencies.py` → `docs/regression-m586/dependencies.md`）：每条被
执行器拒绝的脚本、拒绝它的命令 / `special` 名，以及"只差它一条就能跑"的**独挡**数。
这一轮就按那张表的顶部清障——先做独挡高的，再做顺手的。

基线（M586，`docs/regression-m586/dependencies.md`）：对象 35 / 触发器 33 / **地图脚本
130** 条被拒；榜首 `setworldmapflag` 挡住 51 条（独挡 **40**）、`setrespawn` 21（17）、
`special:DoPokemonLeagueLightingEffect` 5（5）、`special:StartOldManTutorialBattle` 3（3）、
`setobjectmovementtype` 17（4）、`turnobject` 13（0）、`setweather` / `doweather` 各 8（0）、
`savebgm` 6（1）、`special:EnterColosseumPlayerSpot` 6（2）。

**结果**：对象被拒 35 → **33**、触发器 33 → **28**、地图脚本 130 → **35**；三张表的
runnable 数 1215 → **1217**（对象）、458 → **463**（触发器）、**79 → 174**（地图脚本），
支持命令 127 → **134**、`special` 名字 53 → **56**。
刷新后的依赖表在 `docs/regression-m587/dependencies.md`（M586 那份原样保留，做基线）。

## 一、命令：七个

| 命令 | 原作 | 端口 |
|---|---|---|
| `setworldmapflag FLAG_*` | `ScrCmd_setworldmapflag`（src/scrcmd.c:597-603 → `MapPreview_SetFlag`） | 置旗标（端口的区域地图**就是**旗标层，`FLAG_WORLD_MAP_*` 在 `assets/flags.json` 里） |
| `setrespawn HEAL_LOCATION_*` | `ScrCmd_setrespawn`（:2074-2080 → `SetLastHealLocationWarp`，src/overworld.c:632-637） | 读新资产 `assets/heal_locations.json`（20 条），把 `last_heal` 设成该中心**及其专属落点**（`SetWhiteoutRespawnWarpAndHealerNpc`，src/heal_location.c:80-120：(7,4)，另有玩家的家 (8,5)、Indigo Plateau (13,12)、一之岛中心 (5,4)、训练家塔大堂 (4,11)） |
| `setobjectmovementtype LOCALID, MOVEMENT_TYPE_*` | `ScrCmd_setobjectmovementtype`（:1162-1169 → `SetObjEventTemplateMovementType`，src/overworld.c:452-478） | 写**模板**（见下节"模板写"） |
| `setobjectxyperm LOCALID, x, y` | `ScrCmd_setobjectxyperm`（:1084-1093 → `SetObjEventTemplateCoords`，:438-450） | 同上（M586 只写了 NPC 的 `home`，这一轮补上"决定出生点"的那半） |
| `turnobject LOCALID, DIR_*` | `ScrCmd_turnobject`（:1153-1160 → `ObjectEventTurnByLocalIdAndMap`） | 改 NPC 朝向；`LOCALID_PLAYER` 改玩家朝向（港口 / 五岛别墅的 OnWarp 这么用） |
| `setweather` / `doweather` | `ScrCmd_setweather`（:685-691 → `SetSavedWeather`）/ `doweather`（:699-703 → `DoCurrentWeather`，src/field_weather_util.c:9-47） | 记 `saved_weather` / `field_weather`（**只做状态**：粒子与调色板层未画，见 §五） |
| `savebgm MUS_*` | `ScrCmd_savebgm`（:933-937 → `Overworld_SetSavedMusic`） | 记 `saved_bgm`；进图清（`Overworld_ClearSavedMusic`），**回野外时**由 `play_special_map_music` 放回来 |

`fadedefaultbgm` 一并改对了：原作 `ScrCmd_fadedefaultbgm`（:939-945 →
`Overworld_ChangeMusicToDefault`，src/overworld.c:1089-1094）放的是**地图自己的**曲子
（`GetCurrLocationDefaultMusic` 读的是地图头的 `music`，不是存档里的 savedMusic）；
`savedMusic` 的消费者是 `Overworld_PlaySpecialMapMusic`（:1014-1046），也就是每个战斗
结束时那个 `CB2_ReturnToFieldContinueScriptPlayMapMusic`（src/battle_setup.c:422/:444/
:922）的第一步——端口在"战斗收尾回野外"那一块照它接上（`play_special_map_music`）。
渡轮族（`savebgm MUS_FOLLOW_ME` + `FLAG_DONT_TRANSITION_MUSIC`）就是为这条存的。

## 二、`special`：三个

- **`StartOldManTutorialBattle`**（src/battle_setup.c:301-308）：`CreateMaleMon(&gEnemyParty[0],
  SPECIES_WEEDLE, 5)` + `BATTLE_TYPE_OLD_MAN_TUTORIAL` + 切片转场。端口起一场
  WEEDLE L5 野生战（`pending_encounter` + `ScriptWait::Battle`，脚本的 `waitstate` 打完
  接着跑），并用 `tutorial_battle` 记下"这场是老头的教学战"（随战斗结束清掉）。
  **近似**：`BATTLE_TYPE_OLD_MAN_TUTORIAL` 自己的那几样——老头代投精灵球的
  `battle_controller_oak_old_man`、转场是切片而不是本作的通用野生转场、教学战豁免的
  捕获限制——都还没有（见 §五）。
- **`DoPokemonLeagueLightingEffect`**（src/field_specials.c:2133-2158 + 两个 task，
  :2160-2203）：联盟五间房 `OnResume` 调的照明任务。端口把**任务状态**照原样存下来
  （`LeagueLighting`：哪张表 / 走到第几步 / 这一步还剩几帧），每帧步进，条件也照抄
  （`FLAG_TEMP_2` 立着、`FLAG_TEMP_5` 不立时才走表；`FLAG_TEMP_3` 立着走
  `Task_Cancel…` 那支，等房间自己的 `FLAG_TEMP_4` 才结束）。两张表与步数照原作常量：
  四天王房 `{40, 12×10}`（11 步）、冠军房 `{20, 8×7}`（8 步）。
  **近似**：调色板那半——`LoadPalette(…, BG_PLT_ID(7), …)` 与
  `ApplyGlobalTintToPaletteSlot(7, 1)`——端口没有 BG 调色板槽，画的仍是原图；
  任务的状态机与脚本语义是齐的（见 §五）。
- **`EnterColosseumPlayerSpot`**（src/cable_club.c:964-972）：原作把玩家安置到对战场
  的位上、把帧交给联机对战设置（`CreateTask_EnterCableClubSeat` →
  `Task_StartWiredCableClubBattle`，最后 `ScriptContext_Stop`）。端口没有联机传输
  （没有线缆/无线链路可等），所以和 M578 的 `CloseLink` 一样是 **no-op**：调它的脚本
  继续跑，世界不动。依据写在实现那行注释里。

## 三、顺带修掉的一个旧账：模板写

`setobjectmovementtype` / `setobjectxyperm` 写的是**模板**（`gSaveBlock1Ptr->
objectEventTemplates`），而模板的寿命是**一次进图**：
`LoadObjEventTemplatesFromHeader`（src/overworld.c:405-436）在每次进图时把地图头的行
重新拷进存档块，`RunOnTransitionMapScript`（:770）让地图脚本改这张拷贝，
`InitMap()` 的出生再读它。于是：

- 模板写**只影响本次进图**，下次进图回到地图头自己的行（除非地图脚本又改一遍）；
- 出生点在 `OnTransition` **之后** ⇒ 出生必须读改写后的行。

端口的旧实现有两处不符：①`setobjectxyperm` 只改**活着那个 NPC 的 `home`**，而
`OnTransition` 跑的时候 `self.npcs` 还是**上一张图**的列表（重进同一张图才碰巧命中）
⇒ 出生点其实没变；②M587 第一版把模板写记成永久表，比原作还长寿。
现在改成 `object_template_writes`（`(map, local_id, Position|Movement)`）：**进图时清、
出生时读**，localId 按**刚装载的地图对象表**（`self.events`）查，不依赖活着的 NPC。
顺带把 `enter_map` 的顺序摆正：新地图与新对象表在 `OnTransition` **之前**就位
（原作 `LoadCurrentMapData` / `LoadObjEventTemplatesFromHeader` 在
`RunOnTransitionMapScript` 之前，src/overworld.c:757-772），脚本的
`setobjectxyperm LOCALID_*` 才找得到自己的模板。

## 四、测试（app +8 → **1074**，data +1 → **271**）

要求是"这些是进图瞬间跑的脚本，测**进图 → 状态就位**"，所以每条都走真入口
（`enter_map` / 脚本自己的触发标签），不只测命令：

1. `entering_a_map_marks_it_on_the_region_map`——进 Celadon City，
   `FLAG_WORLD_MAP_CELADON_CITY` 立起；再进一次仍立着（幂等）。
2. `the_center_you_last_walked_into_is_where_a_whiteout_wakes_you`——进彩虹中心
   （`OnTransition` 的 `setrespawn`）→ **白屏**（`whiteout()`）→ 人躺在
   `CeladonCity_PokemonCenter_1F` 的 (7,4)；另测 Indigo Plateau 的专属落点 (13,12)。
3. `a_map_script_pins_an_object_and_saves_the_bgm`——CinnabarIsland 的
   `VAR_MAP_SCENE_CINNABAR_ISLAND_2 == 1` 支：BILL 生在 (15,12)、朝左、站定；
   `savebgm MUS_FOLLOW_ME` 记下且**回野外时**放回来；变量清 0 后再进图回到地图头那行。
4. `a_warp_script_can_turn_the_player`——FiveIsland_ResortGorgeous 的
   `ON_WARP_INTO_MAP_TABLE` 命中时 `turnobject LOCALID_PLAYER, DIR_NORTH` 把玩家拨向
   北；变量不同则不拨。
5. `a_chamber_script_sets_the_weather_it_asks_for`——七岛石板房的
   `EventScript_TryDarkenRuins`：进图后 `saved_weather == WEATHER_SHADE(11)`、
   `field_weather == 11`；`FLAG_SYS_UNLOCKED_TANOBY_RUINS` 立着那支不动天气。
6. `the_league_rooms_arm_their_lighting_task`——冠军房 `OnResume` 进图 → 任务带着
   **冠军房表**（20 帧一步）；`FLAG_TEMP_2` 没立时表不走、立了之后每 8 帧一步、7 步
   回到起点；四天王房的 `OnResume` 标签带**四天王表**（40 帧起）；`FLAG_TEMP_3` 立着
   走取消支、`FLAG_TEMP_4` 立起才结束。
7. `the_old_man_starts_his_tutorial_battle`——维里迪安城的教学触发（老头走过来、两人
   对脸、开打）：WEEDLE **L5**、`tutorial_battle` 立着、此时地图变量还是 0；打完
   （`run_battle_to_completion`）类型旗标清掉，脚本接着跑到 `VAR_MAP_SCENE_VIRIDIAN_
   CITY_OLD_MAN = 2` + 拿到 TEACHY TV。
8. `the_colosseum_spot_special_is_a_no_op`——对战场脚本里的 `EnterColosseumPlayerSpot`：
   脚本跑到 `end`，地图 / 玩家坐标 / 队伍 / 钱 / NPC 数一个没变。
9. （data）`extract_heal_locations.py` 的产物 `assets/heal_locations.json` 有 20 条、
   每条有中心图与坐标（`firered-data::heal_locations` 的表测试）。

现有 1336 条一条没红：改的是"模板写"的语义，而旧语义下那半个写本来就没生效过
（见 §三），所以只有新测断言了它。

## 五、仍在的近似（写清、不假装）

- **天气只做状态**：`saved_weather` / `field_weather` 对，粒子与调色板层（雨的
  `UpdateRainCounter`、`WEATHER_SHADE` 的压暗）没有画；`doweather` 在没存过时回落到
  `WEATHER_NONE`（地图头的 `weather` 字段还没进端口的地图资产）。
- **联盟照明只做状态**：任务机对齐，`LoadPalette` 那半场没有（没有 BG 调色板槽）。
- **教学战只做战斗**：WEEDLE L5 + 类型旗标是齐的，`oak_old_man` 控制器（老头代扔球）
  与切片转场没有。
- **`FLAG_DONT_TRANSITION_MUSIC`**：渡轮过场靠它把当前曲子跨过换图带过去，端口还没有
  这条旗标的换图逻辑（这一轮只把 `savedMusic` 的两个消费者摆对了）。
- 冷却塔（`WeepthChamber` 等六间石板房）的 `map_script_2` 表本身仍被 `map_script_2`
  之外的东西挡着的那些（见新依赖表顶部：`map_script_2` 18 / `ChooseHalfPartyForBattle`
  5 / `call_if_lt` 4 / `setmaplayoutindex` 4……）。

## 主代理复跑（推送前）

`cargo test -p firered-app` **1074 通过 / 0 失败**、`-p firered-data` **271 通过**；
content **23/23**、playthrough **m01–m05**、visual **21 场景** 严格跑（`--strict`：
`strict exit=1`，仅 `battle_move_anim` 0.5807% 与 `battle_move_anim_growl` 0.9661%
两条 needs_review）+ 校准 3/3；覆盖审计：对象 **1217**/1250、地图脚本表 **174**/209
（163 图）、触发器 **463**/491、命令 **134**、special 名字 **56**。
