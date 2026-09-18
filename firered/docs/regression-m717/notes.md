# M717 — Viridian 商店的 OAK'S PARCEL 场景改用原作脚本（去掉一处手写剧情）

`MAP_SCRIPTS_HAND_WRITTEN` 里唯一的一张**前期**地图就是 ViridianCity_Mart
（"OAK'S PARCEL 场景是手写重建，台词也是自己拼的"）。这一轮把它交还给原作脚本。

## 一、原作是什么

```
ViridianCity_Mart_MapScripts::
	map_script MAP_SCRIPT_ON_LOAD, ViridianCity_Mart_OnLoad          ; 图鉴到手后藏起柜台中间两块
	map_script MAP_SCRIPT_ON_FRAME_TABLE, ViridianCity_Mart_OnFrame
ViridianCity_Mart_OnFrame::
	map_script_2 VAR_MAP_SCENE_VIRIDIAN_CITY_MART, 0, ViridianCity_Mart_EventScript_ParcelScene
ViridianCity_Mart_EventScript_ParcelScene::
	lockall … clerk 原地转身 → msgbox YouCameFromPallet → closemessage
	→ applymovement 店员/玩家（Movement_FacePlayer / ApproachCounter）→ waitmovement
	→ msgbox TakeThisToProfOak → setvar VAR_MAP_SCENE_VIRIDIAN_CITY_MART, 1
	→ giveitem_msg ReceivedOaksParcel, ITEM_OAKS_PARCEL, 1, MUS_OBTAIN_KEY_ITEM
	→ setvar VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 5 → releaseall
```

（data/maps/ViridianCity_Mart/scripts.inc:1-35）

之后柜台的台词也由这个变量决定（":46 `goto_if_eq VAR_MAP_SCENE_VIRIDIAN_CITY_MART,
1` → 只说 "say hi to OAK"；实验室的 `ReceiveDexScene` 再把它推到 2，
PalletTown_ProfessorOaksLab/scripts.inc:576/:679）。

## 二、这一轮做了什么

1. **移动数据**：`extract_movements.py` 的 MAPS 加 `ViridianCity_Mart`
   （两条 `Movement_*` 进 `movements.json`，纯新增）。
2. **交还脚本**：从 `MAP_SCRIPTS_HAND_WRITTEN` 删掉这张图；`game.rs` 里那段
   "beat_rival_in_oaks_lab 且没有图鉴且没拿过包裹 → 拼一句台词 + 塞进背包"
   的手写块整段删掉。现在走 `ON_FRAME`（`map_script_2 VAR…, 0, …`）→
   原作的三页 + 两段 `applymovement` + `giveitem_msg`。
3. **分支台词表**：`story_text.rs` 里 Viridian 店员的那条从
   `Cond::FlagSet("parcel_delivered")` 改成 `Cond::VarEq("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 1)`
   —— 原来那个 port 自己的 flag 随手写场景一起没了。
4. **测试**：`parcel_delivery_grants_pokedex` 改成"进场后等 OnFrame 起、
   按原作节拍翻页（框与走位交替）、再断言包裹与 `VAR_MAP_SCENE_VIRIDIAN_CITY_MART == 1`"；
   两条商店列表测试与店员台词测试按 ROM 的语义先把这个 var 置 2（跑腿已结束、
   他重新开卖）。
5. **harness**：`m04_parcel` 不再依赖 port 的 `parcel_scene` flag，改成
   "翻页直到背包里出现 OAKS_PARCEL"（场景的三页 + 走位要按节拍走）。

## 三、电池

- `cargo test -p firered-app --lib`：**1170 通过**、0 失败、5 ignored。
- `cargo test -p firered-data`：285 通过。
- `extract_movements.py --check`：一致。
- content regression：**23/23**（报告 `content_report.json`）—— 其中一个用例
  （`mart-buy-potion-and-insufficient-funds`）原来靠"Viridian 商店没有场景"，
  现在按 ROM 的语义先用调试命令把这个 var 钉成 2（见下）。
- playthrough：**11/11 pass**，553 战、10 次白屏、477.3 s
  （报告 `playthrough_report.json`）—— m04 的包裹场景现在整段是原作脚本。
- **工具**：debug 协议加 `set_var {name, value}`（和 `warp` / `give_item` /
  `set_money` 同级的夹具命令）—— 分支在 `VAR_MAP_SCENE_*` 上的地图脚本可以被
  放到用例想测的状态里。

## 四、还没做的

- 实验室那边的 `ReceiveDexScene`（给图鉴 + 5 个球 + 博士的梦想那段）仍是手写
  对话；它现在是这条链上仅存的手写环节（要跑原作脚本得先有那几张 text 与
  `special` 的支持）。
- 战斗开场过渡、双打训练家立绘、`lines.json` 里 178 条日文条目。
