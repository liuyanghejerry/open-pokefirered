# M720 — Pallet Town 的草地拦截改走原作脚本（外加一个门动画漏子）

开场的最后一段手写过场：出家门往北走、被 OAK 拦下、他把你领进研究所。
以前是两处手写分支（`run_coord_script` 一处 + 走路到达那处）拼一段概述台词，
再靠 `pending_oak_lab_warp` 把人送进实验室。现在整段交给
`PalletTown_EventScript_OakTrigger{Left,Right}`。

## 一、原作是什么

`data/maps/PalletTown/scripts.inc:169-215`：

```
PalletTown_EventScript_OakTriggerLeft::
	lockall
	setvar VAR_TEMP_1, 0
	goto PalletTown_EventScript_OakTrigger
PalletTown_EventScript_OakTrigger::
	famechecker …
	textcolor NPC_TEXT_COLOR_MALE
	delay 30
	playbgm MUS_OAK, 0
	message PalletTown_Text_OakDontGoOut      @ "OAK: Hey! Wait! / Don't go out!"
	waitmessage / delay 85 / closemessage
	applymovement LOCALID_PLAYER, WalkInPlaceFasterDown
	playse SE_PIN
	applymovement LOCALID_PLAYER, Common_Movement_ExclamationMark
	addobject LOCALID_PALLET_PROF_OAK
	call_if_eq VAR_TEMP_1, 0, …_OakEnterLeft  @ 他走近
	delay 30
	msgbox PalletTown_Text_OakGrassUnsafeNeedMon   @ "It's unsafe! …"
	call_if_eq VAR_TEMP_1, 0, …_OakLeadPlayerToLabLeft
	opendoor 16, 13 / waitdooranim
	applymovement OAK, …_Movement_OakEnterLab
	applymovement LOCALID_PLAYER, …_Movement_PlayerEnterLab
	waitmovement 0
	closedoor 16, 13 / waitdooranim
	setvar VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 1
	clearflag FLAG_HIDE_OAK_IN_HIS_LAB
	setvar VAR_MAP_SCENE_PALLET_TOWN_OAK, 1
	setflag FLAG_HIDE_OAK_IN_PALLET_TOWN
	setflag FLAG_DONT_TRANSITION_MUSIC
	warp MAP_PALLET_TOWN_PROFESSOR_OAKS_LAB, 6, 12
	waitstate / releaseall / end
```

触发是 `map.json` 的协调事件：`(12,1)`/`(13,1)` 在 `VAR_MAP_SCENE_PALLET_TOWN_OAK == 0`
时开。台词、`famechecker`、`playse SE_PIN`、感叹号气泡、`opendoor`/`closedoor`
端口都已有，所以整张表直接可跑。

## 二、这一轮做了什么

1. `run_coord_script` 的"整表可跑就走 `start_script`"闸门从研究所扩到
   **PalletTown**（M719 只放了研究所）。
2. 删掉两处手写拦截：`run_coord_script` 里的分支和走路到达那处的兜底分支，
   以及只服务于它们的 `pending_oak_lab_warp` 字段（含对话框关闭时的桥）。
3. 测试 `oak_intercepts_north_exit` 改成脚本语义：翻完两段台词 + 一路到实验室
   入场戏结束，断言 `VAR_MAP_SCENE_PALLET_TOWN_OAK == 1`、
   `FLAG_HIDE_OAK_IN_PALLET_TOWN` 立起来、`FLAG_HIDE_OAK_IN_HIS_LAB` 落下、
   玩家落在球排 (6,4)。
4. playthrough m02 同步：拦截不再"跳一句话就传送"，改成把整场戏翻完
   （含之后自动接上的实验所入场戏）。

## 三、顺带挖出的门动画漏子（真 bug）

接上原作脚本之后 m06 开始挂：Pewter 的道馆向导戏「6000 帧没演完」。探针
（把 `tick_cutscene` 的拦截条件打出来）显示卡在

```
cutscene held: waited=false dlg=false door=Some((16, 13, false, 64217, true)) delay=0
```

——**一把 64217 帧前关上的门**：`scenedoor` 的 `hold` 是给"脚本 `opendoor` 把门
敞开、等 `closedoor`"用的，可 `closedoor` 走完 16 帧后这个状态没人清（`hold`
照样为真），于是 `scene_door.is_some()` 永远成立。而 `tick_cutscene` 的入场
条件里就有一条 `scene_door.is_some()` —— **这张地图之后所有的过场全被冻住**。
PalletTown 那扇 (16,13) 的门正好是草地拦截的 `closedoor` 留下的（以前手写版
本不碰门，所以从没暴露）。

修法照原作语义：门动画的最后一帧就是"关着的门"，关完就没状态可留；
只有**敞开**的门需要 `hold` 到 `closedoor`。

```rust
if d.frame < SCENE_DOOR_FRAMES || (d.hold && d.opening) {
    self.scene_door = Some(d);
}
```

`the_door_commands_animate_and_hold` 补上断言：`closedoor` 的 16 帧走完，
`scene_door` 必须归零。

## 四、harness

- m02：拦截戏改成"翻到进实验室为止"（`page_scene` 收文本），断言两句台词 +
  入场戏的 "fed up with waiting"；
- m06：道馆向导那块砖常常正好是 `nav_to` 的最后一格，他的对话框会在
  `nav_to` 返回后才起来 —— `wait_for` 只会空转，所以先 `page_scene(g)` 再等
  他离场。

## 五、电池

- `cargo test -p firered-app --lib`：**1171 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**287 通过**。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m720l/first-clear-progress.json`）。
- 抽取器 `--check`：object scripts / local ids / movements 一致。

## 六、还没做的（下一轮候选）

- 研究所里剩下那几个 NPC（Aide1/2/3、Pokedex、两块木牌）脚本都可跑，可以照
  同样闸门整张地图交出去；`PalletTown` 也只剩招牌大姐一场手写
  （`signmsg`/`normalmsg` + `special SetWalkingIntoSignVars` / `DisableMsgBoxWalkaway`
  还没有，所以她的戏仍是手写的）。
- 战斗**开场**过渡（`GetWildBattleTransition` / `GetTrainerBattleTransition`）。
- 双打的 `trainerslidein` 训练家立绘。
