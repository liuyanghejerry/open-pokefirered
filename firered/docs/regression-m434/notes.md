# M434 — 双打界面·第七刀：行动菜单窗口

双打的行动菜单（FIGHT / SWITCH）此前是左上角的黑底文字；本轮换成原作的
**B_WIN_ACTION_MENU 窗口**——与单打同一块窗口。

## 做了什么

- 双打 `draw` 的 `DPhase::Choose` + `action_list` 分支改为
  `crate::battle::draw_battle_menu_window(fb)`（单打同一函数）+ 窗口墨色
  （`MENU_INK` / `MENU_INK_SHADOW`，即 `sTextOnWindowsInfo_Normal[B_WIN_ACTION_MENU]`
  的 fg 13 / bg 14 / shadow 15）+ `draw_menu_cursor`，坐标与单打逐字同款：
  第一列 x 136、第二列 x 192，墨色行 y 122，▶ x 129；
- 位置同源：ROM 里单打/双打共用一张 `sStandardBattleWindowTemplates
  [B_WIN_ACTION_MENU]`（src/battle_bg.c:161，bg0、tilemapLeft 17、tilemapTop 35、
  12×4、palette 5），所以屏幕矩形就是单打标定过的 `MENU_RECT` (120,112,120,48)；
- **模型差异**：本引擎的行动集只有 FIGHT / SWITCH 两项（ROM 是 FIGHT/BAG/POKéMON/RUN
  四项，换人在 ROM 里走 POKéMON 子菜单），因此只用窗口第一行的两个槽位；
  第二行（ROM 的 POKéMON / RUN）空着。不改交互逻辑，只记录差异。

## 验证

- 更新 `message_box_uses_the_rom_frame`（M433）：菜单打开时窗口压住消息框的右端，
  测试先把相位收到 `DPhase::Resolve` 再画（单打 chrome 测试同款做法）；
- 新增 `action_menu_window_covers_the_message_boxes_right_end`：窗口左缘的深色描边
  (41,49,49)、内部白场 (255,255,255)、y=115 行窗口底下**不再有**消息框的金边、
  ▶ 首行 2px 起笔、FIGHT 与 SWITCH 的墨色字形计数——全部对着单打同一块窗口的标定值。

| 电池 | 结果 |
|---|---|
| `cargo test` | 694 全绿（app 539 + data 155） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 菜单窗口从 `Choose` 相位的第一帧就在屏上，也就是说四个框入场滑入的 43 帧里
  窗口已经压着消息框；原作是"送出→消息→（延迟）开菜单"。本引擎双打尚无
  "要怎么做？"提示消息，这一条留到补提示消息时一起对齐；
- 双打的招式列表、换人（bench）、目标选择仍是黑底占位文字（下一刀）。

## 下一刀

双打招式列表：把单打 `BattlePhase::MoveSelect` 的一段（招式窗 + PP/TYPE 窗，
battle.rs 约 7772 行起）抽成 `pub(crate)` 共用函数，双打按同一窗口布局画；
随后是换人/目标选择界面，做完即可退掉整套占位文字。
