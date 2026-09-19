# M756 — Route 22/23 的徽章守卫交回原作；顺手补上"var 装 localId"这条对象句柄

M755 的笔记把剩下没影子收的那一条点出来了：Route 22 北闸门 + Route 23 七道关卡的
**A 键那条路**仍是手写 `badge_guard_talk`，地砖那条路仍是手写 `badge_guard_trigger`。
这一轮两条一起收掉，并补上一处它们需要的小机制。

## 一、手写版与原创的差

原作的守卫是两层脚本：

* **对象脚本**（`Route22_NorthEntrance_EventScript_BoulderBadgeGuard`、
  `Route23_EventScript_<X>BadgeGuard`）：`lock` / `faceplayer` /
  `setvar VAR_TEMP_1, N` / `bufferstdstring STR_VAR_1, STDSTRING_<X>_BADGE` /
  `goto Route23_EventScript_BadgeGuard`；
* **地砖脚本**（`…BadgeGuardTrigger`）：`lockall` / 自己设 `VAR_TEMP_1`、
  `VAR_0x8009`（守卫的 localId）/ 缓冲徽章名 / `goto` 到共享的
  `Route23_EventScript_BadgeGuardTrigger`；
* **共享判定**（`data/scripts/route23.inc:38-198`）：`goto_if_ge
  VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1` → `switch VAR_TEMP_1` → 每档
  `goto_if_set FLAG_BADGE0N_GET` 分"认了"与"缺这枚"。认了的走
  `message Text_OhThatsBadge{,GoRightAhead}` + `playfanfare MUS_LEVEL_UP` +
  `waitbuttonpress` + `copyvar VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1`；缺的走
  `msgbox`/`message` + `playse SE_BOO` + `applymovement LOCALID_PLAYER,
  Route23_Movement_WalkDown`（守卫也转身）+ `waitmovement`；闸门那档（BOULDER）
  还有自己的两句。

手写版缺的：**没有 `SE_BOO` 与 `MUS_LEVEL_UP`**、**没有守卫转身**、地砖那条
用的是"直接挪格子"而不是 `applymovement`；更明显的是台词——端口的
`BADGE_CHECKPOINTS` 把徽章名写成 **"BOULDER BADGE"（带空格）**，而原作的
`STDSTRING_*_BADGE` 是 `src/strings.c:557-564` 里的 **"BOULDERBADGE"（不带空格）**，
于是守卫嘴上说的和游戏里其它地方（`PewterCity_Gym/text.inc:25`、`Route4/text.inc:74`）
全对不上。收掉之后这些话都是脚本自己的，`BADGE_CHECKPOINTS` 只剩"哪枚徽章是哪位馆主"
那一列有用（`has_flag` 的徽章折叠读它）。

## 二、顺带补的机制：`VAR_*` 装着 localId 的对象句柄

地砖脚本写的是 `setvar VAR_0x8009, LOCALID_CASCADE_BADGE_GUARD` 然后
`applymovement VAR_0x8009, …`——对象句柄本身是一个 var。端口的 `script_object_arg`
只认 `LOCALID_*` 名字、`VAR_LAST_TALKED` 与 `LOCALID_PLAYER`，这种形式会静默落空
（`local_ids.rs` 的模块注释早就把这条写下来了，但没人接）。现在补上：

* `FireRedGame::npc_by_local_id_number(u16)`：`GetObjectEventIdByLocalIdAndMap`
  的对应物——按 `LOCALID_*` 的**编号**在当前地图的对象表里找（编号就是 map.json 里
  object_events 的 1-based 序号），0（`LOCALID_PLAYER`/`LOCALID_NONE`）不中；
* `script_object_arg` 见到 `VAR_` 开头就查这一条。

这条不只 Route 22/23 用：语料里 `applymovement VAR_0x8009` 24 处、`VAR_0x8007`
7 处（Cable Club）、`removeobject VAR_TEMP_4` 3 处（大木研究所那三颗球，前期）。
新用例 `a_var_held_local_id_names_an_object` 钉住三种情况（命中 / 本图没有这个号 /
0）。

## 三、删掉的东西

`badge_guard_tier`、`badge_guard_talk`、`badge_guard_trigger`、`recognize_badge`、
`route23_scene`、`badge_refusal`、`badge_recognized_line` 全部失去调用者，一并删掉
（109 行）；`on_arrive` 里那段"先看 tier 再转 `badge_guard_trigger`"的捷径也删了，
两个地图的地砖改走和 Viridian/PalletTown 同形状的"trigger 表可跑就跑"的门。

## 四、测试

* 新增 `a_var_held_local_id_names_an_object`（见上）。
* 新增助手 `drive_scene_pressing`：`drive_scene` 只在"有框"时按键，而这些场景在
  **没有框**的时候停在 `waitbuttonpress`（认徽章的花式、商店伙计那类），空转永远
  等不到——这个助手隔帧按一次 A（也就是催按键的玩家）。
* `badge_gates_lock_and_open` / `route23_badge_checkpoints_chain` 跟着改成
  "先 `until_dialogue`、再驱动整段、最后 `idle_frames` 等玩家自己的那一步走完"，
  台词断言换成原作的拼写（`BOULDERBADGE` / `CASCADEBADGE`）。
* 内容回归里的 `league-endgame-ladder` 也是同一处：它读闸门那句时断言的是旧拼写，
  换成 `BOULDERBADGE`；另外那条路在"认了徽章"之后会停在**没有框**的
  `waitbuttonpress`（原作先播花式再写 var），而 `interact()` 到框关就返回，
  于是补了一层"按到场面放开再走"的循环——和 `playthrough_frlg.py` 里
  `mom_heal` / `nurse_heal` 学到的是同一件事。

## 五、电池

- `cargo test -p firered-app --lib`：**1205 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**（`league-endgame-ladder` 正是走 Route 22/23 与联盟那条链）
- 通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` 三条 "up to date"；
  `verify_script_coverage.py` 尾行不变（early-game scripts 34 maps / 8 hand-written、
  applymovement 1977 sites 0 missing、story_text 191 行 0 问题）。

## 六、下一步

1. `Route25_SeaCottage_EventScript_Computer`（`SpawnCameraObject` + 传送门动画）：
   需要 `LOCALID_CAMERA` 这条句柄 + `AnimateTeleporterHousing/Cable` 两个 special
   （原作是 `setmetatile` 动画，端口有 `setmetatile`，可以照 `special_field_anim.c`
   的节拍做，而不是写个假的）。
2. `PalletTown_EventScript_SignLady`（前期的过场，端口自己有 cutscene 与测试）——
   核一遍它是不是也该回语料。
3. 音频中间档与 Elite Four / Champion 的 mugshot 仍在队列里（非前期）。
