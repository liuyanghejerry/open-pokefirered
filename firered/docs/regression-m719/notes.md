# M719 — 球排选御三家与实验室对手战改走原作脚本（前期最后一段手写剧情）

M718 之后，研究所里还剩两段手写：桌子上的三个球（选御三家 → 拿球 →
对手选走另一个 → 出门时开战）。这一轮把它们整段交还给语料，顺手补上
"脚本用数字指对象"这层（`LOCALID_*`）。

## 一、原作是什么

`data/maps/PalletTown_ProfessorOaksLab/scripts.inc`：

```
…_BulbasaurBall::                       @ :1085
    lock / faceplayer
    setvar PLAYER_STARTER_NUM, 0        @ VAR_TEMP_1
    setvar PLAYER_STARTER_SPECIES, SPECIES_BULBASAUR   @ VAR_TEMP_2
    setvar RIVAL_STARTER_SPECIES, SPECIES_CHARMANDER   @ VAR_TEMP_3
    setvar RIVAL_STARTER_ID, LOCALID_CHARMANDER_BALL   @ VAR_TEMP_4
    goto_if_ge VAR_MAP_SCENE_…_LAB, 3, …_LastPokeBall
    goto_if_eq VAR_MAP_SCENE_…_LAB, 2, …_ConfirmStarterChoice
    msgbox …_Text_ThoseArePokeBalls / release / end

…_ConfirmStarterChoice::                @ :1096  applymovement 让 OAK 转向右、
    showmonpic PLAYER_STARTER_SPECIES, 10, 3       textcolor 之后亮出精灵图，
    …                                             再按 PLAYER_STARTER_NUM 三选一
…_Confirm{Bulbasaur,Squirtle,Charmander}::  msgbox …_Text_OakChoosingX, MSGBOX_YESNO
…_DeclinedStarter::  hidemonpic / release / end
…_ChoseStarter::                        @ :1118
    hidemonpic / removeobject VAR_LAST_TALKED
    msgbox …_Text_OakThisMonIsEnergetic
    setflag FLAG_SYS_POKEMON_GET / FLAG_PALLET_LADY_NOT_BLOCKING_SIGN
    givemon PLAYER_STARTER_SPECIES, 5
    copyvar VAR_STARTER_MON, PLAYER_STARTER_NUM
    bufferspeciesname STR_VAR_1, PLAYER_STARTER_SPECIES
    message …_Text_ReceivedMonFromOak / waitmessage / playfanfare / waitfanfare
    msgbox Text_GiveNicknameToThisMon, MSGBOX_YESNO
    YES → EventScript_GiveNicknameToStarter（setvar VAR_0x8004, 0 +
          EventScript_ChangePokemonNickname = fadescreen + special
          ChangePokemonNickname + waitstate）
    NO  → …_RivalPicksStarter
…_RivalPicksStarter:: / …_RivalWalksTo{Charmander,Bulbasaur,Squirtle}:: / …_RivalTakesStarter::
    applymovement 对手走到"克制你的那只"的球前 → msgbox → removeobject RIVAL_STARTER_ID
    → message …_Text_RivalReceivedMonFromOak + 号角 → setvar VAR_MAP_SCENE_…_LAB, 3
```

开战不靠对话，靠**地图自己的协调触发**（`map.json` 的 `coord_events`）：第 8 行
（x = 5/6/7）挂着六个触发器，同一个坐标两组：

```
var VAR_MAP_SCENE_…_LAB == 2 → …_LeaveStarterSceneTrigger（OAK 挡你一下）
var VAR_MAP_SCENE_…_LAB == 3 → …_RivalBattleTrigger{Left,Mid,Right} → …_RivalBattle
```

`…_RivalBattle` 是 `applymovement`（双方原地转身）+ `msgbox Text_RivalLetsCheckOutMons`
+ `goto_if_eq VAR_STARTER_MON` 三选一 → 对手走近（`VAR_TEMP_2` 是左/中/右哪种站位，
9 种走位）→ `trainerbattle_earlyrival TRAINER_RIVAL_OAKS_LAB_X, RIVAL_BATTLE_TUTORIAL,
…Text_RivalDefeat, Text_RivalVictory` → `…_EndRivalBattle`（`special HealPlayerParty`
+ "Smell you later!" + 对手退场走位 + `removeobject` + `setvar VAR_MAP_SCENE_…_LAB, 4`）。

