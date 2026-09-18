# M734 — 训练家的山洞/水面两行：`SHUFFLE`、`SWIRL`，以及把已有本体接过去

M728 只把训练家的 `NORMAL` 行接通（球扫 / 斜切）。这一轮把训练家表里**已经做过**
的本体接过去，并补上两个新本体：

```
                     [0]                [1]
CAVE   → SHUFFLE（新）                 BIG_POKEBALL（缺）
WATER  → SWIRL（新）                    RIPPLE（M733 已有，直接接）
FLASH  → BLUR（缺）                     GRID_SQUARES（M732 已有，直接接）
```

月见山里那些火箭队小卒的战斗是 `CAVE` 行（早期就能碰到），游泳者一类是 `WATER` 行。

## 一、原作是什么

**`SHUFFLE`**（`src/battle_transition.c:1560-1600`）：

```
Shuffle_Init  BeginNormalPaletteFade(PALETTES_ALL, 4, 0, 16, RGB_BLACK)
              每行 buffers[1][i] = cameraY
Shuffle_End   每帧：sinVal = tSinVal; amplitude = tAmplitude >> 8;
              tSinVal += 4224; tAmplitude += 384
              行内：buffers[0][i] = cameraY + Sin(sinVal / 256, amplitude)，
              sinVal 每行 +4224（波长约 15.5 行，很快）
              HBlankCB_Shuffle 把它写进 BG1VOFS/BG2VOFS/BG3VOFS
              调色板淡出结束 → 销毁
```

**`SWIRL`**（`:1600-1640`）：同一套，但走 `SetSinWave(buffer, cameraX, sinIndex, 2,
amplitude, 160)`（索引每行 +2，波长 128 行）写进 **BG1HOFS**，而且

```
Swirl_End  tSinIndex += 4; tAmplitude += 8（幅度每帧涨 8 → 位移越来越大）
```

**顺带把 `BeginNormalPaletteFade` 的时钟查清了**（`src/palette.c:151-175`、
`:393-470`）：`deltaY` 起步 2，**负 delay 把速度折进来**（`deltaY += -delay`，delay
归零），正的 delay 是每步之间等多少帧；`y` 到 target 之后再跑 4 帧才 inactive。
所以这一段里三种淡出是：

- `RIPPLE` 的 `-8` → deltaY 10、无等待 → 0→16 两步 + 4 帧尾巴 ≈ 6 帧；
- `SHUFFLE` / `SWIRL` 的 `4` → deltaY 2、每 4 帧一步 → 8 步 × 4 + 4 ≈ 36 帧。

（M733 里 `RIPPLE` 的淡出当时按"16 帧"记，这一轮按原作改成真实模型，整段从 56 帧
变成 **45 帧**；本节就是那处修正的依据。）

## 二、这一轮做了什么

- `crates/firered-data/src/battle_transition.rs`：
  - `PaletteFade`：上面那套淡出时钟（`deltaY` / delay / 4 帧尾巴），三个本体共用；
  - `ShuffleState`（逐行纵向正弦，`sinVal` 每行 +4224、幅度每帧 +384，43 帧）与
    `SwirlState`（逐行横向正弦，索引每帧 +4、每行 +2、幅度每帧 +8，43 帧）；
  - `RippleState` 改用 `PaletteFade::begin(-8)`（帧数 56 → 45）。
- `crates/firered-app/src/game.rs`：`TrainerIntro` 多 `shuffle` / `swirl` /
  `ripple` / `grid` 四个字段（按选段建），tick 与绘制各自接上；
  `ripple_transition` 泛化成 `row_offsets`（`RippleState` 与 `ShuffleState` 共用一个
  `VerticalRows` 特征），新增 `swirl_transition`（逐行横向位移，空出来的边涂黑）。

## 三、测试

- data：`the_shuffle_and_swirl_scroll_their_rows_until_the_fade_ends`（两个本体
  的逐行位移、相位、幅度增长、43 帧、淡出跑到 16）；`RIPPLE` 的既有测试跟着
  新的 45 帧。
- app：`trainer_battle_intro_plays_the_cave_and_water_rows`（月见山里弱/强两种
  取到 SHUFFLE / BIG_POKEBALL；Route 12 的水面砖上取到 SWIRL / RIPPLE，并把
  三条本体的总帧数都钉住）。

## 四、电池

- `cargo test -p firered-app --lib`：**1191 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**303 通过**。
- content regression：**23/23**（`/tmp/cr-m734/report.json`）。
- playthrough：**11/11 pass**，582 战、9 白屏、539.3s（`/tmp/pt-m734/`）。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- 训练家侧只剩 `BIG_POKEBALL`（`CAVE` 第二列，要 `big_pokeball` 的美术与圆形遮罩）
  与 `BLUR`（`FLASH` 第一列）。
- 野生侧只剩 `BLUR`（`FLASH` 第一列）。
- Elite Four / Champion 的 mugshot。
