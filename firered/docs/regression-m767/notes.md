# M767 — 自行车：上车/下车照原作（音乐、铃声、没有提示条）

端口的自行车此前有两条偏离：**B 键在野外直接上下车**（原作没有这条捷径），以及上下车只会
弹一条自造的提示（"You mounted the CITY BIKE!"），原作既不打印任何文字、也不换音乐。这一
轮把上/下车整条照 `FieldUseFunc_Bike` + `GetOnOffBike` 落地，顺带补上 Cycling Road 闸口
的 `special ForcePlayerOntoBike`——那正是脚本账里挂着的一条 gap。

## 一、原作执行层（照抄用）

- `FieldUseFunc_Bike`（src/item_use.c:276-283）：**上车时**响 `SE_BIKE_BELL`，然后
  `GetOnOffBike(MACH_BIKE | ACRO_BIKE)`；没有任何文字。
- `GetOnOffBike`（src/bike.c:314-332）：上车把 `MUS_CYCLING` 塞进 `savedMusic`
  （`Overworld_SetSavedMusic` + `Overworld_ChangeMusicTo`）；下车
  `Overworld_ClearSavedMusic()` + `Overworld_PlaySpecialMapMusic()`（回到地图自己的曲子）。
- `Overworld_MusicCanOverrideMapMusic`（src/overworld.c:1193-1200）：`MUS_CYCLING`/`MUS_SURF`
  在 Victory Road、Route 23、Indigo Plateau 三个 section 里**不覆盖**地图音乐。
- `Overworld_ClearSavedMusic` 另外挂在地图加载上（`LoadCurrentMapData`，src/overworld.c:
  770/806）和停冲浪处（field_player_avatar.c:1579）——所以骑车走进屋子，音乐自己回到
  室内曲。
- `ForcePlayerOntoBike`（src/field_specials.c:99-105）：在步行时切到自行车图形，并把
  `MUS_CYCLING` 写进 `savedMusic`；Route16/Route18 的 `OnWarp` 表调它。
- `GetOnOffBike` 的**唯一**调用者就是背包的 USE（另一处是上面那个 special）：野外没有
  "按键上车"这回事。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 背包 USE（`use_bag_item_on_mon`） | `name == "BICYCLE" && got_bike` → 弹提示、翻 `bike_riding` | 按道具表的 `field_use_func == "FieldUseFunc_Bike"` 判定（BICYCLE / MACH_BIKE / ACRO_BIKE 三行共用——商店给的是 `MACH_BIKE`，老代码那个 `BICYCLE` 判定在真流程里根本走不到，所以只有 B 键能上车）；上车响铃、`toggle_bike()`、**不打印任何文字** |
| 野外 B 键 | `got_bike && B` 直接上下车 + 提示 | 删掉：B 只有跑步鞋的冲刺（`FLAG_SYS_B_DASH`） |
| 音乐 | 无 | `saved_bgm`（端口的 `savedMusic`）+ `MUS_CYCLING`；下车回地图曲；三个 section 不覆盖 |
| `special ForcePlayerOntoBike` | 未实现（脚本账里两条 `gap`） | 实现：切 `bike_riding`、写 `saved_bgm`、播 `MUS_CYCLING` |
| 抽取器 | — | `SPECIALS` 加 `ForcePlayerOntoBike`，重生成 `assets/scripts/*.json`：Route16/Route18 的 `OnWarp` 从 `runnable: false` 变 true（map scripts 179 → **181** runnable） |
| 调试状态 | `bike`（= 拿到车没有） | 另加 `riding`（当前是否骑在车上），驱动不用猜 |

`MUS_CYCLING` 此前只有 BGM 资产（`assets/bgm/mus_cycling.wav`）而没有 Rust 常量，这轮在
`firered-data/src/sfx.rs` 里补了 `MUS_CYCLING = 282`，并由既有的
`the_used_ids_match_the_table` 钉住。

## 三、MapScripts 的一条语义（顺手核实）

`Route16_OnWarp` 是**表**不是脚本：

```
Route16_OnWarp::
	map_script_2 VAR_MAP_SCENE_ROUTE16, 1, Route16_OnWarpCyclingRoad
	.2byte 0
```

`MapHeaderCheckScriptTable`（src/script.c:409-432）走完表没有命中就返回 NULL——**表没有
"默认分支"**，什么也不跑。所以"从西边（玉虹）走进 16 号道路"不会被强行塞上车，只有闸口那
条车道（coord event 把 var 置 1）走过去、再出门时才会。端口的
`run_map_warp_into_table` 本来就是"命中才跑"，与之一致；单元测试把这个正反两面都钉住了。
（注意：抽取器给表标签的 `stmts` 会把下一标签的代码并进来——那是汇编层面的 fall-through，
不是运行时会走的路径。）

## 四、留着的差距

1. **没有骑行图形与上车动画**：`PlayerAvatarTransition_MachBike` 那套（换 sprite、
   `ClearPlayerHeldMovementAndUnfreezeObjectEvents`）需要玩家精灵的自行车帧，端口的玩家
   只有走路/跑步一张表，`bike_riding` 现在只影响速度与逻辑。
2. **加速状态机**（M148 记录）：原作的 Mach bike 有 2-3-3 帧/格的提速节奏，端口是恒定
   跑步速度。
3. **`Overworld_ChangeMusicTo` 的"同曲不重播"**：端口的 `SfxBus` 是事件流、不记当前曲目，
   所以请求总是发出去（与 `play_map_music` 的既有做法一致）。
4. **Acro bike**：FRLG 只发 Mach bike（Acro 是 RSE 遗留行），端口的判定虽然是数据驱动，
   但跳跃/甩尾那套没有对应物。

## 五、电池

- `cargo test -p firered-app --lib`：**1216 passed / 0 failed / 5 ignored**（新增 1 条自行车
  单测；另修了两条依赖旧 B 键上车与旧调试状态字段的用例）
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**29/29**（新增 `cycling-road-gate-forces-the-bike`：真按键走车道 → 出门被塞上
  车 + `MUS_CYCLING`；走出口车道那侧则原样步行）
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date（重生成后再跑过）；map scripts
  179 → 181 runnable；`verify_script_coverage` 校准仍 4/4
- golden trace（`assets/golden/*.jsonl`）按文档命令重生成：逐行只多了 `st.riding`，其它
  字段与校验和不变。
