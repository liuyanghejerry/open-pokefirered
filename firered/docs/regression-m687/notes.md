# M687 — 双打的两个菜单跟上 M686（SE_SELECT + 招式表棋盘光标）

M686 把**单打**的行动菜单与招式表对齐了原作（两位棋盘光标 + 每一步 SE_SELECT +
换人清零）。双打跑的是**同一个控制器**（每个出战者一份
`gActionSelectionCursor` / `gMoveSelectionCursor`），所以这一轮把双打补上。

## 一、行动菜单：只差音效

双打的行动菜单**本来就是** 2×2 格子（M537 的测试：
`the_action_cursor_walks_the_two_by_two_grid`），但和单打一样一条 SE_SELECT 都没响。
补上：每个**被接受**的方向键、以及 A，各推一条 `SE_SELECT`
（`HandleInputChooseAction`，battle_controller_player.c:225-285）。

## 二、招式表：原来是线性下标，画出来却是格子

双打的招式表光标走的是**线性**下标：

```rust
if input.is_just_pressed(GbButton::Up) && self.cursor > 0 { self.cursor -= 1; }
if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < moves.len() { self.cursor += 1; }
```

而它**画**的是共用的 `draw_move_list`（格子：`col = i % 2, row = i / 2`）。也就是说
按一下 UP 光标在下标上 -1，画面上却从右列走到左列再换行 —— 和单打 M686 修掉的是
同一个毛病。现在两个方向都按位翻转，带数量检查、不环绕：

| 键 | 条件 |
|---|---|
| LEFT | `cursor & 1`（在右列）→ `-= 1` |
| RIGHT | `!(cursor & 1)` **且** `cursor + 1 < 数量` → `+= 1` |
| UP | `cursor & 2`（在下排）→ `-= 2` |
| DOWN | `!(cursor & 2)` **且** `cursor + 2 < 数量` → `+= 2` |

招式表的方向键、A、B 也都补了 `SE_SELECT`（`HandleInputChooseMove` 511-564、
447、505）。

## 三、测试

- 新增 `double_battle::tests537::the_move_list_cursor_walks_the_two_by_two_grid`
  （4 招：拒绝/接受、列位与行位翻转、4 次音效、B 撤回音效）。
- 新增 `double_battle::tests537::the_move_list_cursor_respects_the_move_count`
  （3 招：`1` 按 DOWN、`2` 按 RIGHT 都被数量检查拒）。
- 既有 `the_action_cursor_walks_the_two_by_two_grid` 补了音效断言
  （4 次接受各一条，图 FIGHT 位按 UP 被拒时不响）。

电池：`firered-app --lib` **1151 通过**（+2）、5 ignored；视觉 oracle 41/41
（strict）；playthrough 11/11（含 Route 3 的伙伴双打）。

## 四、留作后续

- **每个出战者一份光标**：原作是 `gActionSelectionCursor[MAX_BATTLERS_COUNT]`，
  第一只选完轮到第二只时，第二只用的是**它自己**上次的位置；端口只有一个共享的
  `cursor`，`after_action` 里无条件 `= 0`。要改就得把 `cursor` 拆成
  `[usize; 2]`（并让 bag/party 页的返回也按槽位走），属于数据模型级的改动，
  单独一轮做。
- 行动菜单的 **B**：原作在双打里只有「右侧出战者取消搭档指令」这一条
  （`B_ACTION_CANCEL_PARTNER`，battle_controller_player.c:286-305，选中时播
  SE_SELECT），端口还没有这条路径。
