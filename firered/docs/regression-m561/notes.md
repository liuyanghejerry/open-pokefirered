# M561 — NPC 踏步帧 / emote 气泡 / `waitmovement` 精确到对象 / 再解锁三场过场

M560 notes 的"七、没能验证"里留了三条欠账：①`emote_*` 只挂了一个 48 帧计时器，
渲染层没有气泡贴图；②NPC 的走位是插值滑行，没有踏步帧；③`waitmovement` 等的是
"所有在飞的走位"，不是它点名的那个对象。这轮把三条补上，并顺手用执行器再解锁
三场过场。

## 一、气泡（`MovementAction_Emote*` → `FLDEFF_*_ICON`）

**依据**

- 图形：`graphics/misc/emoticons.png`，48×80 = 3×5 个 16×16 帧。
- 帧表 `sSpriteImages_Emoticons`（`src/trainer_see.c:581-598`）：感叹号 0-2、
  X 3-5、双感叹 6-8、笑脸 9-11、问号 12-14。`overworld_frame(ptr, 2, 2, n)`
  就是行主序取第 n 个 16×16 块（`include/sprite.h:34`），所以 PNG 的行主序
  帧号 = ROM 的帧号。
- 动画 `sAnimCmd_ExclamationMark1` 一族（`:604-638`）：**4 / 4 / 52**，
  一个气泡活 **60 帧**。
- 精灵模板 `sSpriteTemplate_Emoticons`（`:647-655`，回调
  `SpriteCB_TrainerIcons`）、启动入口 `FldEff_*Icon`（`:657-680`）。
- 触发点：`src/event_object_movement.c:7068-7100`（`MovementAction_Emote*` →
  `FLDEFF_EXCLAMATION_MARK_ICON` / `…_QUESTION_MARK_ICON` …），
  以及 `src/trainer_see.c:585-600` 的视力仪式（同一个图标）。

**实现**

- `scripts/extract_emoticons.py` → `assets/field_effects/emoticons.bin`
  （15 帧 ×16×16 RGBA，15360 B）+ `emoticons.json`，带 `--check`。
- `firered-data::emotes`：`Emote` 五型、`LIFETIME = 4+4+52 = 60`、
  `FRAME_TICKS`、`frame_at(t)`、`frames()`（三帧的贴图号）、`from_effect(id)`
  （`FLDEFF_*` 编号 → emote，顺序同 `sSpriteAnimTable_Emoticons`）、
  `EmoteSheet::shared()/frame(i)`。
- `firered-app`：`npc_emote: Option<(Option<usize>, Emote, u32)>`，每帧按
  `Emote::LIFETIME` 推进；`MovementTask::begin` 的 `Instruction::Emote(kind)`
  把它挂到目标对象上；`draw` 在对象**格子中心上方 16px**逐像素贴 16×16
  （透明像素跳过）。

## 二、NPC 踏步帧（`NpcTakeStep`）

**依据**：`NpcTakeStep`（`src/event_object_movement.c:8933-8946`）每 `sStepTimes`
帧落位一格，落位时 `ShiftStillObjectEventCoords` 推格；走的过程中精灵播
`sAnimCmd_*` 的 Step1/Step2 帧（**正常速 16 帧一格**，`:8866-8883`），
腿部交替（`SetStepAnimHandleAlternation` 一族）。

**实现**：`Npc` 新增 `script_step: bool`（**不**复用 `walking_to`，否则会同时
把漫游 AI 也点着，AI 会按 1px/帧去拉同一格，两个驱动打架）。`MovementTask`
在 Walk / WalkInPlace 指令开始处置位（并按 `walk_parity` 交替两腿），落格或
序列结束时清掉；`npc_frame` 见到 `script_step` 就走 Step 帧表
（`facing_frames`：Down 0/3/4、Up 1/5/6、Left 2/7/8、Right 2/7/8 + hflip）。
`MovementTask::tick` 现在是 `advance()` 的壳，任务退休时统一把 `script_step`
清干净（序列末尾没有 `step_end` 的情况也不会漏）。

