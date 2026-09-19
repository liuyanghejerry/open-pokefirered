# M779 — 两处"走上来自动开打"的场面回语料（金珠桥火箭队、枯叶被抢小院）

这两场都是**坐标事件（coord event）**：玩家踩到某格，NPC 自己转过来/走上来开打。端口此前用
手写的 `*_walk_on()` 拼，这一轮把两段原作者写的触发脚本接进执行层。

## 一、原作执行层（照抄用）

- **金珠桥火箭队**（`data/maps/Route24/scripts.inc:25-46`，两格触发）：
  `…_RocketTriggerLeft/Right` 各自 `lockall` + `setvar VAR_TEMP_1, 0/1` + `goto
  …_RocketTrigger`；后者按 VAR_TEMP_1 二选一地 `call_if_eq` 走"他走过来"或"原地转身"，
  再 `applymovement LOCALID_PLAYER, Common_Movement_WalkInPlaceFasterRight` + `waitmovement 0`
  → `msgbox JustEarnedFabulousPrize` → `checkitemspace ITEM_NUGGET` →
  `call …_BattleRocket`（`giveitem_msg` → `message JoinTeamRocket` → `waitmessage`
  → `playbgm MUS_ENCOUNTER_ROCKET, 0` → `waitbuttonpress` → `setvar VAR_LAST_TALKED,
  LOCALID_ROUTE24_ROCKET` → `trainerbattle_no_intro TRAINER_TEAM_ROCKET_GRUNT_6` →
  `msgbox YoudBecomeTopRocketLeader` → `setvar VAR_MAP_SCENE_ROUTE24, 1` → `return`）
  → `releaseall`。
- **枯叶被抢小院**（`data/maps/CeruleanCity/scripts.inc:197-224`，两格触发）：
  `…_GruntTriggerTop/Bottom` 也是 `setvar VAR_TEMP_1` + `goto …_GruntTrigger`；后者
  `msgbox GruntIntro`（末页带 `{PLAY_BGM}{MUS_ENCOUNTER_ROCKET}`）→ `setvar VAR_LAST_TALKED,
  LOCALID_CERULEAN_GRUNT` → `trainerbattle_no_intro TRAINER_TEAM_ROCKET_GRUNT_5` →
  `setvar VAR_MAP_SCENE_CERULEAN_CITY_ROCKET, 1` → `goto …_GruntDefeated`
  （`msgbox` → `checkitemspace ITEM_TM28` → `giveitem_msg` → `fadescreen FADE_TO_BLACK`
  → `removeobject LOCALID_CERULEAN_GRUNT` → `fadescreen FADE_FROM_BLACK`
  → `setflag FLAG_GOT_TM28_FROM_ROCKET` → `release`）。

两处都靠**坐标事件的 var 闸**（`coord_armed`：`VAR_MAP_SCENE_ROUTE24` /
`VAR_MAP_SCENE_CERULEAN_CITY_ROCKET` 读 0 时才武装），走完脚本自己把 var 推到 1，下次不再触发
——这正是原作 `TryRunCoordEventScript` 的判据。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script`（Route24） | 手写 `rocket_bridge_walk_on()`：立刻给金珠 + 一句拼出来的话 + 直接开战 | 先走 `is_trigger_runnable` 的编译触发表；手写分支留作兜底 |
| `run_coord_script`（CeruleanCity 的两格小院触发） | 手写 `pending_cerulean_grunt` + 拼出来的开场白 | 同上（只接管 `GruntTriggerTop/Bottom` 两条，同图的对手三格触发仍走手写） |
| 测试 | 断言"踩上去金珠就在包里"（手写行为） | 改成驱动整个语料场景：翻箱、等走位，最后断言金珠/TM28 与 var 前进 |

用到的既有机件：`trainerbattle_*` 的 `ScriptWait::Battle` 与战后 `Continue`（M693 那条）、
`{PLAY_BGM}` 文本转义（已在字体层实现）、`applymovement LOCALID_PLAYER`、
`fadescreen`。

## 三、留着的差距

1. 两张图的**对手触发**（`CeruleanCity_EventScript_RivalTrigger{Left,Mid,Right}`）虽然也是
   `runnable`，但场面更大（走位 + 换主角 + 战后离开），本轮没动，仍走手写。
2. 手写兜底保留（与 M768-M778 同一政策）。
3. 金珠桥五连战本身是 `trainerbattle_single` 的视线战斗（不是坐标事件），不受本轮影响。

## 四、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
