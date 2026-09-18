# M676 — 命名屏翻页动画（两层键盘对滑 + 标签滑出滑入）

按 PAGE 时原作不是瞬切：两块键盘 BG 沿垂直方向正弦对滑 32 帧，标签同时滑出
换字再滑回来，最后才真正换页。端口此前是一次性换页。

## 一、两层键盘（`StartPageSwapAnim`，src/naming_screen.c:854-895）

`MainState_FadeIn` 把**大写页**装进 BG1、**小写页**装进 BG2（都很早），
`DrawKeyboardPageOnDeck` 每次换页后再把新页装到「身后」的那一层 —— 所以不变量
是：

- 前台层 = 当前页，后台层 = **下一页**；
- 换页时后台层滑进来当前台，换完之后原本的前台层成为后台，装再下一页。

动画本身：

```c
task->tFrameCount += 4;                                   // t: 0 → 128，每帧 +4
*vOffsets[bgToReveal] = Sin(tFrameCount, 40);             // 进来的那层
*vOffsets[bgToHide]   = Sin((tFrameCount + 128) & 0xFF, 40);  // 出去的那层
if (tFrameCount >= 64)  SWAP(bg1Priority, bg2Priority);   // 半程交换前后关系
if (tFrameCount >= 128) SWAP(bgToReveal, bgToHide);       // 结束
```

`Sin(index, amplitude) = (amplitude * gSineTable[index]) >> 8`（src/trig.c:514）
—— C 的右移向下取整，所以两半在 45° 处相差 1 px（上 28 / 下 29），端口直接
复用 `battle::sin_scaled`。

`BGnVOFS` 的语义是「屏幕第 y 行显示图上第 y + v 行」，于是整块（图上行
75..151）会被滑到 `75 - v .. 151 - v`：**目的地要按滑动后的范围取**，不是
静止时的带子矩形（真机帧里新页的行确实出现在带子上方）。同理，压在带子上面
的还有别的东西 —— 见下。

## 二、标签（`PageSwapSprite_SlideOff/SlideOn`，:1293-1321）

`StartPageSwapButtonAnim` 把标签 sprite 的 state 置成 2（SlideOff）：

- 每帧 `y2++`，`y2 > 7` 时跳到 `-4`、`invisible = TRUE`，并用
  `SetPageSwapButtonGfx(sPage + 1)` 换成**再下一页**的贴图；
- 下一帧起 SlideOn：`invisible = FALSE`、`y2++` 回到 0。

真机实测（`naming_screen.ss1` → RIGHT×8 到 PAGE → A，每 2 帧截一帧）：
`y2` 序列 `0,1,2,3,4,5,6,7`（第 8 帧直接跳到 -4，8 不出现）`,-4,-3,-2,-1,0`。
端口照抄；标签的贴图是三张（`swap_text`=lower / `_others`=symbols /
`_upper`=upper，本轮补导），按钮填充色随后页页调色板一起换。

## 三、层级（这一轮才发现的部分）

真机帧里，滑上来的键盘带子会**盖住**玩家头像、标题框和输入行。原因是它们的
层叠关系：

| 元素 | 层 | 相对键盘的位置 |
|---|---|---|
| 背景（BG3）+ 标题框 + 输入的字 | BG3 | 在键盘后面 |
| 玩家头像 | OBJ `oam.priority = 3`（:1407） | 在键盘后面 |
| 输入箭头 / 下划线 | OBJ `oam.priority = 3`（:1362-1367） | 在键盘后面 |
| 键盘两层 | BG1 / BG2（priority 1 / 2） | —— |
| 光标 | OBJ priority 1 | 在键盘前面 |
| 翻页框 / 标签 | OBJ priority 0 / 1 | 在最前面 |

所以端口把原来「先按 8/16 混合铺一遍键盘层、再在后面画头像与输入行」的顺序改
成：背景 → 头像 → 标题与输入行 → 键盘两层（不透明、可带滑动偏移）→ 控制条与
右侧按钮 → 光标。原先那次 `blend_screen` 预处理本来就被不透明贴图完全覆盖，
顺带删掉（翻页时它会从没被覆盖的行里漏出来）。

键盘带子的不透明范围是 **x = 17..188**（不是 183）：最后五列平时压在翻页框
下面，只有滑动时才露出来。

## 四、真机对照

端口驱动到同一状态（RIGHT×8 → DOWN×2… 回到 PAGE → A），连拍 40 帧；真机
tap A 后每 2 帧截一帧（40 张）。逐帧取最优对齐：

| 端口帧 | 真机帧 | 差 |
|---|---|---|
| s08 / s10 / s12 | p04 / p05 / p06 | **0 px** |
| s14 … s24 | p07 … p12 | **0 px** |
| s26 / s28 / s30 | p13 / p14 / p15 | 4 / 35 / 35 px（尾部是按钮闪烁的相位）|

对比窗口是全屏去掉玩家头像（它自带原地行走动画，相位与换页无关）。整段动画
逐帧 0 px，末态与真机静止帧也一致。

## 五、测试

- `the_naming_page_swap_slides_the_layers`：`tFrameCount` 每帧 +4、标签
  `y2` 的完整序列、换页发生在 128 帧之后、光标被夹进新页的列数、输入恢复。
- `the_naming_page_swap_trades_the_layer_priorities`：64 帧前后
  `priorities_swapped` 翻转。
- 两个按 PAGE 的旧测试补上等动画的 40 帧空转。整包 1144 通过。
