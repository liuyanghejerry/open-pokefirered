# M762 — `multichoicegrid`：常磐市学校那块黑板，以及格子菜单这条机制

上一轮补 `fadescreen` 时顺手量了一下"前期 scope 里还剩哪些脚本不可跑"，只剩三条，其中
两条是前期最早的场景：

| 脚本 | 卡在哪 |
|---|---|
| `PalletTown_PlayersHouse_2F_EventScript_PC` | `special AnimatePcTurnOn` |
| `ViridianCity_School_EventScript_Blackboard` | `command multichoicegrid` |
| `CeruleanCity_House5_EventScript_BerryCrushRankings` | `special ShowBerryCrushRankings` |

这一轮做中间那条：**格子菜单**（`multichoicegrid`）——它是一种 UI 机制，原作里只有学校
黑板用，但它是"三列两行 + 光标夹边"这套交互的唯一入口。

## 一、原作怎么排的

`ScrCmd_multichoicegrid`（src/scrcmd.c:1475-1490）= `left, top, multichoiceId, per_row,
ignoreB` 五个字节 → `ScriptMenu_MultichoiceGrid`（src/script_menu.c:915-942）：

* 窗口 = `(left, top, width * columnCount, rowCount * 2)`，其中
  `width = GetMenuWidthFromList(list, count) + 1`（最宽那项的瓦片数 + 1）、
  `rowCount = count / columnCount`；
* 项按 `(i % cols) * width * 8` / `(i / cols) * 16` 摆（`MultichoiceGrid_PrintItems`，
  src/menu.c:580-593），光标在同一格上偏 `+1`；
* 输入走 `Menu_ProcessInputGridLayout`（src/menu.c:753-791）→
  `MultichoiceGrid_MoveCursorIfValid`（:688-704）：左右只在行内动、上下只在列内动，
  到边就**夹住**（竖直列表那套是会绕圈的，格子不会）；B 仍是 `SCR_MENU_CANCEL`(127)
  除非 ignore-B。

黑板自己的脚本（`ViridianCity_School_EventScript_Blackboard`）是
`lockall` → `msgbox 总述` → `message "读哪一条"` + `waitmessage` →
`multichoicegrid 7, 1, MULTICHOICE_TRAINER_SCHOOL_WHITEBOARD, 3, FALSE` →
`switch VAR_RESULT` 六路（SLP/PSN/PAR/BRN/FRZ/EXIT，第六路与 127 都收场），每条讲完
`goto` 回选题。`MULTICHOICE_TRAINER_SCHOOL_WHITEBOARD` 的六项资产里就有
（`assets/multichoice.json`：`["SLP","PSN","PAR","BRN","FRZ","EXIT"]`）。

## 二、端口这一轮改的

* `MultichoiceMenu` 多了 `per_row`（0 = 原来的竖直列表），`new_grid` 建格子版；
  `window()` 按上面的公式给格子算窗口，`draw()` 走格子的摆法与格内光标（标签那半抽成
  `draw_label`，列表与格子共用——原作也是两个打印函数共用同一套字形规则）；
* `cell_width()` = 最宽项瓦片数 + 1（`GetMenuWidthFromList` 的对应物）× 8px；
* `ScriptMultichoice::new_grid` + `update` 里的格子键位（`move_grid`，夹边）；
* 执行器新增 `multichoicegrid` 分支（与 `multichoice` 只差一个 `per_row` 参数）；
* 抽取器 `SUPPORTED` 加上 `multichoicegrid` → 黑板从 `runnable=false` 变 `true`
  （触发器表 471 → **472** 条可跑）。黑板是 bg 事件，走的是那条通用分支
  （`if self.start_script(&script, None)`），所以**不用改任何派发代码**。

## 三、测试

新增 `the_school_blackboard_is_a_grid_menu`：从站位按 A 起，走完整条真脚本——
总述框 → "读哪一条" → 格子起来（断言六项、光标在 SLP、窗口 `(56, 8, 96, 32)`）；
右/下/右各走一格并在右边界夹住；选 SLP 读出 "asleep" 那段；脚本自己回到选题；
B 取消 → `VAR_RESULT` = 127 → 收场。

## 四、电池

- `cargo test -p firered-app --lib`：**1209 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行不变（early-game 34 maps / 6 hand-written、applymovement 1977 sites 0 missing、
  story_text 191 行 0 问题）。

## 五、下一步

前期 scope 里还剩两条（都在同一条量出来的表上）：

1. `special AnimatePcTurnOn`（`PalletTown_PlayersHouse_2F_EventScript_PC`）——玩家房间
   那台 PC 的开机动画；
2. `special ShowBerryCrushRankings`（华蓝市民居的 Berry Crush 记录屏）。

再往后：`cleartrainerflag`（联盟殿堂那条 OnFrame）、`Route20` 碎岩、交互分支剩余手写体、
音频中间档、Elite Four / Champion mugshot。
