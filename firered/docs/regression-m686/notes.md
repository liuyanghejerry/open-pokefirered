# M686 — 战斗两个菜单的光标：原作是 2 位棋盘，不是线性列表

这轮把**前期每一步战斗都会碰到**的底层机制对齐了：战斗行动菜单（FIGHT/BAG/
POKéMON/RUN）和招式表（FIGHT 之后那四个格子）的光标语义、光标音效，以及光标在
回合之间的存活规则。原作源码是唯一依据，逐条对照如下。

## 一、光标是两位的棋盘光标

原作 `gActionSelectionCursor` / `gMoveSelectionCursor` 存的是 **bit0 = 列、
bit1 = 行**，四个格子的下标就是 `列 + 2*行`：

```
0 (左上)   1 (右上)
2 (左下)   3 (右下)
```

`HandleInputChooseAction`（battle_controller_player.c:246-285）和
`HandleInputChooseMove`（同文件 511-564）的四个方向都是**位翻转**：

| 键 | 条件 | 结果 |
|---|---|---|
| LEFT | `cursor & 1`（在右列） | `cursor ^= 1` |
| RIGHT | `!(cursor & 1)` **且** `(cursor ^ 1) < 数量` | `cursor ^= 1` |
| UP | `cursor & 2`（在下排） | `cursor ^= 2` |
| DOWN | `!(cursor & 2)` **且** `(cursor ^ 2) < 数量` | `cursor ^= 2` |

**不环绕**：左列按 LEFT、上排按 UP 什么都不做；行动菜单四个格子都可选，没有数量
检查；招式表只有 RIGHT/DOWN 带数量检查。

端口原来的实现是**线性下标 + 环绕**（`battle.rs` 的 `BattlePhase::Menu` /
`MoveSelect`）：0 按 LEFT 会绕到末尾，招式表里 1 按 RIGHT 会走到 2、按 UP/DOWN
直接 ±1 不看列。典型差异（3 个招时）：

- 真机：`1`（TR）按 DOWN 不动（`1^2 = 3 !< 3`）；`2`（BL）按 RIGHT 不动
  （`2^1 = 3 !< 3`）；`0` 按 LEFT 不动。
- 端口旧行为：`1` 按 DOWN → 2；`2` 按 RIGHT → 0（环绕）；`0` 按 LEFT → 2。

另外**空槽永远到不了**：能到达新格子的两个方向（RIGHT/DOWN）都带数量检查，而
LEFT/UP 只会往 0 的方向走，所以「三个招、第四格空」时那个空格**不可达**
（早前笔记里「LEFT 可以把光标停到空格上」是错的：`2` 已经在左列，LEFT 被拒）。
端口因此不需要给空槽画光标，A 也碰不到空格（仍留了一道越界防御，因为端口自己
的换人路径可能与原作的重置点不完全重合）。

## 二、每一步都响 SE_SELECT

原作的每个**被接受**的方向键、以及 A 键，都在 if 体内 `PlaySE(SE_SELECT)`；被
拒的方向键**不响**。端口此前**整个战斗没有任何 SE_SELECT**，这轮补上：

- 行动菜单：方向键被接受时、A 选定时（battle_controller_player.c:225-285）。
- 招式表：方向键被接受时、A 选定时（同文件 447 行与四个方向分支）。
- Safari Zone 用的是**同一个 handler**（battle_controller_safari.c:185-224），
  同样补齐。

## 三、光标跨回合存活，只在换人等三处清零

`gMoveSelectionCursor` 在战斗中**跨回合保留**：原作只在

- 换人上场（`PlayerHandleSwitchInAnim`，battle_controller_player.c:2099-2100，
  两个光标一起清零）、
- 倒下清场（FaintClearSetData，battle_main.c:2379-2380）、
- TRANSFORM（`Cmd_transformdataexecution` 的 RESET_MOVE_SELECTION，
  battle_script_commands.c:7436）

时清零，**打开招式表时不清零**。端口原来在按 FIGHT 时 `move_cursor = 0`，现在
改成保留，并在 `try_switch_with`（换人）与 TRANSFORM 分支补上清零。

顺带：行动菜单的 `self.cursor` 本来就跨回合保留，与真机一致。

