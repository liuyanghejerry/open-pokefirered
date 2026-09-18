# M733 — 水档的两列：`WAVE`（波浪口）与 `RIPPLE`（整屏涟漪）

野生 `WATER` 档的两列都在这一轮补齐：第一列 `WAVE`（M723 早就选得到、本体一直没做）、
第二列 `RIPPLE`。拿到冲浪之后 4/24/25 号道路的水面遇敌走的就是这两个，
此前都只播灰闪。顺带把端口里那份 `gSineTable` 挪到 `firered-data` 共用。

## 一、原作是什么

**`WAVE`**（`src/battle_transition.c:1440-1490`）：

```
Wave_Init   winIn = WININ_WIN0_ALL; winOut = 0（窗口里显示、外面是背景色）
            每行 buffers[1][i] = DISPLAY_WIDTH + 2（等于整行）
Wave_Main   每行 x = tX + Sin(sinIndex, 40)，夹到 [0, 240]；写 WIN_RANGE(x, 241)
            行内 sinIndex 每行 +4，帧末 tSinIndex += 16、tX += 8
            所有行的 x 都到 240 → 转 End
Wave_End    FadeScreenBlack
```

窗口是"看得见"的那一侧，所以每行像被一道正弦形状的边缘从左边吃掉：`tX` 每帧
+8 扫过去，行与行之间差 4 个 sin 索引（波长 64 行）。整段 **35 帧**。

**`RIPPLE`**（`:1400-1440`）：

```
Ripple_Init  每行 buffers[1][i] = cameraY
Ripple_Main  amplitude = tAmplitude >> 8（每帧 +384，封顶 0x1FFF → 31 像素）
             行内 sinVal 每行 +384（>> 8 得索引），帧末 tSinVal += 0x400
             buffers[0][i] = cameraY + Sin(...)
             ++tTimer == 41 → BeginNormalPaletteFade(ALL, -8, 0, 16, RGB_BLACK)
             fade 结束 → 销毁
HBlankCB_Ripple  REG_BG1VOFS = REG_BG2VOFS = REG_BG3VOFS = buffers[1][vcount]
```

也就是整屏**逐行纵向**做正弦位移（幅度一帧涨 1.5 像素），第 41 帧起整块调色板
淡到黑。整段 **56 帧**（41 + 15 帧淡出）。

## 二、这一轮做了什么

- `crates/firered-data/src/trig.rs`（新）：把 `battle.rs` 里那份 `gSineTable`
  与 `Sin`/`Cos`（`src/trig.c:505-530`）挪出来共用（`sin_scaled` / `cos_scaled` /
  `sine_table()`），`battle.rs` 改成 `pub use`，调用点不动。
- data：`WaveState`（每行的可见窗口 `[tX + Sin(...), 240)`，`visible(y)` 给绘制用）
  与 `RippleState`（每行的纵向位移 `offset(y)` + 自己的淡出进度 `fade()`）。
  两个都是逐字对齐，帧数由数据测试量出（35 / 56）。
- app：野生的 `BattleIntro` 多 `wave` / `ripple`；绘制侧 `wave_transition`
  把每行边缘左侧涂黑、`ripple_transition` 把每行按自己的位移从别处搬过来；
  RIPPLE 的淡出直接走游戏的 `fade_level`（场地绘制末尾统一施加）。

## 三、测试

- data：`the_wave_eats_the_field_from_the_left`（起手整行、行与行带相位差、
  结束全无窗口、35 帧）；`the_ripple_scrolls_the_rows_and_fades`（振幅从 0 涨起、
  行间不同、56 帧、淡出跑到 16）。
- app：`wild_encounter_intro_plays_the_water_bodies`（Route 12 的冲浪水面砖：
  L3 野生取 WAVE（`0x11`）、L9 取 RIPPLE（`0x10`），两边的帧数与相位都断言了）；
  `the_water_bodies_draw_their_own_frames`（WAVE 的边缘左黑右场地、
  RIPPLE 的白行被搬到别的行）。

## 四、电池

- `cargo test -p firered-app --lib`：**1190 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**302 通过**。
- content regression：**23/23**（`/tmp/cr-m733/report.json`）。
- playthrough：**11/11 pass**，582 战、9 白屏、540.1s（`/tmp/pt-m733/`）。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- 训练家侧：`SHUFFLE` / `BIG_POKEBALL`（`CAVE` 行）、`SWIRL` / `RIPPLE`（`WATER`
  行，`RIPPLE` 的机制这一轮已经有了，接过去很省）、`BLUR` / `GRID_SQUARES`
  （`FLASH` 行，`GRID_SQUARES` 同理）。
- 野生侧只剩 `BLUR`（`FLASH` 第一列）。
- Elite Four / Champion 的 mugshot。