## 二、这一轮做了什么

1. **新数据层 `LOCALID_*`（`assets/local_ids.json` + `firered_data::local_ids`）**：
   `tools/mapjson` 给 `data/maps/*/map.json` 里每个 object event 一个 `local_id` 名，
   并把它的编号写成 `include/constants/map_event_ids.h`（编号 = `object_events` 里
   1 起的下标，tools/mapjson/mapjson.cpp:415-416）。新的抽取器
   `scripts/extract_local_ids.py` 从 map.json 重建这张表，并和头文件对拍
   （200 个名字、103 张地图，零差异；塔里那几张图同名同号）。
   脚本要用两种写法，所以两层都要：
   - 按名字 —— `removeobject LOCALID_OAKS_LAB_RIVAL`（端口本来就有 `local_id` 字符串）；
   - **按数字藏在变量里** —— `setvar VAR_TEMP_4, LOCALID_CHARMANDER_BALL` 之后
     `removeobject VAR_TEMP_4`（:1104/:1178），这才是"三个球里挑哪一个"的实现方式。
2. **端口接线**：`token_value` 认 `LOCALID_*`（就是它的号）、`script_handle` /
   `script_object_arg` 遇到 `LOCALID_*`／纯数字／`VAR_*` 时把号翻回**当前地图**的
   `local_id` 名再找对象 —— 这正是 `GetObjectEventIdByLocalIdAndMap` 的语义
   （号是每张地图自己的，所以只有"名字→号"能全局成立）。
3. **删手写**：`game.rs` 里 60 行的三个球重建块（自拼确认台词 + `showmonpic` +
   `ChoiceAction::StarterConfirm` + `starter_confirm_answer` +
   `starter_nickname_answer` + `rival_picks_starter` + `pending_starter_nickname` /
   `starter_nickname_keyboard` 两个字段）整段删掉；`showmonpic` / `hidemonpic` /
   `givemon` / `bufferspeciesname` / `message`+`waitmessage` / `playfanfare`+
   `waitfanfare` / `special ChangePokemonNickname`+`waitstate` 端口都有，所以语料
   直接跑得动。
4. **接口桥**（`set_var`，和 M718 的 `setflag` 桥同一套路数）：
   - `copyvar VAR_STARTER_MON, VAR_TEMP_1`（:1123）→ 端口自己的
     `starter_<SPECIES>` / `rival_starter_<SPECIES>` 两个 story flag（漫游兽的
     种族、对手的队伍还在读它们；`GetStarterSpeciesById` 的 0/1/2 映射照
     `src/field_specials.c:414-426`）；
   - `setflag FLAG_SYS_POKEMON_GET`（:1120）→ `starter_chosen`（妈妈的恢复、
     研究所对手战那几处手写代码在问它）；
   - `setvar VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 4`（`…_EndRivalBattle`）
     → `beat_rival_in_oaks_lab`。
5. **实验室第 8 行改走语料**：`run_coord_script` 里加了一条和 Trainer Tower
   同样的闸门（`map == PalletTown_ProfessorOaksLab` 时整表可跑就走
   `start_script`），删掉 `…_LeaveStarterSceneTrigger` 的手写分支（"别走开"）
   和 `lab_rival_walk_on()`（自拼对手开场白 + `pending_trainer_after_dialogue`）。
   顺带删掉 **战斗结束**那侧的 `RIVAL_OAKS_LAB_*` 手写块（原先自己 heal、自己
   remove 对手、自己弹 notice）—— 那些现在都是 `…_EndRivalBattle` 脚本的事。
6. **研究所对手的对话分支也删了**：他不再靠"说话"开战，而是自己的对象脚本
   （按 `VAR_MAP_SCENE_…_LAB` 说三句不同的话）+ 第 8 行的触发器。

## 三、连带暴露的两处状态缺口（都补成了原作语义）

