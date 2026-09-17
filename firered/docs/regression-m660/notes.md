# M660 — Pallet Town 的水面：真机对照（结论修正：水面是忠实的）

用户报的第三个问题：**"pallet town 底部，走到最底，看下面的水，只有一部分的 tile
是动态的。"** 这轮按"真机截图 + 逐格数据 + 逐帧图块"三级对照查下来，**结论是端口
的水面与真机一致**（连动画帧都是逐字节相同）；下面是证据链，以及最初那条
"真机静止、端口在动"的错误结论是怎么来的。

## 一、前两个问题（文本框样式 / 对话下箭头）现在是 0 像素差异

| 场景 | oracle 结果 |
|---|---|
| `field_dialogue`（1F 的电视对白，**正停在等待下箭头的状态**） | 0 px（`diff_pixels_no_exclude = 0`，无排除区） |
| `field_sign`（告示牌，收尾无箭头） | 0 px |
| `battle_moves` / `battle_intro` / `battle_sendout`（战斗文本框与光标） | 0 px |

下箭头的实现是 `game.rs::draw_down_arrow`：`down_arrows.png` 的 10×12 源矩形，
按 `sDownArrowYCoords = {0,16,32,16}` 每 `CURSOR_DELAY`（8 帧）走一相，索引 0 透明，
笔位停在最后一次成页的字符处——与 `TextPrinterDrawDownArrow`（src/text.c:471）
逐行对应。

## 二、水面：三级对照

### 1) 屏幕级（同一位置、逐格变化图）

用 `tools/mgba/pond_probe.lua` 的走法（`pallet_outdoor.ss1` → 西 2 格 → 南 11 格
→ 东 2 格，探针打印 **`pos 6 19`** 确认落点）抓相隔 16 帧的两张截图，与端口
`--spawn 6,19` 的同名两帧对比（逐 8×8、颜色容差 ±2）：

| | 变化的格子 |
|---|---|
| **真机** | `tx 16-23 / ty 5-19`（水面）——外加花、NPC |
| **端口** | `tx 16-23 / ty 5-19` ——**完全相同的形状**（`+#+#+#+` 的条纹都一样） |

即两边**动画的是同一批 tile**。

### 2) 格子级（端口自己的 tilemap dump）

新增 `--debug-tilemap OUT.txt`（`FireRedGame::debug_tilemap`）：把可见窗口每格
的 `screen tile / 层 / 地图格 / metatile / tile / palette / 翻转` 打出来。在
`(6,19)` 的 dump 显示：池塘那一柱是 **map x 7-10、y 17-24，tile 416-419、
palette 4**（palette 4 的水色 `(74,148,222)` 与真机运行时调色板 bank 4 entry 5
一致），相邻格子是普通图块——与真机 BG3 直方图里 `416-419 / palette 4` 的
114 个条目吻合。

### 3) 帧级（逐字节）

`scripts/verify_tile_anims.py`（新）：把 `assets/tileset_anims.{json,bin}` 的每一帧
与反编译 `data/tilesets/*/*/anim/*/*.png` 解出来的 8×8 索引逐字节比：

```
  v general/SandWatersEdge:   8 frames, offset 464, 18 tiles, period 8  phase 0 -> ok
  v general/Water_Current_LandWatersEdge: 8 frames, offset 416, 48 tiles, period 16 phase 1 -> ok
  v general/Flower:           5 frames, offset 508,  4 tiles, period 16 phase 2 -> ok
  v celadoncity/Fountain:     5 frames, offset 744,  8 tiles, period 12 phase 0 -> ok
  v silphco/Fountain:         4 frames, offset 976,  8 tiles, period 10 phase 0 -> ok
  v mtember/Steam:            4 frames, offset 896,  8 tiles, period 16 phase 0 -> ok
  v vermiliongym/MotorizedDoor: 2 frames, offset 880, 7 tiles, period 2 phase 0 -> ok
  v celadongym/Flowers:       3 frames, offset 739,  4 tiles, period 16 phase 0 -> ok
8 animations checked, 0 mismatching frames, 0 without source art
```

再加上动画命令本身（`QueueAnimTiles_General_Water_Current_LandWatersEdge`：
48 个 tile 写到 `TILE_OFFSET_4BPP(416)`、`timer % 16 == 1` 时用第 `timer / 16` 帧，
src/tileset_anims.c:213）与端口 `tick_tileset_anims` 的循环（同一 period/phase、
同一帧号公式、当前地图 + 连接邻居 + 边界都写）一致——**水面这条线是忠实的**。

## 三、最初那条错误结论是怎么来的（教训）

第一轮对照用的是 `/tmp/m660/rom/pondA.png`，它来自早期的一次探针（`pond2.lua`），
**当时没有确认玩家的落点**——那张图其实是宅子/花圃那一带，不是池塘。用它和端口
`(6,19)` 的截图相比，就得到了"真机静止、端口一片水在动"的假结论，并写进了上一版
笔记。修正的做法：探针自己打印 `pos`，只有落点确认过的截图才进对照。

## 四、本轮产物

- `tools/mgba/pond_probe.lua`：池塘探针（两张帧 + BG0-3 寄存器 + 13 组 BG 调色板
  + BG1/BG3 整张 32×32 tilemap）
- `--debug-tilemap OUT.txt`：端口侧可见窗口逐格 dump（`game.rs::debug_tilemap`，
  `main.rs` 的开关）
- `scripts/verify_tile_anims.py`：8 套 tileset 动画的逐帧字节核验（可进电池）
- 本笔记

## 五、还没证的

- 用户看到的"只有一部分在动"：真机与端口在**同一时刻的相位**当然不同（各自由
  地图载入后的 counter 驱动），所以单帧截图看起来会有明暗差（动画的 8 帧里有
  偏亮/偏暗的帧）。如果用户觉得端口的动感不对，下一步可以量的是**相位速度**
  （每 16 帧一帧，两边都是）与**同一图块在两帧间的变化幅度**——这两项本轮没做。
- Route 21/19/20 一带的**沙边**（`SandWatersEdge`，offset 464）在真机上的实际
  上屏位置本轮没抓（帧数据已核验一致）。
