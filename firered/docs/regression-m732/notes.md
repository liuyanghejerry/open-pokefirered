# M732 — 山洞/闪光档的第二列：`GRID_SQUARES`（一整屏方块收缩掉）

野生战斗的 `CAVE` 与 `FLASH` 两档，第二列都是 `GRID_SQUARES` —— 先手等级不占优的
山洞遇敌（早期最常见的：拿 L5 御三家进月见山）走的就是它。M727 只做了 `CAVE` 的
第一列（黑幕），第二列此前仍是灰闪。

## 一、原作是什么

`src/battle_transition.c:2590-2630`，`Task_GridSquares` 三状态：

```
GridSquares_Init   BG0 的图块第一格换成 sGridSquare_Gfx 的第 0 帧（32 字节 = 一块 8x8）
                   整张 tilemap 填成 0xF0 << 8（tile 0 + 调色板 15）
                   调色板 15 = sFieldEffectPal_Pokeball（index 15 = 黑、index 0 透明）
GridSquares_Main   每 3 帧（tDelay）：把 sGridSquare_Gfx 的下一帧拷进那**同一块**图块
                   tShrinkStage++；超过 13 就转 End 并 tDelay = 16
GridSquares_End    tDelay 递减到 0 → FadeScreenBlack + 销毁
```

关键在"整屏只有一块图块"：`graphics/battle_transitions/grid_square.png` 是
**8x120 的竖条**（15 帧）—— 方块从铺满一格逐渐收缩到没有。因为整屏都在用这一块
拼，画面上就是"满屏方格一起收缩"，方块外面（index 0）透明，所以场地从缝里透出来，
最后再被压黑。

## 二、这一轮做了什么

- 资产：`scripts/gen_battle_transitions.py` 加一段 —— 那张 PNG 是 8 位灰度
  （值 0/255），按 gbagfx 的规则取高四位当调色板索引（255 → 15），再走
  `sliding_pokeball.pal`（原作 `GridSquares_Init` 装的就是它）写出
  `assets/battle_transitions/grid_square.bin`（8x120 RGBA，3840 字节）。
- data：`GridSquaresState` —— 三状态逐字对齐（含 `tShrinkStage > 13` 的边界与
  `End` 的 16 帧等待），`stage()` / `tile()` 给绘制用；整段 56 帧
  （`GRID_SQUARES_FRAMES`）。
- app：野生的 `BattleIntro` 多一个 `grid`；tick 里本体没走完就不建战斗；绘制侧
  `grid_squares` 把当前那块 8x8 平铺满屏（index 0 不画，场地透出来）。

## 三、测试

- data：`the_grid_squares_shrink_their_tile_and_end`（起手整块不透明、每帧只减
  不增、最大 stage = 14、结束时一个像素不剩、56 帧）。
- app：`wild_encounter_intro_plays_the_grid_squares`（月见山、L5 对 L5 取第二列
  `id == 0x14`、32 帧灰闪 + 56 帧本体、stage 从 0 走到 14）；
  `the_grid_squares_draw_their_tile`（后处理：8x8 一格一格格地重复、透明行让
  场地透出来、方块行是黑的）。

## 四、电池

- `cargo test -p firered-app --lib`：**1188 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**300 通过**。
- content regression：**23/23**（`/tmp/cr-m732/report.json`）。
- playthrough：**11/11 pass**，582 战、9 白屏、538.7s（`/tmp/pt-m732/`）。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- 野生侧只剩 `RIPPLE`（`WATER` 第二列）与 `WAVE`（`WATER` 第一列，M723 已选段、
  本体未做）—— 冲浪遇敌在前期要等拿到冲浪，但华蓝之后的 4/24/25 号道路都是水面。
- 训练家侧：`SHUFFLE` / `BIG_POKEBALL`（`CAVE` 行）、`SWIRL` / `RIPPLE`
  （`WATER` 行）、`BLUR` / `GRID_SQUARES`（`FLASH` 行）。
- Elite Four / Champion 的 mugshot。
- 视觉对照：仍旧没有 oracle 场景，证据是"按原作代码 + 帧数 + 后处理几何"。
