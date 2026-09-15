# M562 — 补齐走位指令族（jump / slide / player_run / disable_anim）+ 三场过场

M560 抽表时把 `jump_*`/`slide_*`/`player_run_*` 当"未支持"丢掉（`disable_anim`/
`restore_anim` 直接丢弃），M561 notes 也点名"常磐道馆门口还是瞬移一格"。这轮把
这几个族按原作补上，用它解锁三场过场，并补掉 M561 记的两处小差。

## 一、新指令的步进与落位（逐条依据）

### `jump_*` 三档（弧线）

| 宏 | 距离 | 帧数 | 依据 |
|---|---|---|---|
| `jump_in_place_{down,up,left,right}` | 0 格 | **16** | `InitJumpRegular(…, JUMP_DISTANCE_IN_PLACE, JUMP_TYPE_HIGH)`（src/event_object_movement.c:6878-6893） |
| `jump_in_place_{down_up,up_down,left_right,right_left}` | 0 格 | **16** | 同上；空中转身 `DoJumpInPlaceAnim`（:6806-6814） |
| `jump_{down,up,left,right}` | 1 格 | **16** | `JUMP_DISTANCE_NORMAL` + `JUMP_TYPE_NORMAL`（:6810-6876） |
| `jump_2_{down,up,left,right}` | 2 格 | **32** | `JUMP_DISTANCE_FAR` + `JUMP_TYPE_HIGH`（:5816-5878） |

- 帧数表 `distanceToTime`（`:9091-9095`）：IN_PLACE/NORMAL = 16、FAR = 32；
  弧线表索引的右移 `distanceToShift`（`:9096-9100`）：FAR 每两帧读一格。
- 位移表：`sJumpInitDisplacements`（src/data/object_events/movement_action_func_tables.h:
  763-767）在**起跳那一帧**就把逻辑坐标推一格（NORMAL/FAR 都是 1），
  `sJumpDisplacements`（:768-773）在**半程**（`sprite->sTimer == 时间/2`）
  再推 FAR 的第二格（`UpdateJumpAnim`，src/event_object_movement.c:5748-5775）。
  落位时 `ShiftStillObjectEventCoords` 归位并把 `sprite->data[2] = 2`。
- 弧线 `sJumpY_High` / `sJumpY_Normal`（`:9050-9070`，负数是往屏幕上方）：
  HIGH `-4,-6,-8,-10,-11,-12,-12,-12,-11,-10,-9,-8,-6,-4,0,0`、
  NORMAL `-2,-4,-6,-8,-9,-10,-10,-10,-9,-8,-6,-5,-3,-2,0,0`。
  端口的 `Npc::jump_z` / `player_jump_z` 就是它，绘制时从 y 减去。
- **跨台阶**：跳不查行走性（原作把坐标直接推过去），所以玩家一侧的跳由
  `MovementTask` 自己推像素（`OverworldActor::nudge`），不用 actor 的走路
  ——走路会拒绝台阶那一格。

### `slide_*`（滑）

`MovementAction_Slide*`（`:6385-6448`）：`InitMovementNormal(…,
MOVE_SPEED_FASTEST)` + `UpdateMovementNormal`，即 **2 帧一格**（`sStepTimes`，
`:8925-8931`）。滑的时候不迈腿（`sprite->animPaused` 由 `disable_anim` 管，
`:7026-7031` 是它的反面 `MovementAction_EnableJumpLandingGroundEffect` 一族）。

### `player_run_*`（玩家跑）

`StartRunningAnim`（`:5333-5337`）：`InitNpcForMovement(…, MOVE_SPEED_FAST_1)`
= **8 帧一格**，动画走跑步表。端口给 actor 的 `set_running(true)`
（`player_script_run`），结束随强制步一起复位。`_slow` 那四条同样 8 帧
（只是动画不同），端口按同名处理。

### `disable_anim` / `restore_anim`

`sprite->animPaused`（`:7026-7031` 一带的 `MovementAction_DisableAnim` /
`RestoreAnim`）：冻住/恢复精灵动画。端口用它决定滑行时**不**穿踏步帧。

