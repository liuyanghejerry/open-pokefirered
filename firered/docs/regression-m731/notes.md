# M731 — 野生战斗的第二列：`WHITE_BARS_FADE`（六条横带先把场地刷白）

M729/M730 把**训练家**的两列都交还了原作。野生那边此前只有 `NORMAL` 行的第一列
（M723 的 SLICE）和 `CAVE` 行的第一列（M727 的黑幕），**第二列**——敌人等级不低于
先手时走的那一列——全是灰闪。这一轮补 `NORMAL` 行的第二列 `WHITE_BARS_FADE`：
拿 L5 御三家在 1 号道路碰到 L5 以上的野生宝可梦（或在山洞里遇到同级以上的）时
看到的就是它。

## 一、原作是什么

`src/battle_transition.c:2415-2475`，`Task_WhiteBarsFade`：

```
WhiteBarsFade_Init        bldCnt = 全部目标 | BLDCNT_EFFECT_LIGHTEN（变白）；bldY = 0
                          winIn = BG1|BG2|BG3|OBJ（窗口里不显示 BG0）；winOut = 全部
                          每行 buffers[1][i] = 0（HBlank 把它写进 REG_BLDY）
WhiteBarsFade_StartBars   6 个隐形 sprite，y = i*27、x = 240、延迟 {0, 9, 15, 6, 12, 3}
                          最后一个（delay 3）是 sIsMainSprite
WhiteBarsFade_WaitBars    等 counter >= 6（六条都销毁），然后
                          BlendPalettes(PALETTES_ALL, 16, RGB_WHITE) —— 整屏变白
WhiteBarsFade_BlendToBlack 换成 BLDCNT_EFFECT_DARKEN，counter 归零
WhiteBarsFade_End         counter += 480/帧，bldY = counter >> 8，超过 16 就
                          FadeScreenBlack + 销毁
```

`SpriteCB_WhiteBarFade`（`:2540-2580`）：延迟递减；之后每帧把自己那 27 行
（主那条 25 行，因为 6×27 = 162 比屏幕高 2）的 `BLDY` 写成 `sFade >> 8`
（`BLDCNT_EFFECT_LIGHTEN`，越写越白），x 每帧减 24、`sFade` 每帧加 192
（`FADE_TARGET = 16 << 8`，约 22 帧到顶）。x 归零且 `sFade` 到顶即 finished；
主那条要等 `counter > 4` 才走。

所以画面上是：六条 27 像素高的横带各自从右边往左扫，把自己的那 27 行
**渐次刷白**（延迟不同，六条错开），全部变白之后整屏压白、再暗到黑进战斗。
整段 **51 帧**（`WHITE_BARS_FADE_FRAMES`，数据测试量出来的）。

## 二、这一轮做了什么

- `crates/firered-data/src/battle_transition.rs`：`WhiteBarsFadeState` —— 五状态机
  逐字对齐（含"最后一条是主 sprite、要等 `counter > 4`"这个细节），每行亮度
  `lighten(y)`（0..=16；六条横带刷白之后恒为 16）与整屏 `darkness()`（0..=16）。
  窗口那部分（`win0H[i] = x`，在窗口里藏起 BG0）没有移植：端口没有独立图层，
  藏 BG0 在画面上看不出来 —— 记在注释里。
- `crates/firered-app/src/game.rs`：`BattleIntro`（**野生**那条）多一个 `bars`；
  tick 里本体没走完就不建战斗；绘制侧 `white_bars_fade` —— 按行做
  `c + (31 - c) * light / 16`（`BLDCNT_EFFECT_LIGHTEN` 的 5 位混合，与端口里
  治愈动画那段同一套算法）再按 `darkness` 压黑。
- 调试协议：野生那条 `enc` 已经带 `id`，这一轮不必再加字段（相位数由 `frame`
  的区间就能推）。

## 三、测试

- data：`the_white_bars_lighten_their_rows_and_fade_out`（起手全黑、第一条横带
  的行随帧变亮、delay-15 那条仍在等、51 帧走完、峰值 16、结束时整屏黑）。
- app：`wild_encounter_intro_plays_the_white_bars`（1 号道路、L5 对 L5 取第二列
  `id == 0x13`、32 帧灰闪 + 51 帧本体、相位走过 bars 与 darkening）；
  `the_white_bars_draw_their_lightening`（后处理：第一条横带的整段一起变亮、
  delay-15 那条的带还是原样）。

## 四、电池

- `cargo test -p firered-app --lib`：**1186 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**299 通过**。
- content regression：**23/23**（`/tmp/cr-m731/report.json`）。
- playthrough：**11/11 pass**（`/tmp/pt-m731/`）。这一跑的战斗数变成 582
  （上一轮 469）、白屏 9（上一轮 8）：本体的帧数变了，向导那些按帧计的步进
  （`step` 预算、按键间隙）随之走到另一条路上，属于这类"向导式冒烟"的正常
  波动 —— 判定标准是 11/11 与没有卡死，不是帧级复现。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- 野生侧还剩：`GRID_SQUARES`（`CAVE` / `FLASH` 行的第二列）、`RIPPLE`
  （`WATER` 行的第二列）、`WAVE` / `RIPPLE`（`WATER` 第一列是 M723 已选的
  `WAVE`，本体还没做）。
- 训练家侧还剩：`SHUFFLE` / `BIG_POKEBALL`（`CAVE` 行）、`SWIRL` / `RIPPLE`
  （`WATER` 行）、`BLUR` / `GRID_SQUARES`（`FLASH` 行）。
- Elite Four / Champion 的 mugshot。
- 视觉对照：野生第二列同样没有 oracle 场景（现有 `battle_intro` 是 Route 1 的
  SLICE 那一列），证据仍是"按原作代码 + 帧数 + 后处理几何"。
