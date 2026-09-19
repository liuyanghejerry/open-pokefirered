# M754 — 前期那批"手写排在执行器前面"的分支，逐条交回原作

M750 把这张表列出来时，剩下的名字是：Oak 的助手、教学老人、妈妈、比尔、24 号道路的
火箭队（外加博物馆向导/琥珀学者，M752/M753 已结）。这一轮把**剩下的每一条**按同一判据
核完，并把结论落成代码：**执行器能不能整条跑（`assets/scripts/objects.json` 的
`runnable`）+ 手写版有没有少做原作的事**。

五条全部是"改"。改动的形状与 M749–M752 一致：手写分支体最前面加

```rust
if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
    return;
}
```

手写版留作兜底（语料缺这条时仍然能玩）。**顺带收掉了同一批里另外两处**：比尔 PC
（把票交回给比尔本人）和常磐市那四块地砖（把教学战斗接回语料）。

## 一、五条分支各自缺什么

### 1. Oak 的助手（`Self::OAKS_AIDES`，5 条不是 4 条）

原作每张地图一条 `…_EventScript_Aide`，共享子例程在 `data/scripts/aide.inc`：
`call …_GetAideRequestInfo`（`buffernumberstring STR_VAR_1` / `bufferitemname
STR_VAR_2`）→ `msgbox …Give…, MSGBOX_YESNO` → `setvar VAR_0x8004,0` +
`specialvar VAR_RESULT,GetPokedexCount` → `buffernumberstring STR_VAR_3,VAR_0x8006`
→ `goto_if_lt VAR_0x8006,N, Aide_EventScript_HaventCaughtEnoughMons` →
`checkitemspace`/`giveitem_msg`/`setflag`/解释台词。

手写版缺的：**NO 的答复行**（`Aide_Text_GetEnoughMonsComeBackForItem` 从不出现）；
满包兜底会把 `{STR_VAR_2}` 原样打出来（手写台词只替换 `{PLAYER}`/`{RIVAL}`）；
"Great!…Here you go!"与解释台词被合成一框且顺序反了（原作先道喜再给物）；
物品名用 `replace('_'," ")` 拼，`EXP_SHARE` 印成 "EXP SHARE"。

五条 `runnable=true`、`gap=null`，用到的 17 条命令全在 `supported` 里，所以直接交回。

### 2. 教学老人（`ViridianCity_EventScript_TutorialOldMan`）

原作先 `goto_if_set FLAG_BADGE01_GET`，再按 `VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN`
分三档：`0` → `…_TutorialNotReady`（"I absolutely forbid you from going through
here! This is private property!"，他这时正**躺在路口**挡着）、`1` → 整段捕捉教学
（`call …_DoTutorialBattle`：`ShowYouHowToCatchMons` → `special
StartOldManTutorialBattle` → `waitstate` → `ThatWasEducationalTakeThis` →
`setvar …,2` → `giveitem ITEM_TEACHY_TV` → `WatchThatToLearnBasics`）、`≥2` →
`WeakenMonsFirstToCatch`。

手写版缺的：**整段捕捉教学**（WEEDLE L5 的战斗从没在正式游玩里跑过）、`setvar …,2`、
会错意的开机白（var 0 时说成教学开场白，var 1 才该说那句话），而且第二次对话就白送
TEACHY TV。改了之后 var 与旗标由语料自己写，端口只在 `set_var` 里同步一个镜像（见三）。

### 3. 妈妈（`PalletTown_PlayersHouse_1F_EventScript_Mom`）

原作 `goto_if_set FLAG_BEAT_RIVAL_IN_OAKS_LAB → …_MomHeal`，否则
`checkplayergender` 分男女两版台词；两版之后都 `applymovement LOCALID_MOM,
Common_Movement_FaceOriginalDirection` + `waitmovement 0`；`…_MomHeal` 是
`msgbox Text_YouShouldTakeQuickRest` + `call EventScript_OutOfCenterPartyHeal`
（`fadescreen` + `playfanfare MUS_HEAL` + `special HealPlayerParty`）+
`msgbox Text_LookingGreatTakeCare` 两框。

手写版缺的：**女号台词**（女角色也拿男版）、走位两条、两框之间的疗伤；把两框合成一框，
省略号写成 `...`（原作是 `…`）。

### 4. 比尔（`Route25_SeaCottage_EventScript_Bill`）

原作 `FLAG_TEMP_3`（`RETURN_AFTER_SS_TICKET`）→ `BillGoLookAtPC`；`FLAG_GOT_SS_TICKET`
→ `BillGoToSSAnne`；`FLAG_HELPED_BILL_IN_SEA_COTTAGE` → **`BillGiveSSTicket`（票在这里，
不在 PC）**；否则 `AskForHelp{Pal,Lady}` → YES 之后是四向走位进传送门 + `opendoor` /
`waitdooranim` / `playse SE_CONTEST_CURTAIN_FALL` / `closedoor` / `removeobject
LOCALID_BILL_CLEFAIRY`（`…_Movement_BillWalkToTeleporter`、
`…_Movement_BillEnterTeleporter`），末尾 `setflag FLAG_TEMP_2`；NO 之后会落到
`NoPleaseChief` 再**继续讲正题**。