1. **`FLAG_OPENED_START_MENU`**：原作在玩家第一次在野外按下 START 的那一帧
   `FlagSet(FLAG_OPENED_START_MENU)`（src/field_control_avatar.c:287）。端口只有
   自己的 `start_menu_opened` 布尔，数字层那个 flag 从没人立。它有两个读者：
   `PalletTown_OnTransition` 的 `TryReadySignLady`（`goto_if_unset
   FLAG_OPENED_START_MENU`）和 `…_RivalTakesStarter` 的
   `call_if_set FLAG_OPENED_START_MENU, …_ReadyEndSignLadyScene`。现在按 START
   会把两个一起立起来。
2. **招牌大姐的位置**：`…_ChoseStarter` 立的
   `FLAG_PALLET_LADY_NOT_BLOCKING_SIGN` 一进 Pallet Town 就让她挪到路口
   （`MoveSignLadyToRouteEntrance` → `setobjectxyperm …, 12, 2`，
   PalletTown/scripts.inc:31-35）并把她那条 (13,2) 的触发排上 —— 这是原作**故意
   挡路**的 START 菜单教学。端口的 OnTransition 本来就跑数据里的脚本，所以这条
   从 M719 起才真正生效（以前手写流程不发那个 flag）。连带把她的场景补上原作那句
   `setvar SIGN_LADY_READY, FALSE`（VAR_TEMP_2，:438），否则那块砖会反复开场。

   harness 相应绕行：北上时先试 (12,2)，被占就走 (13,2)（她的教学砖），并把她
   那场戏的框翻掉；`nav_to` 也学会在「场子被脚本占着但没有框」时空转等待
   （有上限，塔大厅那种常驻脚本不会被它卡死）。

## 四、测试跟着换轨

- 新 `start_the_lab_rival_battle()` 帮助函数把整条链走一遍（球 → 确认 →
  不取名 → 对手选球 → 走到第 8 行 → 开战），三个用例（选球 / 对手战 /
  送包裹）共用；
- `lab_south_row_guards_the_starter_and_starts_the_rival` 改成脚本语义：
  var 2 时 OAK 拦人并**把玩家往回走一格**（`Movement_PlayerWalkUp`，不再靠
  `push_player_back` 的写法），var 3 时开战并断言 `VAR_TEMP_2 == 2`（中间那格）；
- playthrough 的 m02 不再去和对手说话：`nav_to(6, 7)`（第 7 行安全）后按一下
  ↓ 踩进第 8 行，触发器自己开战；打完 `page_scene(g)` 把
  `…_EndRivalBattle` 翻完。新增的 `page_scene()` 同时按 A 处理"战斗中的按键"
  （战斗里没有对话框，只送 idle 帧会让战斗永远不动 —— 这是调试里踩到的坑）。

## 五、电池

- `cargo test -p firered-app --lib`：**1171 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**287 通过**（新增 local id 表一条）。
- content regression：**23/23**（`/tmp/cr-m719b/report.json`）。
- playthrough：**11/11 pass**（`/tmp/pt-m719g/first-clear-progress.json`）。
- `assets/golden/smoke.jsonl` 重生成：唯一差异是按下 START 之后
  `flags` 多出 `FLAG_OPENED_START_MENU`（就是上面那条原作语义）。
- 抽取器 `--check`：object scripts / movements / heal locations / local ids 一致。

## 六、还没做的（下一轮候选）

- 战斗**开场**过渡：`GetWildBattleTransition` / `GetTrainerBattleTransition`
  的 wipe/swirl，端口现在只有野生的两次灰闪、训练家战直接切。
- 双打的 `trainerslidein` 训练家立绘（双打完全不画训练家立绘）。
- 研究所剩下的手写：`ProfOak` 分支里的评级/全国图鉴已经走脚本，但
  `Aide1/2/3`、`Pokedex`、two signs 那几处还在手写表里（它们的脚本都可跑，
  可以照第 8 行的闸门把整张研究所交出去）。
- `firered/assets/text/lines.json` 里 178 条日文条目（要拿 (U) 版 ROM 为源重抄）。
