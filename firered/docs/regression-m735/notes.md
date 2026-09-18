# M735 — 闪光档的第一列：`BLUR`（马赛克块长大 + 压黑）

`FLASH` 档两边的**第一列**都是 `BLUR` —— 也就是"在暗洞里（`Overworld_GetFlashLevel`
非零）遇到先手等级不占优的野生宝可梦"时走的那一段。它不需要新美术，
机制就是一个逐帧长大的马赛克外加压黑。

## 一、原作是什么

`src/battle_transition.c:1300-1330`，`Task_Blur`（`sBlur_Funcs` 只有 Init / Main / End）：

```
Blur_Init   REG_MOSAIC = 0；给 BG1CNT/BG2CNT/BG3CNT 打开 BGCNT_MOSAIC
            （返回 TRUE，所以同一帧就进 Main）
Blur_Main   每 3 帧（tDelay）算一步：++tCounter
            REG_MOSAIC = (tCounter & 0xF) | ((tCounter & 0xF) << 4)   // BG 与 OBJ 的块大小
            tCounter == 10 → BeginNormalPaletteFade(ALL, -1, 0, 16, RGB_BLACK)
            tCounter > 14 → 转 End
Blur_End    等调色板淡出结束 → 销毁
```

GBA 的马赛克是"每个 N×N 块只取**块左上角**那一个像素，然后铺满整块"——
所以画面是一格一格的色块，块从 1 长到 15，第十步起叠上压黑。
整段 **44 帧**（`BLUR_FRAMES`：Init 一帧 + 十五步 × 3 帧 + 淡出的尾）。

## 二、这一轮做了什么

- `crates/firered-data/src/battle_transition.rs`：`BlurState` —— 上面那套逐字对齐
  （含 `tCounter == 10` 起淡出、`> 14` 转 End），`mosaic()` 给出块大小、
  `fade()` 给出淡出进度；淡出复用 M734 那个 `PaletteFade`（`-1` → deltaY 3）。
- `crates/firered-app/src/game.rs`：**野生与训练家两条** `BattleIntro`/`TrainerIntro`
  都多一个 `blur`（`FLASH` 行两边共用这一段）；绘制侧 `blur_transition` 按块取
  左上角像素铺满（端口没有马赛克寄存器），淡出走游戏自己的 `fade_level`。

## 三、测试

- data：`the_blur_grows_its_mosaic_and_fades`（块大小从 1 走到 15、每步只加一、
  44 帧、淡出跑到 16）。
- app：`the_flash_row_plays_the_blur`（月见山打开 `flash` 状态后：野生遇敌取
  `BLUR`（`0x0A`）且块大小在 1..=15 之间爬升；同一张地图上等级占优的训练家取
  `BLUR`、不占优的取 `GRID_SQUARES`——两边共用同一行）；
  `the_blur_draws_its_mosaic_blocks`（后处理：块左上角的像素铺满整块）。

## 四、电池

- `cargo test -p firered-app --lib`：**1193 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**304 通过**。
- content regression：**23/23**（`/tmp/cr-m735/report.json`）。
- playthrough：**11/11 pass**，582 战、9 白屏、539.8s（`/tmp/pt-m735/`）。
- 抽取器与 `verify_story_text.py` 未受影响（没动数据）。

## 五、还没做的（下一轮候选）

- 训练家侧只剩 `BIG_POKEBALL`（`CAVE` 第二列，需要 `big_pokeball` 的美术与
  `SetCircularMask` 的圆形遮罩）。
- Elite Four / Champion 的 mugshot（`Transition::Mugshot`，目前只到"选得出来"）。
- 至此野生四档八段里只剩 `CAVE` 第二列已做（GRID_SQUARES ✓）、`WATER` 两列 ✓、
  `NORMAL` 两列 ✓、`FLASH` 两列 ✓ —— **野生侧八段全部有本体**。
