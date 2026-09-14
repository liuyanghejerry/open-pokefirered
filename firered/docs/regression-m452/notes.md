# M452 — 野外 POKéMON 页的动作窗（DisplaySelectionWindow）+ 第 11 个 oracle 场景

M438–M448 把野外 POKéMON 页（`field_party` 场景）做完之后，页面上按 A 的那一步一直是
引擎自造的粗面板（"SWITCH/ITEM/CANCEL" 三行画在右下角）。本轮按 `src/party_menu.c`
把它换成原作的两块窗口，并给电池加了第 11 个场景 `field_party_menu` 逐像素钉住它。

## 原作依据

- **列表**（`SetPartyMonFieldSelectionActions`，party_menu.c:2963）：野外页选一只 →
  **SUMMARY** → 该宝可梦的**秘传/野外招式**（按*招式槽*顺序，取自 `sFieldMoves`；
  野外招式行印在另一档墨色 `sFontColorTable[4]`）→ 队伍有第二只时 **SWITCH** →
  持有邮件时 **MAIL** 否则 **ITEM** → **CANCEL**；
- **窗口**（`DisplaySelectionWindow`，party_menu.c:2531）：BG2 上 `(19, 19 - 2n)`
  `10 x 2n` 瓦片，行距 16，▶ 在窗口的 (2, 0)、文字在 (10, 2)，标准窗框但用 0x4F/13
  调色板；
- **消息**：同一次调用把页面的消息窗换成 `sDoWhatWithMonMsgWindowTemplate`（(1,17)
  16x2）并印 `PARTY_MSG_DO_WHAT_WITH_MON` = "Do what with this {PKMN}?"——`{PKMN}` 是
  字库里的 **PK+MN 连字**（charmap.txt:51：`PK = 53`、`MN = 54`）。

## 做了什么

- **第 11 个场景**：`rom_field_party_menu_scene_lines` = field_party 的驱动 + 一次 A；
  Rust 侧同样在页面按 A 后取帧。
- **窗口渲染**（`party_menu.rs::draw_action_window`）：外框按 ROM 帧逐像素量出来的五层
  ——1px 深色描边 `(41,49,49)`、上/左高光 `(140,140,206)` 与下/右阴影 `(74,74,107)`、
  2px 深色 `(115,107,132)`、1px 浅色 `(222,214,222)`、白底；▶ 在窗口 (1,4)、文字在
  (8,2)，行距 16，用菜单墨 `(99,99,99)` + 阴影 `(214,214,206)`；动作窗出现时页面
  消息窗换成 16 瓦片宽的那块（同样 6/5 的窗框外扩）。
- **列表与输入**（`battle.rs::field_party_actions` + `MenuState::MonMenu`）：按上面的
  原作顺序拼行，A 分派（SWITCH 走既有的抓取/换位、ITEM/MAIL 走既有的取放道具、
  CANCEL 关窗），SUMMARY 与野外招式两行**暂为占位**（摘要页与野外招式流程还没建，
  记档）。
- **{PKMN} 连字**（`font::LatinFont::expand_codes`）：文本渲染把 "PKMN" 展开成字库的
  0x53/0x54 两个连字字形——这是 ROM 给 `{PKMN}` 的印法，`draw_text_shadow_ls` 现在
  都这么画（宽度 8+8 < 四个字母的 24，正好把消息塞进 16 瓦片的窗）。

## 验证

第 11 个场景 `field_party_menu`：**89px（0.23%）pass**——按区域拆是：动作窗自身约
**11px**（只剩四角的零头）、消息窗 4px、两窗之外 74px（= 页面本身在 `field_party`
里的 114px 残留的一部分）。窗口的每一层边框、▶ 的位置、行距、文字起点都是先在 ROM
帧上量出来的（`screens/rom_action_window.png` 对照 `/tmp` 抓拍）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 722 全绿（app 559 + data 163，另 4 ignored；新增
  `field_party_actions_follow_the_rom_list`、`pkmn_expands_to_its_ligature`） |
| visual oracle **十一**场景 | 0/0/0/0/0/4/0/0/0/114/**89px** 全部 pass；校准 3/3 |
| 内容回归 / playthrough | 11/11 / m01–m05 |

证据 `docs/regression-m452/`（notes + 对照帧 + 三份 report）。

## 已知余量

- **SUMMARY** 行与**野外招式**行只有渲染、没有动作（摘要页与野外招式流程未建）；
- **MAIL** 行暂走 ITEM 的取放流程（读信页未建）；
- 野外招式行用的是菜单墨，原作那档蓝色（`sFontColorTable[4]`）没取（场景里没有
  野外招式，无从对帧）；场景里也没有第二只宝可梦，**SWITCH 行**的渲染未在 ROM 上核过
  （列表内容由单测覆盖）；
- `{PKMN}` 连字只接在 `draw_text_shadow_ls` 这条渲染路径上，`draw_text`/小字库那几条
  仍按字母拼。

## 下一刀

补 SUMMARY 摘要页（或选中槽的调色板动画），或给双打补 oracle 场景。
