# M782 — 圣安奴号 2F 与宝可梦塔 2F 的对手行回语料；撤掉两处视线替身

M780/M781 的同一形状再走两张图：船长室走廊（三条触发）与宝可梦塔 2F（两条触发）。两处的
对手对象在 map.json 里都是 `TRAINER_TYPE_NONE` + `script: 0x0`，戏全在坐标行里；端口此前用
`STORY_TRAINERS` 把他绑成 2 格视线的对手当替身。

## 一、原作执行层（照抄用）

- **圣安奴号 2F**（`data/maps/SSAnne_2F_Corridor/scripts.inc:4-52`）：
  `…_RivalTriggerLeft/Mid/Right` 各自 `lockall` + `setvar VAR_TEMP_1, 0/1/2` + `goto
  …_RivalTrigger`；后者 `playse SE_EXIT` → `delay 5` → `playbgm MUS_ENCOUNTER_RIVAL` →
  `addobject LOCALID_SS_ANNE_RIVAL` → `delay 10` → 原地转身 → `delay 20` → 按 VAR_TEMP_1
  三选一的走进来（Mid/Right 还让玩家转向）→ `msgbox RivalIntro` → `setvar VAR_LAST_TALKED`
  → `VAR_STARTER_MON` 三选一 `trainerbattle_no_intro` → `msgbox RivalPostBattle`
  → `closemessage` → `delay 10` → `playbgm MUS_RIVAL_EXIT` → 三选一退场走位 →
  `fadedefaultbgm` → `removeobject` → `setvar VAR_MAP_SCENE_S_S_ANNE_2F_CORRIDOR, 1`
  → `releaseall`。
- **宝可梦塔 2F**（`PokemonTower_2F/scripts.inc:8-45`）：两条行同样 `VAR_TEMP_1` 二选一；
  `playbgm` → 面向玩家（两条 `applymovement`）→ **`Common_Movement_ExclamationMark` +
  `Common_Movement_Delay48`** → `msgbox RivalIntro` → 三选一战斗 →
  `msgbox RivalPostBattle` → `playbgm MUS_RIVAL_EXIT` → 二选一退场 → `playse SE_EXIT` →
  `delay 25` → `fadedefaultbgm` → `removeobject` → `setvar VAR_MAP_SCENE_POKEMON_TOWER_2F, 1`
  → `releaseall`。

两张图都只有这几格坐标事件，所以一张图的闸可以整体接管。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script` | 两条行落进那条泛化的 `*_RivalTrigger*` → `story_rival_walk_on()` | 新增 `matches!(map, "SSAnne_2F_Corridor" \| "PokemonTower_2F")` 闸，先走编译触发表；泛化分支留作兜底 |
| `STORY_TRAINERS` | 两条替身（船 (30,2)、塔 (16,5)） | **删除**（M780 的教训：语料接管后替身必须撤） |
| 测试 | `rival_walk_on_rows_start_the_same_battles`、`tower_rival_battles`、`ssanne_captain_teaches_cut` 都靠"走进视线自己开打" | 改成踩触发格 + 驱动语料场景（有箱按 A、否则空转）；船长室那条还要先 `drive_scene` 把尾段（战后箱 + 退场走位 + `releaseall`）走完才走门 |

顺带修一处断言：船上的对手开场白是 **"Bonjour! RED! Imagine seeing you here!"**（原作
`SSAnne_2F_Corridor_Text_RivalIntro`），端口旧手写文案里的 "Long time no see!" 是另一处
的台词——测试原本断言的是手写文本，本轮改成原作文本。

## 三、留着的差距

1. Silph 7F 的对手两格、11F 的坂木两格仍是手写 `story_rival_walk_on` + `STORY_TRAINERS`
   替身（两张图同样只有那几格坐标事件，下一轮可直接照此办理）。
2. 冠军房那条不是坐标事件（是对象自己的脚本），另算。
3. 手写兜底保留（与 M768-M781 同一政策）。

## 四、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
