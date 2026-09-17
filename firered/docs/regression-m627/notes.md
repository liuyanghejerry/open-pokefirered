# M627 — Lab 入场剧情：Oak 走进来、玩家跟进来、对手那四段

M626 的 `starter_yesno` 场景只剩两处残差：对手的朝向（108 px）和消息框下沿露出的
精灵（20 px）。查下去发现根因是端口**整段跳过了研究所的入场剧情**——
`PalletTown_ProfessorOaksLab_ChooseStarterScene`（scripts.inc:199-230）那四段对白
和两个人的走位都没接，玩家从 Pallet 的拦截直接落到 Lab 自由行动。

## 一、原作那边是什么

`MAP_SCRIPT_ON_FRAME_TABLE`：`VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB == 1`
时跑 `ChooseStarterScene`；OnTransition 在该值下把 Oak 摆到门口 (6,11) 朝上
（`ReadyOakForStarterScene`），OnWarp 把玩家转向北。场景本身：

1. Oak 走进来（`Movement_OakEnter`，六步 `walk_up`）；
2. `removeobject` Oak + `setobjectxyperm 6, 3` + `setobjectmovementtype …_FACE_DOWN`；
3. 玩家走进来（`Movement_PlayerEnter`，八步 `walk_up`，从门口 (6,12) 到球那一排 (6,4)）；
4. 对手 `WalkInPlaceFasterUp`；
5. 四段对白：`{RIVAL}: Gramps! I'm fed up with waiting!` → `OAK: {RIVAL}? Let me
   think… …Go on, choose!` → 对手 `Movement_RivalReact`（两下 walk_in_place_up）
   → `{RIVAL}: Hey! Gramps! No fair! What about me?` → `OAK: Be patient, {RIVAL}.`；
6. `setvar …LAB, 2`（南边那排 (5..7,8) 的 `LeaveStarterSceneTrigger` 就是在这个
   值上武装的）。

## 二、端口落上的

- `lab_entry_scene()`：拦截把玩家送进 Lab 之后立刻起这段 cutscene。Oak 先
  `place_npc` 到 (6,11) 朝上，走完六步后**落到 (6,3) 朝下**（新增
  `CutsceneStep::Place { who, x, y, facing }`，对应原作的
  `setobjectxyperm` + `setobjectmovementtype` + `addobject` 那一组），玩家走八步到
  (6,4)，对手转上，四段对白（`CutsceneStep::Say`，`{RIVAL}`/`{PLAYER}` 由
  `Dialogue::with_names` 展开），最后 `setvar …LAB, 2`。
- 移动表补上研究所：`scripts/extract_movements.py` 的 `MAPS` 里加
  `PalletTown_ProfessorOaksLab`（这次抽出 29 个共用 + 36 条本图序列，其中
  `Movement_OakEnter`/`PlayerEnter`/`RivalReact` 正是这一段要的）。
- **南边那排的武装改回原作**：原来端口用"队伍为空"来顶替 var 检查（并注释说
  因为御三家的场景被折叠了），于是入场那条八步的走位一穿到 (6,8) 就被 Oak
  叫住 ✗。现在 `ChooseStarterScene` 自己把 var 推到 2，`coord_armed`
  按地图数据（var == 2 / var == 3）放行——入场那段走位不再被打断。
- 单测 `the_lab_entry_walk_carries_the_player_eight_tiles`：八步 `walk_up`
  必须真的把人送到 (6, 4)（这条测试就是上面那个 bug 的照妖镜）；
  `lab_south_row_guards_the_starter_and_starts_the_rival` 改成按 var 2 / var 1
  两个状态断言。

## 三、回归

- `cargo test -p firered-app`：**1110 通过 / 0 失败 / 5 忽略**。
- `starter_yesno` 场景：**128 → 20 px（0.05%，pass）** —— 对手朝向那 108 px 归零
  （入场剧情接上后，他和真机一样停在"朝上"）；剩 20 px 是消息框下沿露出的玩家
  精灵头，横向差 2 px（记在下一轮）。
- 全电池（`--strict`）：**28 场景 26 pass**，与基线相同的两个 `needs_review`
  （`battle_move_anim` 223 px、`battle_move_anim_growl` 371 px），其余全部 0 px。
- `content_regression.py`：**23/23 通过**。
- `playthrough_frlg.py`：**11/11 里程碑通过**（553 场战斗、10 次白屏重规划，
  493 s）——`m02_starter` 现在按原作的形状多页一段（Lab 入场那四段）。

## 四、下一轮

- 那 20 px：玩家精灵在消息框下沿的 2 px 横向偏移（多半是脚本走位收尾时的
  子像素）。
- 地图名横幅（`DrawMapNamePopup`）的位置/框/字体/停留帧。
- 命名屏残余：键盘光标形状、右侧框闪烁态、顶部条 531 px。