## 三、`waitmovement <对象>` 精确化

**依据**：`asm/macros/event.inc:616-628`——`waitmovement localId` 只等那个对象；
`localId = 0`（`LOCALID_NONE`）等"最后一次 `applymovement` 移动过的对象"。

**实现**：`MovementTask.waited: bool`；`CutsceneStep` 拆成
`Move { who, label, wait }`（`wait` = 紧跟的 `waitmovement 0`）与新的
`Wait(Option<String>)`（`None` = 宏里的 0，即最后一个任务的对象）。
`tick_cutscene` 的门从"有走位在飞"改成"**有被 waitmovement 盯上的任务**在飞
或对话框还在"。M560 的三场过场逐个补 `wait: true`，行为不变。

## 四、这一轮解锁的三场过场

1. **真新镇标志牌女士的触发场景**（`PalletTown/scripts.inc:419-424` +
   `…_SignLadyShowSign` `:428-442`）：她原地踏步面向玩家
   （`Common_Movement_WalkInPlaceFasterRight`）、玩家面向她（`…FasterLeft`），
   `waitmovement 0` 之后才念 TRAINER TIPS。之前是直接弹框。
2. **皮特市博物馆售票口**（`PewterCity_Museum_1F/scripts.inc:34-133`）：三个
   `EntranceTrigger{Left,Mid,Right}` 各按 decomp `setvar VAR_TEMP_1, 0/1/2`
   记下走的是哪个门；YES 且付得起时先走
   `…_Movement_ApproachCounter{Left,Mid,Right}` 到柜台、`playse SE_SHOP`，
   再是 "Right, ¥50!"；NO 或钱不够则是 `…_Text_ComeAgain` /
   `…_Text_DontHaveEnoughMoney` 关框后走 `…_Movement_ForcePlayerExit`
   （`walk_down`）退出。之前两处都是瞬移 + 直接弹框。
3. **常磐市路障**（`ViridianCity/scripts.inc:188-199`）：老大爷那句
   "This is private property!" 之后，玩家按 `ViridianCity_Movement_WalkDown`
   自己走下这一格，替掉原来的瞬移。

## 五、截图

`docs/regression-m561/emote_bubble.png`、`npc_step_frames.png`（各 240×160）。
两张都走游戏自己的 `draw`（与 debug 协议的 `capture_frame` 同一条路径），
由 `cargo test -p firered-app capture_m561_shots -- --ignored` 生成（粉丝俱乐部
欢迎场景需要"进过名人堂"的场景变量，协议里没有 set_var，所以用测试入口驱动；
测试在 `crates/firered-app/src/game.rs` 的 `capture_m561_shots`，默认 `#[ignore]`）。

- `emote_bubble.png`：BATTLE GIRL 头顶的感叹号气泡，停在第三帧（52 帧那一段）。
- `npc_step_frames.png`：同一场她 `…_Movement_FanApproachPlayer` 走向玩家、
  `script_step` 置位的瞬间。

## 六、测试（app 913、data 246）

