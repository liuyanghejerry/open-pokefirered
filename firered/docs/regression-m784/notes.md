# M784 — 深灰城的三组坐标行回语料（道馆向导、跑鞋助手、博物馆柜台）

对手行走完（M780-M783）之后，回到**前期剧情**：深灰城的三组坐标行此前都是端口自拼的
`CutsceneStep` 序列或手写分支，本轮全部交给原作的触发脚本。

## 一、原作执行层（照抄用）

- **道馆向导**（`data/maps/PewterCity/scripts.inc:256-305`，四格，武装在
  `VAR_MAP_SCENE_PEWTER_CITY == 0`）：`setvar VAR_TEMP_1, 0..3` → `msgbox
  BrocksLookingForChallengersFollowMe` → `playbgm MUS_FOLLOW_ME` → 按 VAR_TEMP_1
  三选一的带路（向导先走、玩家跟、向导再走，每段都 `waitmovement 0`）→
  `msgbox GoTakeOnBrock` → 退场走位 → `fadedefaultbgm` → `removeobject` →
  **`clearflag FLAG_HIDE_PEWTER_CITY_GYM_GUIDE`** → `releaseall`。
  **这条行不碰 `VAR_MAP_SCENE_PEWTER_CITY`** —— 把它推到 1 的是**打赢 BROCK** 的脚本
  （`PewterCity_Gym/scripts.inc:12-21`）。
- **跑鞋助手**（`PewterCity/scripts.inc:662-730`，三格，武装在 var == 1）：
  `AideNoticePlayer`（`WalkInPlaceFasterDown`）→ `waitse` + `playse SE_PIN` →
  `Common_Movement_ExclamationMark` + `Common_Movement_Delay48` → `msgbox OhPlayer`
  → 三选一的走近 → `msgbox AskedToDeliverThis` → `playfanfare MUS_OBTAIN_KEY_ITEM` →
  收鞋那两行 → `signmsg` 的说明 → 妈妈的短信 → 退场走位 → `removeobject` →
  **`setflag FLAG_SYS_B_DASH`** + `setvar VAR_MAP_SCENE_PEWTER_CITY, 2`。
- **博物馆柜台**（`PewterCity_Museum_1F/scripts.inc:33-113`，三格，武装在
  `VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F == 0`）：`setvar VAR_TEMP_1, 0/1/2` +
  原地转向 + `waitmovement 0` → `showmoneybox` → `msgbox Its50YForChildsTicket
  MSGBOX_YESNO`；YES → `checkmoney 50` → 三选一走近 → `playse SE_SHOP` →
  **`removemoney 50` + `updatemoneybox`** → `msgbox Right50YThankYou` →
  `setvar …, 1` → `hidemoneybox`；NO / 钱不够 → 各自的箱子 + `ForcePlayerExit`。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script` | 三组都走手写：向导/助手是 `CutsceneStep` 队列、博物馆是 `museum_ticket_ask()` | 新增 `matches!(map, "PewterCity" \| "PewterCity_Museum_1F")` 闸，先走编译触发表；手写分支留作兜底 |
| 测试 | `pewter_guide_then_aide_arm_each_other` 断言"向导的行把 var 推到 1"、`pewter_museum_ticket_gate` 断言按 YES 立刻扣钱、`the_museum_counter_turns_the_player_before_the_ask` 断言端口的 `CutsceneStep` 的 `waited` 位 | 改成原作语义：向导行不动 var（var 由打赢 BROCK 的脚本推）、扣钱在走近之后、转向由脚本的 `waitmovement 0`（`ScriptWait::Movement`）等 |

## 三、机制/文本偏差（本轮抓出来的）

1. **var 的归属错了**：端口的向导场景自己把 `VAR_MAP_SCENE_PEWTER_CITY` 从 0 推到 1，
   于是"没打道馆也见过助手"；原作里这步是 Brock 的败战脚本。改走语料后这条链回到原作。
2. 三处**文本**也回到原作：向导的收尾是 "If you have the right stuff, go take on BROCK!"、
   助手的第一句是 "Oh, {PLAYER}!"（后面才是 "I'm glad I caught up to you."）、
   博物馆的拒绝是 `ComeAgain` 的 "Come again!"。

## 四、通流程回归的连带修改

1. `scripts/playthrough_frlg.py` 的 m06 有一处旧断言"向导场景必须留下旗标
   （`pewter_gym_guide_done` 或 `FLAG_HIDE_PEWTER_CITY_GYM_GUIDE`）"——两个都不成立了：
   前者只是端口手写场景的自造标记，后者被脚本 `clearflag` 掉（原作语义是"下次进图他还在"）。
   改成断言**他的对象旗标是清的**，场景确实跑过由既有的 `guide_gone` 等待保证。
2. `scripts/frlg.py` 的 `nav_to`：`tries` 计的是**重规划次数**，被"场地被脚本占住"那条分支
   每次只花 4 帧——40 次重规划只有 160 帧，装不下向导重触发时长约 320 帧的带路走位
   （深灰城那三格在 `VAR_MAP_SCENE_PEWTER_CITY == 0` 时每次经过都会重演，这是原作行为）。
   该分支的空转步长改成 40 帧（上限仍是 200 次），走位期间按不出东西本来也无所谓。

## 五、留着的差距

1. 手写兜底保留（与 M768-M783 同一政策）。
2. 深灰城的 `PewterCity_EventScript_GymGuideTriggerRight`（原作注释说不可达、动作脚本没链接）
   也一并由语料接管，行为与原作一致。

## 六、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
