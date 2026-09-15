# M560 — `applymovement` 走位执行器

M559 notes 点名的"结构性缺口"：端口的剧情脚本是手写的，没有多步走位的执行器，凡是
"NPC 走过来 / 玩家被带路"的过场都做不了。这轮把执行器做出来，并用它解锁三场真实
过场。

## 一、指令表与每帧步进（测量）

**数据来源**：`asm/macros/movement.inc`（172 条 `create_movement_action`）、
`include/constants/event_object_movement.h:88+`（每条宏的 opcode）、
`src/event_object_movement.c` 的 `gMovementActionFuncs*` 与步进表、
`data/scripts/movement.inc`（共享的 `Common_Movement_*`）与
`data/maps/<Map>/scripts.inc`（各图自己的 `*_Movement_*`，含图内 `.macro` 简写）。

**每帧步进**（`src/event_object_movement.c:8866-8931`）：

| 速度 | 一格的帧数 | 依据 |
|---|---|---|
| `MOVE_SPEED_NORMAL`（`walk_*`） | **16** | `sSpeedNormalStepFuncs` = 16 × `Step1`（:8866-8883），`sStepTimes[MOVE_SPEED_NORMAL]`（:8925-8931） |
| `MOVE_SPEED_FAST_1`（`walk_fast_*`，跑步/冲浪/冰面滑） | **8** | `sSpeedFast1StepFuncs` = 8 × `Step2`（:8885-8895） |
| `MOVE_SPEED_FAST_2`（`walk_faster_*`，水流/自行车） | **6** | `sSpeedFast2StepFuncs`（:8897-8904） |
| `MOVE_SPEED_FASTER` | **4** | `sSpeedFasterStepFuncs`（:8906-8911） |
| `MOVE_SPEED_FASTEST` | **2** | `sSpeedFastestStepFuncs`（:8913-8917） |

`NpcTakeStep`（**:8933-8946**）就是"数够 `sStepTimes[speed]` 次就把这一格落位"，
落位时 `ShiftStillObjectEventCoords` 把引擎坐标推到新格（`UpdateMovementNormal`，
**:5339-5349**）。

**其余指令**：`delay_N` 就是 N 帧（`Common_Movement_Delay48` = 三个 `delay_16`）；
`face_*` 只转向（0 帧）；`walk_in_place_*` 是原地踏步动画（同速表帧数，但不换格）；
`emote_*` 只是把气泡挂上去（`MovementAction_Emote*`），**不占帧**——想要停顿的
脚本自己跟一条 `Common_Movement_Delay48`（粉丝俱乐部那场正是如此）；
`face_player` / `face_away_player` / `face_original_direction` 按下；`set_invisible`
/`set_visible` 切可见性；`step_end` 结束序列。

**`waitmovement` 的语义**（`asm/macros/event.inc:616-628`）：等**指定的对象**，
`localId` 为 0（`LOCALID_NONE`）时等"最后一次 `applymovement` 的那个对象"；
对象不在被移动时什么也不做。端口的近似：**等所有在飞的走位**（见 §3 的说明）。

## 二、数据侧

- **`scripts/extract_movements.py`**：读 `data/scripts/movement.inc` 与白名单里各图
  的 `scripts.inc`，把文件内 `.macro`（如皮特市的 `walk_to_gym`）**就地展开**，
  再按指令族过滤（自行车的 acro/wheelie、水流、affine、glide 等一律舍弃——那条
  序列整条不入表，端口宁可不播也不播半条），写出 **`assets/movements.json`**
  （**17 条 `Common_Movement_*` + 74 条各图 `*_Movement_*`**）。`--check` 可做
  一致性校验。
