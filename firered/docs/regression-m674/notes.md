# M674 — 命名屏：光标模型（按键列）与选中按钮的闪烁

命名屏的输入模型此前是端口自创的：方向键把光标在「键盘 4 行 + 按钮 1 行」
之间上下走，按钮那一行没有高亮。原作不是这样：**按钮在右侧的一列**，而且
选中时按钮自己的那圈边框会脉动发白。这一轮把两者都按源码改过来。

## 一、光标模型（`HandleDpadMovement`，src/naming_screen.c:1610-1693）

- 光标是 `(sX, sY)`：**x 走 0..columnCount，`x == columnCount` 就是按钮列**；
  `sPageColumnCounts` 给每页的列数（字母页 8、符号页 6）。x 越界只回绕 x，
  不换行；换行只由 UP/DOWN 负责（键盘 0..3 回绕）。
- 从键位按 RIGHT（或从 x=0 按 LEFT）进按钮列时，y 按 `sKeyRowToButtonRow =
  {0,1,1,2}` 映射：行 0 → PAGE，行 1/2 → DEL，行 3 → OK；并把原行号存进
  `tButtonId`。
- 从按钮列回到键位时按 `sButtonRowToKeyRow = {0,0,3}`；**中间那个（DEL）**
  例外：回到 `tButtonId` 记着的行（所以行 1 的 DEL 出来还在行 1）。
- 按钮列上的 UP/DOWN 在三个按钮间回绕（0↔2），并在走到 0/2 时把
  `tButtonId` 写成 `BUTTON_BACK`/`BUTTON_OK`（原作的怪癖，照抄）。
- A 的作用按 `GetKeyRoleAtCursorPos`：键位上是打字，按钮列上是 PAGE（翻页，
  翻页后 `MainState_WaitPageSwap` 会把 x 夹到新页的列数）/ DEL / OK。
- 光标 sprite 在按钮列上**不可见**（`SpriteCB_Cursor`:1046），所以那三个
  按钮本身要靠下面这个闪烁来指示。

## 二、选中按钮的闪烁（`TryStartButtonFlash` / `Task_UpdateButtonFlash`，:924-1003）

`StartButtonFlash` 从 `tColor = 4` 起步，每 3 帧 ±2（`tColorDelay = 2`），
到 14 后钉在 16 并累计 `tColorDelta`，delta 到 22 后改为每 3 帧 -4 快速落回
0；到 0 时只有 `keepFlashing` 才继续循环。它写的调色板条目是
**按钮自己调色板的第 14 号**（`GetButtonPalOffset`:989：`... + 14`），用的还是
`MultiplyInvertedPaletteRGBComponents`（往白插值）。

关键细节：按钮贴图里**第 14 号和第 15 号条目都是 (57,57,57)**（边框与其余
深色像素同色），只有 14 号会闪。所以资产侧多导出了三张 `*_ring.bin`
（`swap_frame` / `back_button` / `ok_button`，只含第 14 号像素），绘制时按
`flash_shown` 往白插值后盖回去 —— `flash_shown = 0` 时就是原色。

光标停在按钮上时，按键处理器每帧都会 `TryStartButtonFlash(button, TRUE, FALSE)`
（`HandleKeyboardEvent` 每帧都跑），所以闪烁会一直循环；离开按钮时用
`BUTTON_COUNT` 把上一颗按钮的颜色还原。

## 三、真机对照

`save/naming_screen.ss1` 载入后：RIGHT ×8（把光标推到按钮列）→ DOWN ×2（到
OK）→ 连拍 30 帧（`/tmp/pswap/shots/a*.png`，脚本见本节末）。端口侧驱动到
同一状态连拍 40 帧：**OK 按钮整块（184..223, 128..151）与真机逐帧最小差
0 px**，闪烁的亮度序列两边一致（255 → 206 → 156 → 82 → … → 206 → 255）。

真机探针（`tools/mgba/visual.lua` 的 tap/wait/shot）：

```
load …/states/naming_screen.ss1
wait 30
tap right ; wait 12       (×8)
tap down  ; wait 12       (×2)
wait 40
shot …/a00.png ; wait 1   (×30)
```

## 四、测试

`the_naming_cursor_uses_the_button_column`（新增）覆盖按钮列映射、
`tButtonId` 的中间按钮回退、以及闪烁的 4→6→6→8… 台阶；原有的命名测试改成
直接摆光标（不再依赖旧的上下走行模型），整包 1141 通过。全量 oracle 41 场景
无变化（命名屏仍是 19 px 的箭头相位差）。
