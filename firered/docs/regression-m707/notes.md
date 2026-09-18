# M707 — 护士的鞠躬（`nurse_joy_bow` / `Movement_Bow`）

M706 把唤醒脚本整段跑起来了，只有最后一步是空转：`applymovement VAR_LAST_TALKED,
Movement_Bow` 里的 `nurse_joy_bow` 还挂在移动执行器的"不支持"名单上。这一轮补上，
治疗场景（普通治疗与白屏醒来）的鞠躬都点亮了。

## 一、原作是什么

```
Movement_Bow::                 (data/scripts/pkmn_center_nurse.inc:63-66)
	nurse_joy_bow
	delay_4
	step_end
```

`nurse_joy_bow` = `MOVEMENT_ACTION_NURSE_JOY_BOW_DOWN`（asm/macros/movement.inc:98，
include/constants/event_object_movement.h:179 = 0x5B）。动作本体：

```c
static bool8 MovementAction_NurseJoyBowDown_Step0(...)
{
    StartSpriteAnimInDirection(objectEvent, sprite, DIR_SOUTH, ANIM_NURSE_BOW);
    return FALSE;   // 动作在动画播完前不退场
}
```
（src/event_object_movement.c:7020-7024）

动画 `sAnim_NurseBow`（src/data/object_events/object_event_anims.h:854-859）：

```
ANIMCMD_FRAME(0, 8),    // 站立 8 帧
ANIMCMD_FRAME(9, 32),   // pic 9 = 鞠躬那张
ANIMCMD_FRAME(0, 8),    // 回到站立
ANIMCMD_END
```

护士的 pic 表把 pic 9 映到她 sheet 的第 4 张图（端口里是索引 3）——
M652 已经量过：`docs/regression-m652` §七-2 记的就是这条"没核"的空白。

## 二、这一轮做了什么

1. **移动数据**：`Instruction::NurseBow`（`crates/firered-data/src/movement.rs`）：
   解析 `nurse_joy_bow`、`frames() = 48`，并公开
   `NURSE_BOW_STAND_FRAMES = 8` / `NURSE_BOW_DOWN_FRAMES = 32`（三拍的时长）。
2. **抽取器**：`data/scripts/pkmn_center_nurse.inc` 进 `SHARED_FILES`，
   `nurse_joy_bow` 从不支持名单里划掉。`assets/movements.json` 重生成
   （纯新增一条 `Movement_Bow`）。
3. **执行器**：`MovementTask::begin` 对 `NurseBow` 做
   `StartSpriteAnimInDirection(…, DIR_SOUTH, …)` 的那一半——朝南 + 给对象挂上
   `bow = Some(0)`；`tick_npcs` 每帧推进它，48 帧后清掉。
4. **画法**：NPC 的取帧从 `draw_npcs` 里抽成 `npc_sheet_frame(npc, sheet)`
   （行走节奏 + 只有立绘的表 + 现在的鞠躬），中段 32 帧画 sheet 的**末帧**
   （护士 = 那张低头图），前后 8 帧画南向立绘。

## 三、单测

- `movement::tests`：`nurse_joy_bow` 解析成 `NurseBow` 且 `frames() == 48`。
- 新 `game::tests::the_nurses_bow_plays_its_three_beats`：路由 4 中心的护士
  —— `applymovement VAR_LAST_TALKED, Movement_Bow` 之后她朝南、`bow` 计时器
  从 0 走到 48；第 8~40 帧取到的是她 sheet 的末帧、前后是南向立绘、48 帧后
  计时器清空。

## 四、电池

- `cargo test -p firered-app --lib`：**1163 通过**、0 失败、5 ignored。
- `cargo test -p firered-data`：**285 通过**。
- `extract_movements.py --check` / `extract_object_scripts.py --check`：一致。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、`playthrough_report.json`
  —— 10 次白屏的护士场景现在都在鞠躬那一步多停 48 帧。

## 五、还没做的

- `CB2_WhiteOut` 的 120 帧淡出与 `FadeInFromBlack`（仍折进 16 帧 hold）。
- 其它"特殊姿态"移动（`reveal_trainer`、`shake_head_or_walk_in_place`、
  `start_anim_in_direction`）还在不支持名单里；用到它们的场景目前整段退回手写。