手写版缺的：走位/开关门/`removeobject`/SE/`delay`/`setflag FLAG_TEMP_2`；NO 之后不进
传送门就停住；`checkitemspace` 与背包满分支；女版三句；`FLAG_GOT_SS_TICKET_DUP`、
`FLAG_SYS_NOT_SOMEONES_PC`。更要紧的是**票的位置错了**：手写 PC 直接把票和比尔的感谢
一起放了，而原作 PC 的 `RunCellSeparator` 只跑分离系统（`clearflag BILL_IN_TELEPORTER`
/ `setflag FLAG_HELPED_BILL_IN_SEA_COTTAGE` / 摄像机与传送门动画），票要回到比尔身上拿。

PC 那一半语料暂时接不了（`Route25_SeaCottage_EventScript_Computer` 的
`runnable=false`，`gap` 点在 `special SpawnCameraObject` 与传送门动画上），所以**它仍是
手写**——但按原作的分段收窄：只说 `Initiated the TELEPORTER's Cell Separation
System!`，票与感谢留给比尔的脚本。`BILL_IN_TELEPORTER` 就是 `FLAG_TEMP_2`
（`scripts.inc:1` 的 `.equ`），所以 PC 与兜底分支现在读/写的是**同一个 ROM 旗标**
（temp 块在每次读图时清，语义与原作一致），端口自造的 `bill_in_teleporter` /
`nugget_bridge_rocket_gone` 两个拼写删掉了。

### 5. 24 号道路的火箭队（`Route24_EventScript_Rocket`）

原作 `goto_if_eq VAR_MAP_SCENE_ROUTE24, 1 → …_RocketPostBattle`；否则
`msgbox JustEarnedFabulousPrize` → `checkitemspace ITEM_NUGGET`（满包 →
`…_NoRoomForNugget`）→ `call …_BattleRocket`：`giveitem_msg
ReceivedNuggetFromMysteryTrainer` → `message JoinTeamRocket` + `waitmessage` →
`playbgm MUS_ENCOUNTER_ROCKET` → `waitbuttonpress` → `setvar VAR_LAST_TALKED,
LOCALID_ROUTE24_ROCKET` → `trainerbattle_no_intro TRAINER_TEAM_ROCKET_GRUNT_6` →
`msgbox YoudBecomeTopRocketLeader` → `setvar VAR_MAP_SCENE_ROUTE24,1`。

手写版缺的：**四段台词全部**（开场、收物、入伙邀请、战败），`checkitemspace` 的回绝
分支（`bag.add` 的返回值直接丢掉），`MUS_ENCOUNTER_ROCKET`，`VAR_LAST_TALKED`，
以及"战后台词属于同一次交互"——手写版要再按一次 A 才说。奖励逐字核过：是 NUGGET，
不是 TM；原作全程不设旗标，只有 `setvar VAR_MAP_SCENE_ROUTE24,1`。

## 二、同一批里另外两处（改这次顺手收掉）

### 常磐市那四块地砖

`ViridianCity_EventScript_RoadBlocked` / `…_GymDoorLocked` /
`…_TutorialTrigger{Left,Right}` 四条都是 `runnable=true`，而且每块的 coord event
自带 arming 变量（`map.json`：var 0 / var 0 / var 1）。`run_coord_script` 里那三段手写
分支因此整段删掉，改走和 PalletTown 同一条"trigger 表可跑就跑"的门：

```rust
if self.map.name() == "ViridianCity"
    && firered_data::object_scripts::is_trigger_runnable(script)
{
    return self.start_script(script, None);
}
```

于是**教学战斗第一次真正接进了正式游玩**：踩上 (20,8)/(22,8) 会走
`…_TutorialTrigger{Left,Right}` 的两人对走 → `special StartOldManTutorialBattle`
（WEEDLE L5）→ 战后 `setvar …,2` 与 `giveitem ITEM_TEACHY_TV`。`on_arrive` 里那段
重复的手写常磐逻辑（旧代码）一并删掉——coord 事件已经先一步吃掉这些格子。

体育馆那块的"七徽章后开门"不用端口自己数了：`ViridianCity_OnTransition` 的
`call_if_eq VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR, 0, …_TryUnlockGym` 会读七个
`FLAG_BADGE0N_GET` 并把 var 推到 1，而这张图的 OnTransition 是数据驱动的。

这一改把"徽章"与"打败过馆主"两种拼写摆到了同一个门槛上，于是 `has_flag` 里补了一处
**读侧折叠**：`FLAG_BADGE0N_GET` 在 `defeated_trainers` 里有对应馆主时也读作已置
（表就用现成的 `BADGE_CHECKPOINTS`，它本来就是按徽章顺序排的馆主表）。理由是原作里这两件事
本来就是同一次胜利的两面：`FLAG_BADGE01_GET` 由馆主自己的脚本在战后 `setflag`
（`PewterCity_Gym/scripts.inc:28`）。这条也让"文档化的场景搭建"（内容回归里用
`defeat_trainer` 跳战斗）继续成立——不补的话 `league-endgame-ladder` 会卡在体育馆门口。