### 抽表

`scripts/extract_movements.py`：`SHARED_FILES` 现在也读
`data/scripts/move_tutors.inc`（那里的标签只有单冒号 `Foo:`，解析同时认
`Foo:` 与 `Foo::`）；`MAPS` 加上 `SixIsland_DottedHole_SapphireRoom`；
`disable_anim`/`restore_anim` 从 UNSUPPORTED 挪进 KNOWN。资产 17 共享 + 74 各图
→ **21 共享 + 84 各图**。

## 二、解锁的三场过场

1. **常磐市道馆门口**（`ViridianCity/scripts.inc:43-53`）：
   `walk_in_place_faster_up` → `delay 20` → "VIRIDIAN GYM's doors are locked…"
   → `ViridianCity_Movement_JumpDownLedge`（`jump_2_down`，32 帧两格）。
   替换了原来的"瞬移一格"。
2. **SixIsland DottedHole 蓝宝石房间**（`…/scripts.inc:4-55`）：
   `FoundSapphire` → `setobjectxyperm …, 5, 0` + `addobject` → `playse SE_FALL`
   → `…_Movement_ThiefFallIn`（`face_down` + `disable_anim` + 9 × `slide_down`
   + `restore_anim`，`:198-212`，18 帧滑到坑底）→ `SE_M_STRENGTH` →
   "I was right in tailing you!" → 第二段（WAREHOUSE 口令）→ 玩家转身
   （`…_PlayerWatchThiefExit`）→ 小偷按玩家朝向走掉（`…_ThiefExitNorth/South/
   EastWest`，`:160-185`）→ `SE_EXIT` + `removeobject`。
   台词用 decomp 原文（`…_Text_FoundSapphire` / `_IWasRightInTailingYou` /
   `_SellToTeamRocketTellPassword`）。
3. **Two Island 教招老人**（`data/scripts/move_tutors.inc:405-447`）：
   `Movement_JumpInPlace{Down,Up,Left,Right}`（按玩家朝向，`:406-411`）→
   "Oh! This is the one! … Will you allow your {mon} to learn my {move}?" →
   YES 教招并说 `Text_TaughtMove`，NO 是 `Text_YouRejectIt`。
   （既有的"全进化 + 亲密度 ≥ 150"门保持不变。）

## 三、M561 的两处小差

- **博物馆"先转向柜台"**：`CutsceneStep::Ask(String, ChoiceAction)` 是这轮新加的
  步骤（走位走完才开 YES/NO 框），三个 `EntranceTrigger{Left,Mid,Right}`
  （`PewterCity_Museum_1F/scripts.inc:34-56`）现在都是
  `Common_Movement_WalkInPlaceFasterRight` → ¥50 的框。
- **视力仪式的 "!"**：原作那条路就是
  `FieldEffectStart(FLDEFF_EXCLAMATION_MARK_ICON)`（src/trainer_see.c:298-299），
  `TrainerSeeFunc_WaitExclMark`（`:307-310`）等到图标消失——即 4/4/52 的
  60 帧。端口从 M273 的"32 帧 + 画一个文本 !"改成挂真的气泡
  （`npc_emote`），golden sight trace 按新时序重放。

## 四、测试映射（app 916、data 248）