## 四、真机探针（像素与行为都对上了）

用 `battle_oaks_lab_rival.ss1` 走完奥克教学战到行动菜单（`rom_battle_scene_lines`
的 39 次 tap），再按方向键并截图（探针脚本 `/tmp/m686-probe.txt`、
`/tmp/m686-probe2.txt`，日志 `f=23848` 起）：

| 输入 | 真机画面 | 说明 |
|---|---|---|
| （无） | 光标在 FIGHT 格：暗色像素 x 129..133，y 124..132 | 上轮量过的位置不变 |
| `RIGHT` | 光标到右列：x **185..189**，y 124..132 | 右列格 = BAG |
| `RIGHT`→`DOWN` | y **140..148**（同 x） | 下排格 = RUN |
| `DOWN` | 打开**队伍页**（POKéMON 大图标 + CANCEL） | FIGHT 按 DOWN 到的是 POKéMON，不是 BAG |
| （RUN 格）`A` | `OAK: No! There's no running away from a TRAINER POKéMON battle!` | 教学战里的逃跑拒绝（`gText_OakNoRunningFromATrainer`）→ 该格确实是 RUN |

也就是说：**位语义、四个格子的动作归属、光标两列的像素（129/185、行 124/140）**
都在真机上验证过了，端口的 `129 + (cursor & 1) * 56`、`124 + (cursor / 2) * 16`
与之一致。

## 五、Safari 菜单的格子与顺序

原作两个菜单**共用同一个窗口** `B_WIN_ACTION_MENU`（battle_bg.c:161，12×4
tile），区别只有字符串：

```
gText_BattleMenu     = "FIGHT{BAG\nPOKéMON{RUN"
gText_SafariZoneMenu = "BALL{BAIT\nROCK{RUN"
```

而 Safari 控制器的分支顺序是 0 = BALL、1 = BAIT（`HandleAction_ThrowBait`）、
2 = ROCK / GO_NEAR（`HandleAction_ThrowRock`）、3 = RUN。端口此前把 Safari 菜单
画成一个 88×66 的四行竖直面板、标签顺序 BALL/ROCK/BAIT/RUN、动作 1=ROCK、
2=BAIT —— 三处都与原作不符。这轮统一成共用窗口 + 原作的 2×2 标签与顺序。

（Safari 菜单的**像素**还没与真机帧比过——仓库里没有 Safari 的存档帧；这轮的
几何依据是「共用窗口模板」这条源码事实，不是量出来的。）

## 六、探针脚本（可复现）

`visual_oracle.rom_battle_scene_lines` 的驱动 + 方向键，跑法与别的探针一致
（cwd 要有 `rom.gba`，`visual_script.txt` 两行 = 脚本、日志）：

```
load /tmp/vo-m686/states/battle_oaks_lab_rival.ss1
wait 30
hold DOWN 32   ; wait 30
hold LEFT 64   ; wait 30
hold DOWN 16   ; wait 90
（39 × "hold A 4 / wait 84"，即 rom_battle_scene_lines）
wait 60
shot /tmp/m686-rom-menu0.png
tap RIGHT ; wait 8 ; shot /tmp/m686-rom-bag.png     # 右列格 = BAG
tap DOWN  ; wait 8 ; shot /tmp/m686-rom-run.png     # 下排格 = RUN
tap A     ; wait 90 ; shot /tmp/m686-rom-bagopen.png  # OAK 的逃跑拒绝 → 该格是 RUN
```

第二个探针把每个格子都用 A 按一遍（`DOWN`→队伍页、`RIGHT`→RUN、`UP`→BAG），
用来定四个格子的动作归属。

## 七、测试

- 新增 `battle::tests::move_list_cursor_follows_the_rom_bit_grid`（3 招与 4 招
  两盘：拒绝/接受、数量检查、列位翻转、SE 次数、光标跨回合保留）。
- 新增 `battle::tests::action_menu_cursor_follows_the_rom_bit_grid`（行动菜单
  的 2×2：DOWN 从 FIGHT 到 POKéMON 而不是 BAG，等等）。
