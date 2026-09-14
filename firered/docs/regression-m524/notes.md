# M524 — 机关演出动画（剧情脚本第六刀）

M523 把三族 metatile 机制（旋转箭头、下坡牵引、扶梯/方向楼梯）接上之后，演出还是
"瞬移"：落穴直接换图、扶梯直接淡出、箭头按常速平移。本轮照 decomp 的字段表把三处的
**帧数与精灵偏移**补上，并把时序做成可单测的相位函数（本仓库既有的
`summary::flip_phase` / `berry_pouch::wobble_angle` 同款写法）。

---

## 1. 落穴的落体演出（`data/scripts/hole.inc:23-32`）

原脚本逐行：

```
EventScript_DoFallWarp::
	lockall
	delay 20                       @ 站着不动 20 帧
	applymovement LOCALID_PLAYER, Movement_SetInvisible
	waitmovement 0
	playse SE_FALL                 @ SE_FALL = 37（include/constants/songs.h:41）
	delay 60                       @ 60 帧只闻其声（玩家精灵不可见）
	special DoFallWarp             @ → DoFallWarp（src/field_fadetransition.c:585-589）
	waitstate
	end
```

落地在 `game.rs`：

- 新增 `WarpKind::Fall` + `advance_warp_fall`：stage 0 = 20 帧站立（`FALL_DELAY_BEFORE_HIDE`），
  到点播 `sfx::SE_FALL` 并隐藏玩家（`WarpAnim::player_hidden` 对 Fall 的 `stage >= 1` 返回真）；
  stage 1 = 60 帧（`FALL_DELAY_TO_WARP`）后 `enter_map`；stage 2 = 16 帧淡入
  （`FieldCB_FallWarpExit`，`WARP_FADE_LEN`）。
- `on_arrive` 里踩到 `MB_FALL_WARP` 时走它（原作的入口是 `TryStartWarpEventScript` →
  `MetatileBehavior_IsFallWarp`，`src/field_control_avatar.c:889-894`），
  且不发 `SE_EXIT`（`DoWarp` 的那声是别人的）。
- 相位函数：`fall_phase(frame) -> FallPhase::{Standing, Falling}`（边界 = 第 20 帧）。

**未做**：`FieldCB_FallWarpExit` 的入场是"从黑里站起来"（`PlayerNotOnBikeCollide` 的
落下动画/`sInitialPlayerAvatarState`），本端口只有淡入；落体的画面滚动（镜头跟到目的地）
也没有——两处都记在 §5。

---

## 2. 扶梯的滑行演出（`src/field_effect.c:1323-1400`、`:1495-1525`）

| 帧 | 原作 | 本端口 |
|---|---|---|
| 起手 | `EscalatorWarpEffect_1` 冻结对象、`StartEscalator(up)`；`_2` 播 `SE_ESCALATOR`（= 73，`songs.h:77`） | `advance_warp_escalator` stage 0 第 1 帧播 `sfx::SE_ESCALATOR` |
| 出向 0-8 | `Escalator_AnimatePlayerGoingDown/Up`：`x2 = Cos(角, n)`、`y2 = Sin(角, n)`，`n` **每两帧 +1**、`n > 3` 结束 | 每帧按 `escalator_offset(frame, up)` 与上一帧的**差值** `actor.nudge` |
| 出向结束 | `Escalator_BeginFadeOutToNewMap()` | stage 1：16 帧淡出后 `enter_map` |
| 入向 0-31 | `EscalatorWarpInEffect_2/3`：幅度从 **16** 每两帧 −1 直到 0，同一组 `Cos(0x84)/Sin(0x94)` | stage 2：`escalator_arrival_offset(frame)` 的差值 nudge + 32 帧淡入，最后一帧精确归位 |

- 角度：下行用 `Cos(0x84,·)`/`Sin(0x94,·)`，上行用 `Cos(0x7c,·)`/`Sin(0x76,·)`
  （`field_effect.c:1404-1430`）；`Sin(i,a) = (a * gSineTable[i]) >> 8`、
  `Cos(i,a) = (a * gSineTable[i+64]) >> 8`（`src/trig.c:1-9`），
  本端口用 `battle::SINE_TABLE` / `battle::sin_scaled`（Q8.8）。
- 相位函数：`escalator_offset(frame, up)`、`escalator_arrival_offset(frame)`；
  常量 `WARP_FADE_LEN = 16`。
- 入口：`TryArrowWarp` 里扶梯走 `DoEscalatorWarp`（`field_control_avatar.c:852-877`），
  所以 `WarpKind::Escalator` **不发 `SE_EXIT`**；方向楼梯仍走普通淡出。

---

## 3. 旋转箭头的 `PlayerGoSpin`（`src/field_player_avatar.c:927-930`）