| 测试 | 断言 |
|---|---|
| `movement::tests::jump_slide_and_run_parse_with_the_roms_timings`（data） | 三档跳的帧数/格数/右移、弧线取值（FAR 读每两帧、NORMAL 每帧）、滑 2 帧、跑 8 帧、`disable_anim` 0 帧 |
| `movement::tests::the_table_carries_the_new_families`（data） | 资产里 `…_JumpDownLedge` = `jump_2_down`、小偷的滑落 = `face_down`+`disable_anim`+9×`slide_down`+`restore_anim`、教招的四个 `Movement_JumpInPlace*` |
| `a_far_jump_arcs_over_two_tiles`（app） | 起跳帧 `jump_z = -4`、第 12 帧到弧顶 `-12`、半程前不动格、32 帧落两格且 `jump_z = 0` |
| `slides_glide_and_the_players_run_is_forced`（app） | 滑行 2 帧一格且 `script_step` 为假；玩家跑 8 帧一格、`player_script_run` 随步起落；玩家跳的弧线随 `player_jump_z` |
| `viridian_triggers_road_and_gym`（app，改写） | 门口先转向、关框后跳两格到 (36,13) 且落地 |
| `dotted_hole_sapphire_and_warehouse_door`（app，改写） | 小偷默认隐藏 → 出现即 (5,0) → 30 帧后滑到 (5,9) → 两段台词 → 走掉后不在场 |
| `cape_brink_starter_tutor`（app，改写） | 非全进化/亲密度不够仍是原来的门；够格时他 `jump_z < 0` 跳一下（不迈腿）、朝向玩家、问句带 CHARIZARD 与 BLAST BURN，YES 教招、NO 不收 |
| `the_museum_counter_turns_the_player_before_the_ask`（app，新增） | 门口先 `waited` 走位、框未开；转完朝向 Right 才出现 ¥50 的问句 |
| `sight_trainer_battles_on_contact`（app，改写） | 仪式第一帧就挂上 `Emote::Exclamation` 气泡 |
| `debug_proto::tests::sight_ritual_exclam_then_walk` | 感叹号记录 32 → **59**（60 帧动画），后面仍是 4 格 × 16 帧 |
| `debug_proto::tests::golden_traces_hold` | `assets/golden/sight.jsonl` 按新时序重放 |

## 五、证据

```text
cargo test -p firered-data → 248 passed（M561 246 + 2）
cargo test -p firered-app  → 916 passed, 5 ignored（M561 913 + 3 新 + 改写若干）
python3 scripts/extract_movements.py --check   → up to date（21 + 84 条）
python3 scripts/verify_story_text.py           → 192 行 0 diff（本刀没动台词表）
python3 scripts/content_regression.py --output /tmp/m562-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m562-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m562-vo           → 19 场景（18×0px
  + summary_flip 26px 带排除）、校准 3/3
```

三份报告抄在 `docs/regression-m562/{content,playthrough,visual}_report.json`。

## 六、没能验证 / 与作物的差异（如实说明）

- **`player_run_*` 没有可演的过场**：原作只用它一次（联盟门口冠军离场，
  `IndigoPlateau_Exterior/scripts.inc:85-92`），而那一整场（对手/大木走出、
  玩家被推开、再跑下去、`DoCredits`）端口还没接。指令表、执行器与测试都在，
  场景留到下一刀。
- **`jump_special_*`、`acro_*`、水流、affine 仍是丢弃族**：`jump_special` 的
  时长表（`:9122-9150`，0x20/0x20/0x40）与低弧 `sJumpY_Low` 也一并记在这里，
  等有场景再补。
- **`nurse_joy_bow` 仍不做**：它是 `StartSpriteAnimInDirection(…, ANIM_NURSE_BOW)`
  的精灵动画（`:7020-7024`），要看护士精灵表里的 bow 帧，端口的护士贴图只切了
  朝向帧。
- **视力仪式的 60 帧是"图标动画"的时长**：原作的仪式还叠了相机与 trainer 的
  原地转向；端口这两步（转向 + 走）本来就有，但节拍按图标走完算。这正是
  `golden_sight.txt` 重放后的记录（137 条）。
- **跳的"半程推格"在端口是连续插值**：原作是起跳推一格、半程再推一格（跳一下
  坐标跳两次），端口按帧线性插值到终点，落点与总帧数一致，中途的格子归属可能
  差一帧（画面看不出来，逻辑上 `home` 只在落格时更新）。
- **Cape Brink 的 `jump_in_place` 面向取玩家朝向**（VAR_FACING）：四人（玩家）
  朝向映射到四条宏，与原作 `call_if_eq` 表一致；但原作的教招还要走选怪页面
  （`ChooseMonForMoveTutor`），端口仍是"教首发"。
