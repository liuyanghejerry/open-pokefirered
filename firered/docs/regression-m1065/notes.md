# 联盟各房间的入场与全队濒死后的复位

四天王各房间需要在入场台运行地图脚本，战败后重置联盟进度，下一次挑战才能再次走入。以下为当时定位到的两个运行时修复。首轮通关的后续验证见[同一主线路线](../playthrough-cases/audit-2026-11-21.md)和[首次入堂检查点](../../scripts/playthrough-checkpoints/m29_game_clear.json)。

## 联盟四间房的 map script 改由数据接管

`crates/firered-app/src/game.rs` 的 `MAP_SCRIPTS_HAND_WRITTEN` 里四条
（`PokemonLeague_LoreleisRoom` / `_BrunosRoom` / `_AgathasRoom` / `_LancesRoom`，
理由写的是"the league rooms' banners are hand-written"）**删掉**——端口根本没有
对应的手写替身。删掉之后数据接管的前后：

* `OnTransition`：`setworldmapflag FLAG_WORLD_MAP_POKEMON_LEAGUE_*`
* `OnLoad`：`call_if_set FLAG_DEFEATED_<人>, SetDoorOpen` +
  `call_if_eq VAR_MAP_SCENE_POKEMON_LEAGUE, N, CloseEntry`
* `OnResume`：`setvar VAR_0x8004, N` + `special DoPokemonLeagueLightingEffect`
  （端口的 `start_league_lighting`；这条 special 原来从没被调用过）
* `OnWarp`：`map_script_2 VAR_TEMP_1, 0, TurnPlayerNorth`
* `OnFrame`：**入场戏** `EnterRoom`（`applymovement LOCALID_PLAYER,
  Common_Movement_WalkUp5` + `setflag FLAG_TEMP_2` + `playse SE_UNLOCK` +
  `CloseEntry` + `DrawWholeMapView` + `setvar VAR_MAP_SCENE_POKEMON_LEAGUE, N+1`）

用到的语句端口全都有（`applymovement`/`waitmovement` 对玩家、`setmetatile`、
`turnobject`、`setworldmapflag`、`call_if_*`、`special`），`Common_Movement_WalkUp5`
在 `assets/movements.json` 的 common 集里。**端口的脚本化行走是纯 lerp、不查碰撞**
（`MovementTask::start_step`），所以 `WalkUp5` 能穿过 collision=1 的入场台——这正是
原作的行为。

牌桌的物理规则也对得上：入场台/房门在**原作自己的布局数据**里就是 collision=1
（`data/layouts/PokemonLeague_LoreleisRoom/map.bin` 的 `0x69a/0x693`…），
`setmetatile …, 1` 只是把它们继续画成"开门/关门"两种贴图；房间之间的传送靠
**"面朝一格撞不动的门格按住上"**——端口早就有这条"lintel warp"规则
（`try_interactive_warp` 注释：*Blocked tiles with a warp event and no behavior at
all are lintel warps (league-room ladders)*）。

## `DoWhiteOut` 补上 `EventScript_ResetEliteFourEnd`

`do_whiteout()`（`game.rs`）开头加：

```rust
self.start_script_at("PokemonLeague_HallOfFame_OnFrame",
                     "EventScript_ResetEliteFour", None);
```

`EventScript_ResetEliteFour` 是 `PokemonLeague_HallOfFame_OnFrame` 这个 root 里的
子标签（`clearflag FLAG_DEFEATED_LORELEI/BRUNO/AGATHA/LANCE/CHAMP` +
`cleartrainerflag TRAINER_CHAMPION_*` + `setvar VAR_MAP_SCENE_POKEMON_LEAGUE, 0`），
不含等待语句，所以 `start_script_at` 一次调用就跑完（`RunScriptImmediately` 语义，
原作 `src/overworld.c:251-252`）。
