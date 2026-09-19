# M783 — 西尔佛公司的两处坐标行回语料（7F 对手、11F 坂木）

M780-M782 的同一形状收尾：西尔佛公司 7F 的对手两格与 11F 的坂木两格。两处的对象在 map.json
里同样是 `TRAINER_TYPE_NONE` + `script: 0x0`，端口此前用 `STORY_TRAINERS` 的视线替身
（7F 的对手视线 2、11F 的坂木视线 4）代替脚本。

## 一、原作执行层（照抄用）

- **7F**（`data/maps/SilphCo_7F/scripts.inc:21-52`）：两条行 `setvar VAR_TEMP_1, 0/1` +
  `goto …_RivalScene`；场景是 `playbgm MUS_ENCOUNTER_RIVAL` →
  `applymovement … Common_Movement_ExclamationMark` + 玩家转身 + `Common_Movement_Delay48`
  → `msgbox RivalWhatKeptYou` → 按 VAR_TEMP_1 二选一的走近 → `msgbox RivalIntro`
  → `VAR_STARTER_MON` 三选一 `trainerbattle_no_intro` → `msgbox RivalPostBattle` →
  `playbgm MUS_RIVAL_EXIT` → 二选一退场 → **`playse SE_WARP_IN`** → `fadedefaultbgm` →
  `removeobject` → **`waitse`** → `setvar VAR_MAP_SCENE_SILPH_CO_7F, 1` → `releaseall`。
- **11F**（`SilphCo_11F/scripts.inc:44-78`）：两条行同样二选一；
  `applymovement … WalkInPlaceFasterDown` → `delay 25` → `msgbox GiovanniIntro` →
  `closemessage` → 二选一走近（左侧那条还要玩家转向）→ `setvar VAR_LAST_TALKED` →
  **`trainerbattle_no_intro TRAINER_BOSS_GIOVANNI_2`** → `msgbox GiovanniPostBattle` →
  `closemessage` → **`fadescreen FADE_TO_BLACK`** → 三次 `removeobject`（坂木 + 两个手下）
  → `fadescreen FADE_FROM_BLACK` → `setvar VAR_MAP_SCENE_SILPH_CO_11F, 1` →
  **`setflag FLAG_HIDE_SAFFRON_ROCKETS`** + **`clearflag FLAG_HIDE_SAFFRON_CIVILIANS`** →
  `releaseall`。火箭队散去的城市状态就这样由脚本一次写完，端口的 `saffron_rockets_gone`
  标记由战斗结束钩子并行补上。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script` | 两条行落进泛化的 `*_RivalTrigger*` / `*_GiovanniTrigger*` → `story_rival_walk_on()` | 新增 `matches!(map, "SilphCo_7F" \| "SilphCo_11F")` 闸，先走编译触发表 |
| `STORY_TRAINERS` | 7F 对手 (2,6) 视线 2、11F 坂木 (6,11) 视线 4 | **删除**（语料接管后替身必须撤） |
| 测试 | 两条用例靠"走进视线自己开打"（(2,5) / (6,12)） | 改成踩触发格（(2,5) / (6,15)）+ 驱动语料场景；战斗后先 `drive_scene` 把尾段（战后箱、`SE_WARP_IN` 的传送、`fadescreen` 三连 `removeobject`、`releaseall`）走完，再做"他离场/大师球"那些断言 |

## 三、留着的差距

1. `story_rival_walk_on` 还剩冠军房那条（不是坐标事件，是对象自己的脚本）与 Three Island
   的骑车党条目；后者不是对手行。
2. 手写兜底保留（与 M768-M782 同一政策）。

## 四、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