- **`crates/firered-data/src/movement.rs`**：`Instruction`/`Dir`/`Speed`/`Emote`
  与 `frames()`（上文速表）、`Instruction::parse`（按 `asm/macros/movement.inc`
  的拼法解析：速度前缀夹在 `walk_` 与方向之间）、`MovementSet`（按地图查，
  查不到回落共享表）。3 条单元测试：速表、宏名解析、抽出来的序列（含
  `walk_to_gym` 展开后的 63 条与它的收尾）。

## 三、执行侧（`crates/firered-app/src/game.rs`）

- **`MovementTask`**：一个对象（`Some(npc 下标)` 或 `None` = 玩家）+ 指令表 +
  游标 + 帧钟。逐帧推进：`walk` 在 N 帧里把 `px/py` 从旧格插值到新格（落位时
  顺手把 `home` 也移到新格，这样后续的 `face_original_direction` 与交互都按新位置
  算）；`delay_N` 数帧；`face_*` 与 `set_visible` 立即生效；`step_end` 退休。
- **并行**：`FireRedGame::movements: Vec<MovementTask>`——原作的
  `applymovement 甲` + `applymovement 乙` + `waitmovement 0` 是同时走、等最后一个，
  端口一次可以挂多个任务，全部结束才算 `waitmovement` 通过（差异见 §6）。
- **输入端门**：一有任务在飞，`update` 就把输入换成空 `InputState`（`lock`/
  `lockall` 的等价物）；玩家自己的脚本走位由执行器写
  `player_script_dir`，`update` 末尾把它当作 `held` 交给 actor 的**原生步进动画**
  （所以玩家走位仍是 16 帧一格、和手操一致）。
- **`Cutscene` 步骤队列**：`Move{who,label}` / `Say(text)` / `Se(name)` /
  `Bgm(name)` / `Remove(script)` / `Flag(name)` / `SetVar(name,value)`。
  每个 tick 只在"没有走位在飞、也没有对话框"时取下一步——这正是
  `waitmovement` + `closemessage` 的规则；换图就丢弃整条队列。

## 四、解锁的三场过场（逐条标行号）

1. **皮特市道馆向导带路**（`PewterCity/scripts.inc:12-36`，走位在
   `PewterCity_Movement_GymGuideExit`（:243）与 `walk_to_gym` 宏（:58-116））：
   触发行 `:256-282` → 问候 → `playbgm MUS_FOLLOW_ME` → 玩家 `PlayerWaitForGuideEast`
   + 向导 `GuideMoveToLeadEast` → 玩家 `PlayerWalkToGymEast`（63 条，含宏展开）
   + 向导 `GuideWalkToGymEast`（64 条）→ "Go take on BROCK!" → 向导
   `GymGuideExit` 走人 → `removeobject` + `clearflag`。
2. **皮特市博物馆讲解员的带路**（`PewterCity/scripts.inc:63-100`，四个朝向的走位在
   `:428-465`）：选 NO → "You absolutely have to go!" → 讲解员
   `GuideWalkToMuseumSouth`（27 条）+ 玩家 `PlayerWalkToMuseumSouth`（28 条）→
   "This is it, the MUSEUM." → `MuseumGuideExit`（15 条）→ `removeobject`。
   （端口按"玩家从南边来"的朝向来取走位——该图只有这一条接近路。）
3. **粉丝俱乐部的欢迎**（`SaffronCity_PokemonTrainerFanClub/scripts.inc:9-32`）：
   场景变量 1 时 BATTLE GIRL `walk_in_place_faster_down` → `playse SE_PIN` →
   `emote_exclamation_mark` → `Common_Movement_Delay48` → "Huh? You…" →
   `…_Movement_FanApproachPlayer`（delay_16/delay_8/walk_down ×2/walk_left）→
   玩家 `walk_in_place_faster_right` → 长台词 → 场景变量 = 2。

**顺带**：`faceplayer` 之外的"说完转回去"（`Common_Movement_FaceOriginalDirection`）
现在有 `home_facing` 支撑；`set_invisible`/`set_visible` 有 `Npc.hidden`。

