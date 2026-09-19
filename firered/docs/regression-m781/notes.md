# M781 — 枯叶对手伏击的三格触发回语料；FAME CHECKER 改由脚本发

枯叶城北侧那三格（22..24, 6）是对手伏击：原作由 `CeruleanCity_EventScript_RivalTrigger
{Left,Mid,Right}` 推着走，端口此前在同一张图上留了**两处**手写替身——`run_coord_script` 里的
`CeruleanCity_EventScript_RivalTrigger` 分支，和步进处理里的 `(22..24, 6)` 直判。这一轮两处都
退回语料，只留兜底。

## 一、原作执行层（照抄用）

`data/maps/CeruleanCity/scripts.inc:16-80`：

- 三条触发行：`lockall` + `setvar VAR_TEMP_1, 0/1/2`（Mid/Right 还
  `setobjectxyperm LOCALID_CERULEAN_RIVAL, 23/24, 0`）+ `goto …_Rival`。
- `…_Rival`：`textcolor` → **`setvar VAR_MAP_SCENE_ROUTE22, 2`** →
  `playbgm MUS_ENCOUNTER_RIVAL, 0` → `addobject LOCALID_CERULEAN_RIVAL` →
  `applymovement … RivalEnter` + `waitmovement 0` → `msgbox RivalIntro` →
  `setvar VAR_LAST_TALKED` → `call_if_eq VAR_STARTER_MON, 2/1/0` 三选一
  `trainerbattle_no_intro TRAINER_RIVAL_CERULEAN_*` → `famechecker FAMECHECKER_BILL, 0`
  → `msgbox RivalPostBattle` → `closemessage` → `playbgm MUS_RIVAL_EXIT, 0` → 退场起手
  （按 VAR_TEMP_1 二选一）→ `msgbox OhRightLittlePresentAsFavor` →
  `setvar VAR_MAP_SCENE_CERULEAN_CITY_RIVAL, 1` → **`setflag FLAG_GOT_FAME_CHECKER`** →
  **`giveitem ITEM_FAME_CHECKER`** → 解说 → `closemessage` → 退场走位 →
  `fadedefaultbgm` → `removeobject` → `releaseall`。

关键点：**FAME CHECKER 是脚本给的**（`setflag` + `giveitem` 都在脚本里），而且
`VAR_MAP_SCENE_CERULEAN_CITY_RIVAL` 一推到 1，那三格坐标事件（武装值 0）就自动失效——
"只伏击一次"是数据的事，不需要端口另记一个旗标。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script`（枯叶三条对手行） | 手写：按队伍首只挑 id、拼开场白、`pending_cerulean_rival` | 先 `is_trigger_runnable` 走编译触发表；手写分支留作兜底 |
| 同函数的枯叶小院两格 | M779 的 `matches!` 专表 | 合并成一条 `map.name() == "CeruleanCity"` 闸（对手 + 小院一起接管） |
| 步进处理里的 `(22..24, 6)` 直判 | 只看端口自己的 `cerulean_rival_done` | 加一条 `VAR_MAP_SCENE_CERULEAN_CITY_RIVAL == 0`，退成兜底 |
| 战斗结束钩子 | 无条件发 FAME CHECKER + notice | 只在**没有脚本在跑**时发（即端口自己的兜底路径）；语料路径由脚本发 |
| 测试 | 断言 `cerulean_rival_done` 旗标 | 改成驱动整场语料：翻箱、`giveitem` 落在尾段、`FLAG_GOT_FAME_CHECKER`、`VAR_MAP_SCENE_CERULEAN_CITY_RIVAL` 推到 1、再踩一次不再触发 |

## 三、机制笔记

1. **闸的先后顺序会吃掉语料。** 我先把枯叶闸放在了 `run_coord_script` 的后半段，结果
   同函数前半段那条 `script.starts_with("CeruleanCity_EventScript_RivalTrigger")` 先接住了，
   语料根本没跑（现场表现：打了整场，`script_run` 全程是 `None`，说明战斗不是脚本发的）。
   教训：**接管某个标签前，先在同一函数里搜一遍还有谁先匹配它**。
2. 端口替身与语料重叠时，"谁发道具"要明确：本轮把钩子的礼物收成"没有脚本在跑才发"，
   语料路径就完全由脚本负责。

## 四、通流程回归的连带修改

语料接管后**场面会锁住场地直到 `releaseall`**（`lockall` 是原作行为，M781 前端口的手写替身
没有这一步），`scripts/playthrough_frlg.py` 的 m11 因此改了驱动方式：

- 踩上触发格后不再等 `control_ready`（场地本来就不空），而是**驱动场面**：有对话框就按 A，
  否则空转两帧，直到进战斗或 `cerulean_rival_done` 出现；
- 战斗结束后再翻完尾段（"little present as a favor" 那对箱子 + 退场走位）并把场地等空，
  **再**断言 FAME CHECKER 到手——因为礼物是脚本尾段才发的。

这是"语料成为权威"之后测试驱动必须跟着走的一类改动：**玩家（或替身）要按原作的时间顺序
跟场面交互**，而不是假设一个立刻可走的场地。

## 五、留着的差距

1. SS Anne 2F、Pokemon Tower 2F、Silph 7F/11F、冠军房那几条对手行仍是手写
   `story_rival_walk_on` + `STORY_TRAINERS` 替身；等它们回语料时同样要撤替身（M780 的教训）。
2. 手写兜底保留（与 M768-M780 同一政策）。

## 六、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
