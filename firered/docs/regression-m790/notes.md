# M790 — 殿堂录像特效（`FLDEFF_HALL_OF_FAME_RECORD`）与殿堂房间交还给脚本

M789 把殿堂房间的 `OnFrame` 推到 `runnable` 之后，房间里唯一没落地的就是中段那句
`dofieldeffect FLDEFF_HALL_OF_FAME_RECORD`（殿堂录像：六只队员的球 + 录像屏）。
这一轮把它做出来，房间因此从 `MAP_SCRIPTS_HAND_WRITTEN` 摘掉——整段入场戏现在由
原作脚本自己驱动。顺带清掉了一处**端口自造**的交互（殿堂房间的大木读记录）。

## 一、原作出处（照抄用）

- `data/field_effect_scripts.s:315-318`：`FieldEffectStart(FLDEFF_HALL_OF_FAME_RECORD)`
  先 `loadfadedpal gSpritePalette_PokeballGlow`（tag 4103，球与闪光的调色板）再
  `loadfadedpal_callnative gSpritePalette_HofMonitor`（**tag 4112**，录像屏自己的调色板）
  然后进 native。
- `FldEff_HallOfFameRecord`（`src/field_effect.c:809-820`）：`CalculatePlayerPartyCount()`
  个球，`tFirstBallX = 117` / `tFirstBallY = 60`。
- `sHallOfFameRecordEffectFuncs`（:711-716）与 `sPokecenterHealEffectFuncs`（:772-777）
  是同一台机器，四处状态逐条对应，差别只有三条：
  1. `HallOfFameRecordEffect_Init`（:829-834）用
     `CreateGlowingPokeballsEffect(n, 117, 60, FALSE)` —— **`playHealSe = FALSE`**
     （`PokeballGlowEffect_TryPlaySe` 因此不 `PlayFanfare(MUS_HEAL)`），而且**不建屏**；
  2. `HallOfFameRecordEffect_WaitForBallPlacement`（:836-844）：球的
     `sState > 1` 时 `CreateHofMonitorSprite(120, 25)`（`CreateSpriteAtEnd`，
     :1049-1052）——**可见**的 16x16 屏；Pokécenter 那版是在 Init 就建一块**不可见**
     的 32x16，等这一刻才 `sStartFlash++`；
  3. `WaitForSoundAndEnd`（:852-860）同样看球的 `sState > 6`，但
     `PokeballGlowEffect_WaitForSound`（:998-1002）在 `playHealSe == FALSE` 时
     **不等扇子音**，所以任务的收尾比 Pokécenter 版早（球的状态机少等一次）。
- 屏幕的动画 `sAnim_HofMonitor`（:309-320）：
  `FRAME(3,8) FRAME(2,8) FRAME(1,8) FRAME(0,8) FRAME(1,8) FRAME(2,8) ANIMCMD_LOOP(2)
   FRAME(1,8) FRAME(0,8) ANIMCMD_END`，图四帧 16x16（`sPicTable_HofMonitor`，:207-212）。
  `AnimCmd_loop` 只数"第二次之后的回头"、`JumpToTopOfAnimLoop` 因为没有更早的 `LOOP`
  会一路走回表头（`src/sprite.c:1024-1060`），所以**主体 6 张图 x 8 帧 = 48 帧跑三遍
  （144 帧），再走两张收尾图 16 帧**：屏从 t = 33 挂到 t = 192，`ANIMCMD_END` 置
  `animEnded` 后 `SpriteCB_HallOfFameMonitor`（:1054-1058）自己释放。
- 屏**不是任务的一部分**：任务在球的 `sState > 6`（t = 185）就把效果从 active list
  摘掉，屏靠自己的动画再活 8 帧。端口的 `waitfieldeffect` 因此不能只看"状态在不在"。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 资产 | `assets/field_effects/pokecenter.bin/.pal` | 加 `hof_monitor.bin`（4 帧 16x16 = 512 字节）与 `hof_monitor.pal`（tag 4112，与球的调色板同值但**分开一份**）；生成器 `tools/firered-asset-converter/convert.py` 的 `extract_field_effects` / `write_field_effects_gen` 同步，`field_effects_gen.rs` 出 `HOF_MONITOR_GFX` / `HOF_MONITOR_PALETTE` |