### 比尔 PC 的分段

见上面第 4 条。测试 `bill_hands_over_the_ss_ticket` 跟着改成"PC 之后回到比尔身上拿票"。

## 三、为对齐补的五处同步（都在这两个函数里，和 M751/M752 同一处先例）

`set_flag`：

- `FLAG_HELPED_BILL_IN_SEA_COTTAGE` → `helped_bill`
- `FLAG_GOT_SS_TICKET` → `got_ss_ticket`（`story_text` 里 PC 的 favorite-mon 行与华蓝市
  小男孩的台词都读这个拼写）

`set_var`：

- `VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN ≥ 2` → `old_man_tutorial_done`（路边女人那条
  `story_text` 行读它）
- `VAR_MAP_SCENE_ROUTE24 ≥ 1` → `route24_nugget`（桥上的 walk-on 兜底读它；这个 var 在
  原作里只有 `…_BattleRocket` 一处写 1，所以两者是同一件事）

`FLAG_TEMP_2` 成为 `BILL_IN_TELEPORTER` 的唯一拼写（不再有端口自造的同义旗标）。

## 四、测试harness学到的两件事（值得记住，别的轮次会再撞上）

1. **盒子关掉不等于脚本跑完**：`msgbox` 之后的 `ScriptWait::Box` 要在**下一帧**才续跑，
   所以"关掉对话框就 `enter_map`"会被 `start_script` 以"已有脚本在跑"挡掉。凡是
   "读完一框就要读图/再对话"的用例，改成先把这次 run 跑干净（`drive_scene`）。
   同理，`close_dialogue` 只按到框没了，不等于 run 结束了。
2. **`waitbuttonpress` 等的是按键，不是空帧**：驱动一段"框后还要按一次 A 才开战"的脚本
   时，循环里要每帧 `press(A)`，不能在没有框的时候改按空帧。
3. 顺带记下：`FireRedGame::new` 不走 `OnTransition`（那张图的"摆放类"地图脚本要
   `enter_map` 才会跑）。常磐市教学老人的 (21,11)/(21,8) 位移就是
   `ViridianCity_OnTransition` 的 `setobjectxyperm`，用例里必须先 `enter_map` 一次。
4. 场景驱动脚本（`scripts/playthrough_frlg.py`）里跟着改了三处，都是同一个毛病——**"框没了"
   不等于"场放开了"**：
   - `mom_heal`：妈妈那段现在是 `lock` + 两框 + 走位 + `release` 的完整 run，只按到
     "治疗生效"就走人，会撞在她还锁着场的时候（`m03_to_viridian` 一开始就是这么卡在屋里
     (8,7) 的：`nav_to(4,7) failed after 40 replans`）。现在先等她的场开起来
     （`wait_for(mode == dialog or script)`——**状态轮询早一帧会读到"场是空的"**，于是
     `page_scene` 立刻返回、那次 A 就留到下一步走路时开框），再 `page_scene` 整段跑完。
   - `nurse_heal`：治疗是在 `EventScript_PkmnCenterNurse_TakeAndHealPkmn` **中间**落地的
     （`special HealPlayerParty`），原来的循环一看到满血就 break，把护士的余下动作
     （鞠躬、道别框、`release`）留在场上；没人按键，`lock` 就一直握着，`nav_to` 花光
     200 次空转预算后把四个邻格记成"拒绝通过"，最后 40 次重规划全败
     （`m07_boulder` 卡在 Pewter 中心 (7,4) 就是这个）。现在改成把整段 run 跑干净。
   - `leave_center`：走出去之前先等场放开（不只是清框），否则同一件事在门口再来一遍。

## 五、电池

- `cargo test -p firered-app --lib`：**1204 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**
- 通流程回归：**11/11**
- 审计三件套：`--check` 三条 "up to date"；`verify_script_coverage.py` 仍是
  `early-game scripts: none missing (34 maps in scope, 8 hand-written)`、
  `applymovement labels (all maps): 1977 sites, … 0 missing`、
  `story_text rows reproducible from the corpus: 191 (0 problems)`；
  `--calibrate` 4/4。

## 六、下一步

1. `Route25_SeaCottage_EventScript_Computer` 的那半段（`SpawnCameraObject` + 传送门
   动画）——它是这张图最后一段手写场景，也是"摄像机对象"这个能力的第一处需求。
2. 把这张表继续往中后期推：交互分支里剩下的手写体（M750 量出约 110 条）按同一判据
   筛一遍，优先"语料 runnable 但手写排在前面"的那些。
3. 音频中间档（5–6 bit 自适应差分 + 2.7–3.2 倍率）与 Elite Four / Champion 的 mugshot。