- `PlayerGoSpin(direction)` = `PlayerSetAnimId(GetSpinMovementAction(direction), 3)`；
  `GetSpinMovementAction` 按朝向给 `MOVEMENT_ACTION_SPIN_{DOWN,UP,LEFT,RIGHT}`
  （`event_object_movement.c:1019-1025`），
  各 `MovementAction_Spin*_Step0` 调 `InitSpin(objectEvent, sprite, direction, MOVE_SPEED_FAST_1)`
  （`:7746-7794`）——即**强制那一步按奔跑速度走**（速度表 `:158-164`：
  `MOVE_SPEED_NORMAL` = 步行、`MOVE_SPEED_FAST_1` = 奔跑/冲浪/冰面滑行）。
- 本端口：新增 `game.spin_push`（落点是 0x54-0x57 时为真），并入
  `actor.set_running(...)` 的条件，于是箭头格上的强制步是 **8 帧/格**（步行 16 帧/格），
  离开箭头格自动复位。
- **未做**：`GetSpinDirectionAnimNum` 那套"原地打转"的角色动画（本端口没有逐角色
  动画系统，只有行走帧），记在 §5。

---

## 4. 测试映射（4 条新增）

| 测试 | 观测 | 撤销实现后 |
|---|---|---|
| `fall_hole_runs_its_20_60_frame_script` | 相位边界 `fall_phase(19)=Standing / (20)=Falling`；逐帧驱动：20 帧内玩家可见，第 20 帧起隐藏且 `sfx.last()` 是 `SE_FALL`，60 帧后仍在地图里，再 60+ 帧才换图，最后 16 帧淡入结束 | FAILED |
| `escalator_slide_phases_follow_the_sine_offsets` | 出向相位：第 0/1 帧为 0、幅度每两帧 +1、第 8/9 帧到顶峰（x ≈ −4px）、上下行角度不同；入向从 −16px 回到 0；端到端逐帧驱动 9+16+32 帧走完，`SE_ESCALATOR` 在起点 | FAILED |
| `spin_arrows_step_at_running_speed` | 箭头格上 8 帧走完一格（对照：普通地面 16 帧）、`spin_push` 标志开关 | FAILED |
| `stair_warp_cutscene_timeline`（既有） | 结构体新增 `offset` 字段后仍绿（楼梯的斜滑不受影响） | — |

---

## 5. 仍未做

1. **落体的镜头与起身**：`FieldCB_FallWarpExit` 的"从黑里站起来"、落体期间镜头跟随
   目的地，本端口只有淡入 + 精灵隐藏。
2. **原地打转动画**（`GetSpinDirectionAnimNum`）：需要逐角色的 spin 帧序列，
   本端口只有行走帧，箭头上的转向是"直接平移"。
3. **扶梯的镜头锁定**（`CameraObjectReset2`）与 `FreezeObjectEvents()`：本端口期间
   NPC 仍在走动（没有全局冻结开关）。
4. **下坡牵引的冲刺档**：`MOVE_SPEED_FASTER`（下坡时比普通骑行更快，`src/bike.c`）
   未接，本端口骑行只有单一速度。
5. 剧情线其余缺口照旧：TradeCenter 联机 2 条触发器、金银游戏中心老虎机、
   训练家粉丝俱乐部、`text_fallback` 里约 30 条第二条台词。

---

## 6. 电池与数目

| | 结果 |
|---|---|
| `cargo test -p firered-app` | **731 passed / 0 failed**（728 + 3） |
| `cargo test -p firered-data` | **208 passed / 0 failed** |
| `cargo test -p firered-app --features audio` | **736 passed / 0 failed** |
| `scripts/content_regression.py --output /tmp/m524-content` | **13/13 pass** |
| `scripts/playthrough_frlg.py --output /tmp/m524-play` | **m01–m05 全到** |
| `scripts/visual_oracle.py --output /tmp/m524-vo` | **18 场景全 pass**（17 个 0px，`summary_flip` 26px = 0.0677%），校准 **3/3**；本轮只动传送/移动演出，**无漂移** |
| `scripts/verify_story_text.py` | 80 行 0 diff（本刀未动台词表） |

---

## 7. 提交列表（本刀）

| 提交 | 内容 |
|---|---|
| `c6cfaed` | 落穴的落体演出（20 帧站立 + 隐藏 + SE_FALL + 60 帧 + 换图） |
| `14c9f7a` | 扶梯的滑行演出（出向 9 帧摆动 + 淡出换层 + 入向 32 帧落位） |
| `6c52a69` | 旋转箭头按奔跑速度强制移动（PlayerGoSpin） |
| 最后一笔 | 文档（本文件 + FIDELITY_AUDIT + PROGRESS M524 小节） |
