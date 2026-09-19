# M808 — 障碍物倒下那段动画回到原作指令上（`cut_tree` / `rock_smash_break`）

## 缺口

砍树/碎岩在端口里一直是**自己的一套**：交互命中 `try_cut_tree` / 手写分支 → 直接
`set_flag` + 把对象从列表里删掉，树是"瞬间消失"的。原作的形状不是这样——
`EventScript_CutTreeDown` 里是一对命令：

```
	applymovement VAR_LAST_TALKED, Movement_CutTreeDown
	waitmovement 0
	removeobject VAR_LAST_TALKED
```

`Movement_CutTreeDown` 只有一条指令 `cut_tree`（`MOVEMENT_ACTION_CUT_TREE`，
data/scripts/field_moves.inc:33-35；碎岩是 `rock_smash_break`，:98-100）。这两条
标签此前**根本不在 `assets/movements.json` 里**，原因是抽取器把这两个指令当成
不支持的族跳过（`UNSUPPORTED` 里写着 `cut_tree` / `rock_smash_break`），于是整个
标签被丢掉：`applymovement` 找不到序列 → `note_script_gap` → 场景静默跳过，
`waitmovement` 也立刻返回。端口因此永远看不到那 24/32 帧的消失图 + 32 帧闪烁。

## 原作语义（本次照抄的对象）

`MovementAction_CutTree_Step0/1/2`（src/event_object_movement.c:7163-7189）
与碎岩的三步（:7135-7161）逐字相同，只有动画表不同：

| 步骤 | 原作 | 端口 |
|---|---|---|
| 0 | `SetAndStartSpriteAnim(sprite, ANIM_REMOVE_OBSTACLE, 0)` | 记 `obstacle = Some((0, pic))` |
| 1 | `SpriteAnimEnded(sprite)` 后 `SetMovementDelay(sprite, 32)` | 动画段 24/32 帧跑完进闪烁段 |
| 2 | 每帧 `objectEvent->invisible ^= TRUE`，延迟耗尽时 `invisible = TRUE` | 奇数帧不画，32 帧后**一直**不画 |

- 树的 `sAnim_TreeCut`：四张消失图，每张 **6** 帧，共 24
  （src/data/object_events/object_event_anims.h:869-875）；
- 岩的 `sAnim_RockBreak`：四张，每张 **8** 帧，共 32（…:861-867）。

两者共用同一个动作、同一张 `ANIM_REMOVE_OBSTACLE` 口，只是每张图的帧数不同，所以
端口把它做成**带参数的一条指令** `Instruction::ObstacleBreak { pic_frames }`：
`cut_tree` → 6、`rock_smash_break` → 8，`frames()` = `pic_frames * 4 + 32`。

## 落地

1. **抽取器**（`scripts/extract_movements.py`）：`cut_tree` / `rock_smash_break`
   从 `UNSUPPORTED` 挪进 `KNOWN_PREFIXES`，重出 `assets/movements.json`
   （`common` 152 条；新增 `Movement_CutTreeDown`、`Movement_BreakRock`，diff 纯增 8 行）。
2. **指令**（`crates/firered-data/src/movement.rs`）：`ObstacleBreak { pic_frames }`
   + 两个常量 `CUT_TREE_PIC_FRAMES = 6` / `ROCK_SMASH_PIC_FRAMES = 8`。
3. **执行与绘制**（`crates/firered-app/src/game.rs`）：`Npc.obstacle: Option<(t, pic)>`
   时钟（每帧 +1，到 `pic*4 + 32` 停住——原作那里 `invisible` 就一直是 TRUE 了）、
   `npc_sheet_frame` 的取图（`t / pic` 取第几张；闪烁段奇帧返回"不画"的哨兵）、
   绘制循环跳过哨兵。
4. **砍树改走原作脚本**（对照 M773 给石头做的同一件事）：交互命中树时先
   `start_object_script("EventScript_CutTree")`，跑得动就交给脚本——于是**徽章闸门、
   队伍检查、YES/NO、`bufferpartmonnick`/`buffermovename` 写出的
   "CHARMANDER used CUT!"、倒下的动作、`removeobject`** 全是原作那一串；跑不动
   （脚本没编进表）才回退到手写的 `try_cut_tree`。石头本来就是脚本优先（M773），
   这次它自动获得了同一套倒下动画。

## 测试

- `crates/firered-data/src/movement.rs::instructions_parse_the_macros`：两条指令的
  解析与 `frames()`（24+32 / 32+32）。
- `…::the_table_carries_the_new_families`：抽出来的表里确实带着两条标签。
- `crates/firered-app/src/game.rs::the_obstacle_plays_the_roms_removal_animation`（新）：
  逐帧采样 `(t, 画出来的第几张图)` —— 四张图各 6 帧、32 帧闪烁的奇偶、之后一直不画；
  再真起一次 `Movement_CutTreeDown`，确认指令自己会把时钟跑满 56 帧。
- `…::cut_tree_falls_with_cut`（改写）：现在是**原作脚本**在跑——没有徽章先给
  "This tree looks like it can be CUT down!" 的提示框（树不动），有徽章 + CUT 才问
  "Would you like to CUT it?"、写 "… used CUT!"、倒下、`removeobject`、走得过、
  换图后长回来。
- `…::rock_smash_breaks_and_persists` / `…::rock_smash_rolls_a_wild_encounter`：
  石头现在真的会**等 64 帧**的倒下动作（这两个用例原先按"瞬间消失"写，改成把场面
  翻完再断言）。
- 内容回归 `cut-tree-grows-back-with-the-map`：同一套真按键驱动（徽章闸门 → YES/NO →
  倒下 → 走人 → 换图长回），并加了"没徽章树不倒"的断言。
- 审计：`HAND_MOVEMENTS` 表**清空**（它是 M748 起记着这两条标签"故意不收"的地方），
  `applymovement labels (all maps): 1977 sites, 0 kept to the port's own path, 0 missing`
  （36 → 0）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1224 passed / 0 failed / 5 ignored**（M808 新增 1 条：`the_obstacle_plays_the_roms_removal_animation`） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **33/33**（46.6 s，含改写后的砍树用例） |
| `scripts/playthrough_frlg.py` | **13/13**（508.9 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems；`--calibrate` 4/4；两条 `--check` 均 "up to date" |

上面四条都是**最终代码**（含把砍树分支收紧成"语料有就用语料"的那次改动）上复跑的：
内容回归 33/33 与通流程 13/13 各跑了两遍（改动前后各一次），两遍都绿。
