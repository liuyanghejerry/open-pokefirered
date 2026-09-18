# M730 — 训练家战开场的第二个本体：`ANGLED_WIPES`（七道斜切）

M729 做完了 `TRANSITION_TYPE_NORMAL` 行的**第一列**（球扫 + 五条横带抹黑），
这一列只在"敌人的等级低于玩家"时走。早期最常见的情况其实反过来：拿着 L5 御三家
去打 L6 的捕虫少年、L9 的短裤小子时取的是**第二列** `ANGLED_WIPES` —— 那个位置
此前一直只播灰闪（M728 的缺口）。这一轮把它补上，早期训练家战的开场就齐了。

## 一、原作是什么

`src/battle_transition.c:2639-2745`，`Task_AngledWipes` 的五状态机：

```
AngledWipes_Init      winIn = WININ_WIN0_ALL; winOut = 0; win0V = 160
                      每行 buffers[0][i] = WIN_RANGE(0, DISPLAY_WIDTH)（整行可见）
                      （返回 TRUE，所以第一帧继续往下走）
AngledWipes_SetWipeData  InitBlackWipe(MoveData[wipeId] 的 (起点, 终点), 1, 1)
                         tDir = MoveData[wipeId][4]
AngledWipes_DoWipe    最多 16 步/帧：取当前行的 (left, right)，
                        dir == 0（往下扫）: left = max(left, 光标 x)，并夹到 left ≤ right
                        dir == 1（往上扫）: right = min(right, 光标 x)，并夹到 right ≥ left
                      写回；再让光标走一步；扫完转 TryEnd
AngledWipes_TryEnd    ++wipeId < 7 ? 下一道（tDelay = EndDelays[wipeId-1]，全是 1）
                                   : FadeScreenBlack + 销毁
AngledWipes_StartNext 等 tDelay 减到 0，回到 SetWipeData
```

`VBlankCB_AngledWipes` 那条链（`DmaCopy16` + 逐行 DMA `REG_WIN0H`）和黑幕那一段
一模一样，**但窗口的含义相反**：这里是 `winIn = WIN0 全开 / winOut = 0` ——
窗口里显示、窗口外是背景色，所以每行窗口被"切"掉的部分就是黑。

七道斜切的线（起点 → 终点）与方向（`sAngledWipes_MoveData`，`:441-451`）：

```
0: ( 56, 0) → (  0, 160)  dir 0      4: (144, 160) → (184,   0)  dir 1
1: (104,160) → (240,  88)  dir 1      5: ( 56,   0) → (168, 160)  dir 0
2: (240, 72) → ( 56,   0)  dir 1      6: (168, 160) → ( 48,   0)  dir 1
3: (  0, 32) → (144, 160)  dir 0
```

每道线约 160–240 步、每帧 16 步，加上道与道之间 `EndDelays` 的 1 帧停顿 ——
整段 **76 帧**（`ANGLED_WIPE_FRAMES`，数据测试量出来的）。

## 二、这一轮做了什么

- `crates/firered-data/src/battle_transition.rs`：
  - 把 `InitBlackWipe` / `UpdateBlackWipe`（光标沿直线按比例步进、两个轴上"精确
    落点"的那套）抽成 `BlackWipeCursor`，黑幕与斜切共用；
  - `window_span(value)`：`WIN_RANGE` → 像素区间 `[x1, x2)` 的解码，黑幕与斜切
    共用（GBATEK 的 `X2` 为右边界+1、`X1 > X2` 修补成 240、全零不显示）；
  - `AngledWipesState`：上面的五状态机逐字对齐，`visible(y)` 给出每行还看得见的
    区间，`wipe()` / `phase()` 供调试面用。
- `crates/firered-app/src/game.rs`：`TrainerIntro` 多一个 `angled`（按选段建）；
  tick 里本体没走完就不交棒；绘制侧 `angled_wipes` 把每行窗口**以外**的像素涂黑
  （和 `slice_transition` / `clockwise_wipe` / `pokeballs_trail` 同为后处理）。
- 调试协议：`tintro` 跑斜切时带 `wipe`（第几道 + 状态）。
- M728 那条"灰闪 + 交棒"的测试改用山洞地图（CAVE 行的 `SHUFFLE` 仍是缺口），
  不再顺带覆盖 NORMAL 行的本体；NORMAL 两列各有自己的测试。

## 三、测试

- data：`the_angled_wipes_narrow_every_row_and_end`（整屏 240×160 可见起手、
  每帧只减不增、结束时一个像素不剩、总共 76 帧）。
- app：`trainer_battle_intro_plays_the_angled_wipes`（L6 捕虫少年对 L5 御三家 →
  32 帧灰闪 + 76 帧斜切 + 一帧黑；七道按序走完）；
  `the_angled_wipes_draw_their_windows`（后处理：第一道扫到一半时第 0 行 x<56
  已经黑掉、右边还是场地、底部那行也已收窄）。
- `assets/golden/sight.jsonl` 重生成（Route 3 的 Calvin 本来就是这一列）。

## 四、电池

- `cargo test -p firered-app --lib`：**1184 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**298 通过**。
- content regression：**23/23**（`/tmp/cr-m730/report.json`）。
- playthrough：**11/11 pass**，469 战、8 次白屏、448.0s（`/tmp/pt-m730/`；
  早期那些"等级不占优"的训练家战全程走新的斜切）。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- 行表其余本体：`CAVE` 的 `SHUFFLE` / `BIG_POKEBALL`、`WATER` 的 `SWIRL` /
  `RIPPLE`、`FLASH` 的 `BLUR` / `GRID_SQUARES`。
- 野生侧第二列：`WHITE_BARS_FADE`（NORMAL）、`GRID_SQUARES`（CAVE / FLASH）、
  `RIPPLE`（WATER）。
- Elite Four / Champion 的 mugshot（`Transition::Mugshot`）。
- 视觉对照：训练家战开场仍没有 oracle 场景，证据是"按原作代码 + 帧数 + 后处理
  几何"（斜切那三道断言就是照着 `sAngledWipes_MoveData` 的线写的）。
