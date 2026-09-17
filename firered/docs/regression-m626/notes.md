# M626 — YES/NO 框：按原作源码 + 真机帧定案，并接上全局第一个 YES/NO

M626 把「是/否」框从端口的近似画法换成原作 `CreateYesNoMenu` 的语义，并借
本章程问句（Lab 里选御三家那颗球）拿到第一张真机 YES/NO 帧。
`yesnobox x,y` 的两个参数在原作里**被忽略**（`ScrCmd_yesnobox` →
`ScriptMenu_YesNo` → `DisplayYesNoMenuDefaultYes` 固定用同一个窗口模板），
所以端口只有一种框。

## 一、原作侧的事实（源码 + 真机帧）

`DisplayYesNoMenuDefaultYes`（new_menu_helpers.c:648）：

```
CreateYesNoMenu(&sYesNo_WindowTemplate, FONT_NORMAL, 0, 2,
                STD_WINDOW_BASE_TILE_NUM, STD_WINDOW_PALETTE_NUM, 0)
```

- `sYesNo_WindowTemplate`（new_menu_helpers.c:48）：bg 0，(21, 9) 6x4 →
  **框内容 48x32 @ (168,72)**；`paletteNum = DLG_WINDOW_PALETTE_NUM`。
- 边框 `DrawStdFrameWithCustomTileAndPalette` 用 `STD_WINDOW_BASE_TILE_NUM`
  = 0x214 的 9 张瓦片（`gUserFrames[optionsWindowFrameType]`，新档
  `optionsWindowFrameType = 0`，src/new_game.c:63）——即**玩家自选框 0 号**，
  与 START 菜单/道具菜单同一个框，不是对话框那张 `menu_message`。
- 文字笔位 `GetMenuCursorDimensionByFont(FONT_NORMAL, 0) + left` =
  **8 + 0 = 8**（`gMenuCursorDimensions[FONT_NORMAL] = {8, 14}`，
  new_menu_helpers.c:143）；y = `top` = 2；行距 = `maxLetterHeight +
  lineSpacing` = 14 + 0 = **14**。
- 光标 `Menu_InitCursor(..., left = 0, top = 2, 14, 2, initialCursorPos)`：
  `gText_SelectorArrow2`（"▶"）画在窗口 (0, 2) 起、**每行 14 px**
  （dodrio_berry_picking.c:4685/4708 同款：y = 2 与 16）。
- 文字配色取窗口调色板（= 框 0 的调色板）索引 2/1/3 = 深灰 (99,99,99) /
  白 / 影 (214,214,206)。

真机帧（`starter_yesno` savestate，240x160）逐像素量出来：

| 量 | 真机 | 端口 |
|---|---|---|
| 框外沿 | x 161..222，y 65..110（62x46） | `draw_user_window` 的 x0=cx-7、x1=cx+cw+6 同 |
| 白底（frame field） | x 166..217，y 70..105（52x36） | 内容矩形外扩 2 px，同 |
| 框环颜色 | O(41,49,49) / H(140,140,206) / D(115,107,132) / S(74,74,107) / L(222,214,222) | 与 `draw_user_window` 常量逐个相同 |
| "YES"/"NO" 墨迹 | 左起 x = **176**（= 168 + 8），两行行首 y = 76 / 91 | 笔位 (168+8, 72+2)，行距 14 |
| 光标 ▶ | 左起 x = **169**（= 168 + 打印机的 1px 左留白），5x9 三角，行宽 1-2-3-4-5-4-3-2-1，影在斜边 (+1,+1) | 与 START 菜单同一个 `"▶"` 字形 |

端口沿用字段菜单既有的 `"▶"` 字形画法（`draw_bag_option_window` 同款：
文字 `x + 8`、光标 `x`、行距那一项不同——道具菜单 16，这里 14）。

## 二、端口这一轮的改动

- `draw_yes_no_window` 重写：框 = `draw_user_window(168, 72, 48, 32)`，
  文字笔位 `wx + 8`（原来 ±2 px 偏右），光标改成打印机的 `"▶"` 字形
  （原来是手搓的 1-2-3-4-5 三角），两行固定 14 px。