| `PokeHeal` | 只有 Pokécenter 一套常量 | 加 `kind: HealEffect`（`Pokecenter` / `HallOfFame`）与 `ball_origin()` / `plays_fanfare()`；HOF 一套常量 `HOF_BALL_ORIGIN (117,60)`、`HOF_MONITOR_AT (120,25)`、`HOF_MONITOR_STEPS` / `_TAIL` / `_PASSES` / `_LIFE(160)`；`monitor_art()` 按 kind 走两张表 |
| tick | 到 `SOUND_WAIT + 1` 且扇子音结束就收 | 同一条线，但**再等屏画完**（`effect_active()` 与状态存活分离）——Pokécenter 的屏本来就先结束，行为不变 |
| `waitfieldeffect` / `ScriptWait::FieldEffect` | `poke_heal.is_some()` | `is_some_and(\|h\| h.effect_active())`：录像屏的 8 帧尾巴不再按住脚本（原作任务的 active list 也在这时已经摘了） |
| `run_field_effect` | 只认 `FLDEFF_POKECENTER_HEAL` | 认 `FLDEFF_HALL_OF_FAME_RECORD`（同一台机器，kind 决定三处差异） |
| `MAP_SCRIPTS_HAND_WRITTEN` | 含 `PokemonLeague_HallOfFame` | **摘掉**：房间的 `OnFrame` 现在整段由原作脚本驱动 |
| 手写交互 | 殿堂房间对着 (6,4) 的大木按 A → 端口自造的一段"记录朗读"（`hall_of_fame_text()`，含 `CHAMPION No.N` 这类**原作没有**的文案） | **删掉**（连同那个 helper 与两条 tests）：原作里大木这个对象 `script = 0x0`（`events.json`），`TryStartInteractionScript` 对没有脚本的对象什么都不做——对着他按 A 就是没反应 |

原作的记录**不在房间里读**：`data/scripts/pc.inc:74-86` 的 `EventScript_AccessHallOfFame`
是 PC 主菜单的第 4 行（`case 3`），`goto_if_unset FLAG_SYS_GAME_CLEAR` 才放行，然后
`special HallOfFamePCBeginFade` 进 `CB2_DoHallOfFameScreen`（`src/hall_of_fame.c`）——
那块屏（队伍立在录像背景上）端口还没有，本轮记入差距。

## 三、测试

- `the_hall_of_fame_record_runs_its_own_ball_chain`：球在 (117,60) 每 25 帧一颗、
  t = 32 的拍子上**没有** `MUS_HEAL`、屏在 t = 33 起画（图 3 挂 8 帧的节奏、
  48 帧一遍共三遍、收尾两张图）、t = 185 效果退出 active list 而屏继续到 t = 192、
  t = 193 状态消失。
- `the_hall_of_fame_room_scene_runs_from_its_own_script`：整段房间入场戏由语料跑通——
  走位八格、大木的祝贺台词、`dofieldeffect` + `waitfieldeffect`（球数 = 队伍数）、
  `EventScript_SetDefeatedEliteFourFlagsVars`（四天王复位）、`setrespawn`、
  `special EnterHallOfFame`（记录入册、`FLAG_SYS_GAME_CLEAR`）与送到
  `IndigoPlateau_Exterior` 的片尾链。
- `the_hall_of_fame_room_oaks_script_is_empty`：大木没有脚本，对着他按 A 什么也不开
  （替掉原来那两条按自造交互写的用例）。
- `league_reset_and_hall_of_fame_entry`（M789）加一行 `VAR_TEMP_1 = 1`：房间的
  `OnFrame` 现在真的会跑，标签驱动型用例要先标成"来过"。

## 四、留着的差距

1. **殿堂记录屏本体**（PC 的 HALL OF FAME 行 + `CB2_DoHallOfFameScreen`）没做：
   端口有 `hall_of_fame` 数据（存档与片尾统计在用），但没有那块画面，
   PC 主菜单也还没有第 4 行。
2. `ChampionsRoom` 的战后戏仍是端口内联（`PokemonLeague_ChampionsRoom_OnFrame`
   gap 在 `special GetStarterSpecies`）：冠军战之后端口直接进 `EnterHallOfFame`，
   没有走"房间里大木带路 → `warp MAP_POKEMON_LEAGUE_HALL_OF_FAME, 5, 12`"这条原路。
   本轮只保证**走进殿堂房间**（地图自己的北门）时那段戏是原作的。
3. 录像特效没有 ROM 对照帧：mGBA 场景要打到冠军才有队伍可展示（`assets/` 里的
   `.sav` 是空的），视觉对照留待有存档通道时补。

## 五、电池

- `cargo test -p firered-app --lib`：**1222 passed / 0 failed / 5 ignored**
  （净 +1：新 2 条，删 2 条按自造交互写的旧用例）
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**（含"冠军 → 殿堂房间"那段：房间的 `OnFrame` 接管后仍然走得进去）
- 通流程回归：**12/12**（437.9 s）
- 审计三件套：`extract_object_scripts --check` up to date；object scripts
  **1250 seen / 1250 compiled / 1233 runnable（145 命令）**、非可跑脚本自身 gap **17** 条、
  story_text 191 行 0 problems、校准 **4/4**；map scripts **182 runnable**
- 资产核验：`hof_monitor.bin` 512 字节（4 帧 x 16x16），逐像素与参考 PNG 一致
