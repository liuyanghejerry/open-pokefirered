# M780 — Route 22 对手的三格触发回语料；撤掉端口"视线战斗"的替身

Route 22 的对手（去联盟的路上）此前是端口的一处**替身**：把对手对象绑成"视线训练家"
（`STORY_TRAINERS` 表里 `(Route22, 25, 4, RIVAL_ROUTE22_EARLY_CHARMANDER, Down, 2)`），
玩家走进两格他就自己冲上来开打。原作不是这样：他的对象在 map.json 里是
`TRAINER_TYPE_NONE`（无视线、无脚本），整场戏由 `(33,4)/(33,5)/(33,6)` 三格坐标事件
推着走。这一轮把三格（早晚各三条）接进执行层，并把替身撤掉。

## 一、原作执行层（照抄用）

- 早场（`data/maps/Route22/scripts.inc:4-45`）：`…_EarlyRivalTriggerTop/Mid/Bottom`
  各自 `lockall` + `setvar VAR_TEMP_1, 0/1/2`（Mid/Bottom 还 `setobjectxyperm
  LOCALID_ROUTE22_RIVAL, 25, 5`）+ `goto …_EarlyRival`。后者：
  `textcolor` → `playbgm MUS_ENCOUNTER_RIVAL, 0` → **`addobject LOCALID_ROUTE22_RIVAL`**
  → `call_if_eq VAR_TEMP_1` 选他的走近动作（0/1 同一段，2 是另一段并让玩家转向）→
  `delay 6` → `msgbox EarlyRivalIntro` → `call_if_eq VAR_STARTER_MON, 2/1/0` 选三种开战
  分支（`trainerbattle_earlyrival TRAINER_RIVAL_ROUTE22_EARLY_*`）→
  `msgbox EarlyRivalPostBattle` → `closemessage` → `delay 10` →
  `playbgm MUS_RIVAL_EXIT, 0` → 退场走位 → `fadedefaultbgm` →
  `removeobject LOCALID_ROUTE22_RIVAL` → `setvar VAR_MAP_SCENE_ROUTE22, 2` → `releaseall`。
- 晚场（:155-198）：同一套，var 武装值是 3，`trainerbattle_no_intro
  TRAINER_RIVAL_ROUTE22_LATE_*`，收尾 `setvar …, 4`。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script`（Route22） | 手写 `route22_rival_walk_on()`：按 `VAR_MAP_SCENE_ROUTE22` 与队伍首只推 id、拼一句台词、直接开战 | 六条触发全走编译触发表；手写分支留作兜底 |
| `STORY_TRAINERS` | 有 Route22 的一条（把对手对象绑成 2 格视线的对手） | **删除**——见下 |
| 测试 | `route22_rival_and_giovanni` 靠"走进去他自己冲上来"（视线替身） | 改成踩触发格驱动语料场景；`walk_on_story_battles_…` 补早/晚两条分支的断言（含战后 `VAR_MAP_SCENE_ROUTE22` 推到 2 与 `removeobject`） |

## 三、机制笔记（这轮最重要的发现）

**替身会和语料打架。** 保留 `STORY_TRAINERS` 那条时，场景是这样坏的：语料脚本
`applymovement LOCALID_ROUTE22_RIVAL` 把对手走到玩家正前方 (33,5)，端口自己的**视线检查**
立刻把他当成 2 格视线的训练家开战——用的是替身绑的 `RIVAL_ROUTE22_EARLY_CHARMANDER`，
而脚本还停在 `msgbox` 上；于是"晚场"打出来的是早场的对手，脚本永远走不完。

调试路径留档（下次遇到同类问题可复用）：给 `start_trainer_battle` 加一行打印 → 发现它被
调用了两次而 `trainerbattle_*` 分支一次都没打印 → 说明不是脚本发的 → 打印视线分支的
NPC/玩家坐标 → 对手就站在玩家面前。结论：**只要某场戏改由语料驱动，端口用来替代它的
"自制机制"（视线绑定、预置 NPC、手写台词）就必须同时撤掉**。

## 四、留着的差距

1. `STORY_TRAINERS` 里还剩 SS Anne 的对手、Silph 7F/11F、冠军等条目——它们对应的触发行
   仍是手写（`story_rival_walk_on`），所以替身还在用；等那些行也回语料时要一并撤。
2. 手写兜底保留（与 M768-M779 同一政策）。

## 五、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
