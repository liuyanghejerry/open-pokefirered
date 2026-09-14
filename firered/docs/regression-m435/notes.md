# M435 — 双打界面·第八刀：招式列表（单打/双打共用）

双打按 FIGHT 之后的招式列表此前也是黑底占位文字；本轮把单打 `BattlePhase::MoveSelect`
的整段绘制抽成共用函数，双打直接用同一套窗口。

## 做了什么

- `battle.rs`：把单打的招式列表段抽成 `pub(crate) fn draw_move_list(fb, moves,
  move_info, cursor)`（招式窗 `draw_battle_list_window(0,113,158,158)` + PP/TYPE 窗
  `draw_field_window(161,113,238,158)` + 两窗之间的四像素深色缝 + 名字/PP 条/▶ +
  PP 窗口三段文字），单打 `draw` 改为一句调用（**逐字搬移，不改像素**——battle_moves
  场景仍是 4px，没有回归）；
- `double_battle.rs`：`DPhase::Choose` 的招式列表分支改调 `draw_move_list`，数据来自
  **当前行动槽自己**的 `player[slot].mon.moves`；
- 新增 `DoubleBattle::move_info: [Vec<(u8, String)>; 2]`：每个行动槽的"最大 PP + 属性名"
  缓存（`Mon` 只带当前 PP，和单打的 `player_move_info` 同因），`new_trainer` 建好、
  `resolve_turn` 结尾刷新——换人、TRANSFORM、濒死补位都发生在这一个函数里，刷新点一处
  即覆盖全部招式集变化。

## 验证

- 新增 `move_list_opens_the_rom_windows`（双打，tests325）：菜单上按 A 选 FIGHT 后，
  列表窗白场盖住消息框中段、▶ 在第一行 (9,124) 起笔、SCRATCH 与 EARTHQUAKE 在
  ROM 的两列 (x 16 / 88) 出字形、右侧 PP 窗有自己的两种墨色；
- `manual_switch_consumes_turn_and_writes_back` 追加断言：换人结算后 `move_info[0]`
  已刷新成替补 PIKACHU 的 THUNDER_SHOCK（顺带把该测试里写错的招式名
  `THUNDERSHOCK` 改成数据表里的 `THUNDER_SHOCK`）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 695 全绿（app 540 + data 155） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3，抽取无像素回归） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 双打的换人（bench）列表与目标选择仍是黑底占位文字；`DPhase::Resolve` 也还在用
  `line(...)` 往消息框上画黑字（覆盖 message box 的第二行）——下一刀收拾消息框/翻页；
- 双打仍没有 ROM 的"要怎么做？"提示消息，菜单从 Choose 第一帧就在屏上（M434 记录）。

## 下一刀

双打消息框：Choose 期间显示 `{mon}要怎么做？` 提示（原作的 `gText_WhatWillPkmnDo`
= "What will\n{名} do?"，battle_message.c:1278），Resolve 期间按页把消息画进消息框
（退掉 `line(...)` 黑字），顺带对齐菜单出现时序。