- 新增 `battle::tests::switch_in_clears_the_menu_cursors` 与
  `battle::tests::faint_auto_switch_clears_the_menu_cursors`（两条换人路径都要清）。
- 既有测试的**驱动方式**改成按位走格子：`game.rs` 的 `battle_action_to` /
  `battle_move_to`（读 `st.battle.cursor` / `st.battle.move_cursor` 再决定按哪个
  键），`master_ball_always_catches` 从「DOWN 到 BAG」改成「RIGHT 到 BAG」，
  `safari_rock_and_bait_menu` 按新格子走；`scripts/playthrough_frlg.py` 的
  `fight()` 同样改成按位走（并顺带把「没 PP 就往下挪一格」改成按 `retry`
  走下一个槽位——真机里 DOWN 在多数情况下会被拒）。

驱动侧统一加了两个格子走法（`scripts/frlg.py` 的 `battle_menu_to` /
`battle_move_to`），`battle_action` / `battle_loop` / `use_item_in_battle` /
`content_regression` 的 `fight()` 都换成它们。`battle_move_to` 有一条绕路规则：
**DOWN 被数量检查拒时先走列**（三个招时从右上格 DOWN 会被拒，LEFT 到左下格的
正上方再 DOWN 才到得了）——M686 第一遍 playthrough 就是死在这条上
（`the move list never reached slot 2`）。

## 八、顺手修掉的一个假失败（与本轮无关，但挡着电池）

`content_regression` 的 `bike-shop-flag-branch` 一直红着：`interaction did not
return control`。根因不在 M686 —— 自行车店的少年是
`MOVEMENT_TYPE_WANDER_AROUND`（range 1），随机走开一格后，用例里写死的
「站在 (9,8) 往上讲」就落空了（真机同样如此）。在 M686 之前的树（`dc7faf7`
的 worktree）复现，结论一致：与这轮改动无关。用例改成**读活对象表**里少年的
当前格、站到它下面再对话，3/3 次通过。

电池：`firered-app --lib` **1149 通过**（+4）、5 ignored；`firered-data` **285 通过**；
视觉 oracle **41/41（strict_ok）**；content regression **23/23**；playthrough
**11/11**（553 战、10 次全灭、418 s，含 m10 的道馆）。

## 九、playthrough 卡死牵出的第二条「换人重置」

第二轮 playthrough 卡在道馆前的练级战里：驱动只按 A，而端口里**招式表彻底没反应**。
状态读出来是这样的：

```
phase = moves, move_cursor = 1, 当前出战 JIGGLYPUFF（只会 SING 一个招）
```

光标 1 超出了只有一个招的列表 —— 原因在端口自己的**倒下补位**路径
（`Step::AutoSwitchBackup`）：它把下一只健康的宝可梦换上来的代码**没有清光标**，
而这份光标是上一只（ODDISH，三个招）留下的。原作里任何一次上场都会跑
`PlayerHandleSwitchInAnim`，两个光标都归零 —— 这条路径也是「上场」，所以端口漏了。
本轮补上 `self.cursor = 0; self.move_cursor = 0;`（`battle.rs` 的 AutoSwitchBackup），
并加单测 `faint_auto_switch_clears_the_menu_cursors`。

顺带说明这为什么以前没暴露：改之前按 FIGHT 会把 `move_cursor` 强制归零，越界光标
根本活不到下一回合。这也正是「光标跨回合存活」这条改动必须连同**所有**换人路径
一起改的原因 —— 只补 `try_switch_with` 不够。

## 十、留作后续

- 双打（`double_battle.rs`）的行动菜单**已经是** 2×2 格子（M537 的测试），但
  它同样一条 SE_SELECT 都没响；它的招式表光标与单打是否共用同一套位语义也还没
  对。下一轮把单打/双打两个控制器的音效与光标收在一起。
- 行动菜单的**绘制**上轮已量过；招式表第四格（空槽）在真机里画的是
  `gMoveNames[MOVE_NONE] = "-$$$$$$"`（`$` = 0xFF，即一个「-」）——但
  `battle_moves` 场景（Lv5 CHARMANDER 只有两个招）在 41/41 里 0 px 通过，
  说明真机那两个空格在画面上是**空白**的，端口不复现「-」是对的。