## 五、测试（app 909、data 243）

| 测试 | 断言 |
|---|---|
| `movement::tests::walk_speeds_are_the_roms_step_tables`（data） | 16/8/6/2 帧、`delay_16` = 16 帧、转向 0 帧 |
| `movement::tests::instructions_parse_the_macros`（data） | `walk_left`/`walk_fast_down`/`walk_slower_right`/`walk_in_place_faster_down`/`face_down_fast`/`emote_*`/`set_invisible`/`step_end` 都按宏名解析；acro 族返回 None |
| `movement::tests::the_extracted_table_has_the_cutscene_sequences`（data） | 共享表可从任意地图查到；粉丝的接近序列逐条对上；`walk_to_gym` 展开成 63 条并以八个 `walk_right` 收尾 |
| `movement_task_walks_a_tile_in_sixteen_frames`（app） | 手搭一段（转向 + 两次左 + 一次上）：**第 16 帧正好落在下一格**、中途 `px` 在插值、60 帧后到终点、朝向正确、任务自动退休 |
| `a_running_movement_owns_the_field`（app） | 走位在飞时方向键无效（玩家原地不动）；玩家自己的走位由执行器驱动，18 帧后换格、`player_script_dir` 复位 |
| `museum_guide_and_the_old_amber`（app） | NO 之后的带路**整场跑完**：第一句框 → 两个走位同时在飞 → "This is it, the MUSEUM." → 讲解员走回馆内并被 `removeobject`、玩家确实跟着走动了、隐藏旗标置位；YES 仍是化石台词 |
| `fan_club_members_answer_by_their_own_fan_flag`（app） | 欢迎场景现在按走位播：先 "Huh?"、再走过去（落点 (6,15)）、场景变量到 2，之后的粉丝答话照旧 |
| `pewter_guide_then_aide_arm_each_other`（app） | 触发行仍把场景变量推到 1，第一句框在下一帧出现 |

## 六、证据

```text
cargo test -p firered-data -p firered-app
  → app 909 passed（M559 907 + 2）/ data 243 passed（M559 240 + 3）
cargo test -p firered-app --features audio → app 919 passed（909 + 10）
python3 scripts/extract_movements.py            → 17 common + 74 map labels
python3 scripts/verify_story_text.py            → 192 行 0 diff（本刀未动台词表）
python3 scripts/content_regression.py --output /tmp/m560-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m560-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m560-vo           → 19 场景（18×0px + summary_flip 26px 带排除）、校准 3/3
```

## 七、没能验证 / 与作物的差异（如实说明）

- **`waitmovement <某个对象>`**：端口等"所有在飞的走位"，原作只等指定的那个
  （通常是最后一个）。三场过场里两个走位同长，看不出差别；真出现长短不一时，
  端口会多等一会儿（不会提前放行）。
- **气泡不画**：`emote_*` 只记 `npc_emote`（48 帧计时），渲染层还没有"!"/"?"的
  气泡贴图（M560 未做），所以粉丝俱乐部那场只有 48 帧停顿、看不到感叹号。
- **走位期间没有"逐帧动画"**：NPC 的 `px/py` 是插值的，但端口的 NPC 精灵没有
  踏步帧（原本也没有），所以看起来是在滑行；玩家一侧走的是 actor 的原生动画
  （16 帧一格、有踏步帧）。
- **未支持指令族**：自行车的 acro/wheelie、`ride_water_current`、affine 动画、
  `glide`、`spin`、`fly`、`nurse_joy_bow`、`rock_smash_break`、`cut_tree` 等
  （抽表时整条序列丢弃；端口宁可不播也不播半条）。`jump_*`/`slide_*`/
  `player_run_*` 解析出来了但**没有专门实现**（会退化成"立即一格"）。
- **`set_invisible` 只切 NPC 自身的绘制/交互**，不影响存档里的对象可见性
  （那仍走 `hidden:` 旗标）。