| 测试 | 断言 |
|---|---|
| `emotes::tests::the_sheet_holds_fifteen_frames`（data） | 15 帧 ×16×16×4 字节、五型的三帧都在表内且第三帧有像素 |
| `emotes::tests::the_bubble_lives_sixty_frames`（data） | `LIFETIME = 60`、`frame_at` 在 0/3/4/7/8/59 的取值 = 4/4/52 |
| `emotes::tests::effect_ids_pick_the_right_emote`（data） | `FLDEFF_*` 0-4 对上五型，5 没有 |
| `an_emote_bubble_runs_its_sixty_frame_animation`（app） | 气泡挂在**被点名的对象**上、时钟 t 与帧号随 4/4/52 走、第 60 帧消失 |
| `a_walking_object_takes_step_frames`（app） | 走位期间 `script_step` 置位、`npc_frame` 给 Left 的 walk-b 帧（8）、落格回站立帧（2）且落点正确 |
| `waitmovement_holds_the_queue_on_its_own_object`（app） | 两条走位同时在飞：点名短的那条，场面在它落格后就走下去（长的那条还在飞）；点名长的那条则要等到第 16 帧；`Wait(None)` 落在最后一条上。把门改回"等所有走位"该测试即红（已验证） |
| `the_sign_lady_scene_turns_the_pair_before_the_line`（app） | 逐帧验顺序：女士先`script_step` 转向右、玩家随后转向左，台词最后才出 |
| `pewter_museum_ticket_gate`（app，改写） | YES 付钱 → 走到柜台 (14,5) 且停下；钱不够 / NO → 关框后走回 (13,6) / (14,6) |
| `viridian_triggers_road_and_gym`（app，改写） | 弹框时玩家仍在 (22,11)，关框后走回 (22,12) |
| `sign_lady_arms_after_the_start_menu`（app，改写） | 场景跑完两人朝向对、走位都结束，然后才是台词与场景变量 |

## 七、证据

```text
cargo test -p firered-data → 246 passed（M560 243 + 3 emotes）
cargo test -p firered-app  → 913 passed, 5 ignored（M560 909 + 3 新 + 1 改写；
                             capture_m561_shots 为 #[ignore] 的截图入口）
python3 scripts/extract_emoticons.py --check → up to date
python3 scripts/verify_story_text.py         → 192 行 0 diff（本刀没动台词表）
python3 scripts/content_regression.py --output /tmp/m561-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m561-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m561-vo           → 19 场景（18×0px
  + summary_flip 26px 带排除）、校准 3/3
```

三份报告抄在 `docs/regression-m561/{content,playthrough,visual}_report.json`。

## 八、没能验证 / 与作物的差异（如实说明）

- **走位期间"未 waited 的任务不阻塞队列"是实现选择**：ROM 里 `applymovement`
  之后如果脚本不 `waitmovement`，它照样往下走。端口现在按这个语义走（M560 是
  一律等），三场老过场逐个补 `wait: true` 保持原样。风险：手写场景如果忘了
  `Wait`，`say` 可能在走位还在飞的时候弹出来——这是原作的语义，不是 bug。
- **气泡与 `SpriteCB_TrainerIcons` 的差别**：ROM 的回调按对象的
  `sprite->x/y` 每帧跟随（含被推挤时的位移）并把精灵优先级压 0x53/0x52；端口
  只按对象**当前格**的像素位置贴、不参与引擎的 OAM 排序（所以气泡永远盖在
  对话/菜单之下——对话在更后面的绘制阶段）。16px 的悬浮高度是 ROM 的
  `y - 16`，横向居中（`x + MT/2 - 8`）是按 16×16 贴图推的，ROM 用
  `SpriteCB_TrainerIcons` 的逐帧偏移表，端口没抄那张表（1px 级的差）。
- **视力仪式的 "!" 仍是 32 帧近似**：`sight_anim` 那条老路径没动，它画的是同
  一张感叹号贴图，节拍（32 帧）与 `FLDEFF_EXCLAMATION_MARK_ICON` 的 60 帧不同
  （M273 的近似）。两条并存的注释写在 `draw` 里。
- **没解锁的**：博物馆 `EntranceTrigger*` 里玩家先"转向柜台"
  （`Common_Movement_WalkInPlaceFasterRight`）这一步没做——它夹在选项框之前，
  要新加一种"先走位再开框"的步骤；常磐市道馆门的
  `ViridianCity_Movement_JumpDownLedge`（`jump_2_down`，两格跳下）也没做，
  `jump_*` 家族在数据层解析得到但执行器没有专门实现（会退化成"立即一格"），
  玩家在道馆门口仍是被瞬移一格。
- **`walk_in_place_*` 的踏步帧是按 speed 表给整段动画**（Faster = 6 帧一换腿），
  ROM 的 `NpcTakeStep` 在那里会以 8 帧节奏走两腿；长短一致、中途腿的切换点
  可能差一帧。