- **全局第一个 YES/NO 接上原作流程**（`PalletTown_ProfessorOaksLab` 的三颗球，
  scripts.inc:1085-1140）：
  - 按 A → `showmonpic 御三家, 10, 3`（M577 的立绘框）+ 两页问句 +
    `MSGBOX_YESNO`，光标默认 YES。**答 YES 之前不给怪**。
  - NO → `EventScript_DeclinedStarter`：立绘框收起，球留在原处。
  - YES → `EventScript_ChoseStarter`：立绘收框、`givemon`、Oak 的
    "energetic" 句、`MUS_OBTAIN_KEY_ITEM` 铃（新加常量 318）、
    然后是 `Text_GiveNicknameToThisMon` 的**第二个 YES/NO**：
    YES 开命名键盘（`ChangePokemonNickname`，party 槽 0，预填种族名），
    NO 直接进 `RivalPicksStarter`（对手的对应属性御三家 + 那两句）。
- 单测：`oak_lab_starter_choice` 改成走 YES/NO 全流程；
  新增 `oak_lab_starter_declined_and_nicknamed`（NO 不收怪、再来 YES 开键盘）。

## 三、回归

- `cargo test -p firered-app`：**1109 通过 / 0 失败 / 5 忽略**。
- oracle 新增第 28 个场景 `starter_yesno`（ROM savestate 取自 setup 驱动里
  CHARMANDER 球的确认帧，`STARTER_YESNO_ITER = 7`；端口按 frlg m02 的同一条链
  （下楼、出门、Oak 拦截、走进 Lab）走到同一格 (10,5) 朝上按 A，停在问句自己的
  YES/NO 行）。
- 全电池（`--strict`）：**28 场景 26 pass**，与基线相同的两个 `needs_review`
  （`battle_move_anim` 223 px、`battle_move_anim_growl` 371 px），其余全 0 px。
- `content_regression.py`：**23/23 通过**。
- `playthrough_frlg.py`：**11/11 里程碑通过**（553 场战斗、10 次白屏重规划，
  497 s）——`m02_starter` 按新流程改成"YES 选怪 → NO 不起昵称"。

真机帧对比（240x160，`/tmp/vo-yn5`）：

| 迭代 | 整屏差异 | 说明 |
|---|---|---|
| 第一次跑通 | 3431 px (8.9%) | 立绘框是端口的近似面板；`{P}` 没被替换成名字；对白是灰字 |
| 立绘框改 `draw_user_window` + 名字替换 | 1107 px (2.9%) | 立绘框 0 px；剩对白配色 810 px + 两侧精灵 297 px |
| 对白改 `textcolor NPC_TEXT_COLOR_MALE` + Oak 转右 | **128 px (0.33%) → pass** | 见下表 |

按块拆解（最终）：

| 块 | 差异 | 说明 |
|---|---|---|
| YES/NO 框 (161,65)-(223,111) | **0 px** | 框环、白底、笔画、光标位置逐像素相同 |
| 立绘框 (72,16)-(160,112) | **0 px** | 按 `CreateWindowFromRect(x, y, 8, 8)` + `SetStdWindowBorderStyle` 画成 8x8 格的标准框窗口，Charmander 贴图同框 |
| 对白文字 | **0 px** | 蓝字（NPC_TEXT_COLOR_MALE）与真机一致 |
| 两只精灵 | 108 px | **对手的朝向**：真机里 `Movement_RivalReact` 让他朝着上，端口这条入场剧情还没接（下节） |
| 底边小条 | 20 px | 消息框下沿露出的玩家精灵头，纵向 2 px 差 |

## 四、下一轮

- **Lab 入场剧情**（`PalletTown_ProfessorOaksLab_ChooseStarterScene`，
  scripts.inc:196-230）：Oak 走进来 → 玩家走进来 → 对手 `WalkInPlaceFasterUp`
  → "fed up with waiting" → "OAK: three mons, choose one" → 对手 react →
  "No fair! What about me?" → Oak "Be patient"。端口现在从 Pallet 的拦截直接
  跳到 Lab 自由行动，这四段对白与走位都还没有——`starter_yesno` 里那 108 px
  的对手朝向就是这处缺口的可见面。
- 地图名横幅（`DrawMapNamePopup`）的位置/框/字体/停留帧。
- 命名屏残余：键盘光标形状、右侧框闪烁态、顶部条 531 px。

