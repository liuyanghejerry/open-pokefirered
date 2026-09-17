# M660 — Pallet Town 的水面：真机对照与端口差异（进行中）

用户报的第三个问题：**"pallet town 底部，走到最底，看下面的水，只有一部分的 tile
是动态的。"** 这轮把它复现、量化，并把真机证据固定下来。**修复还没做**——下面
把已经确定的和还差的一步写清楚。

## 一、前两个问题（文本框样式 / 对话下箭头）现在已经是 0 差异

用户当时提到的另外两项，在当前代码里已经与真机帧逐像素一致（无需改动）：

| 场景 | oracle 结果 |
|---|---|
| `field_dialogue`（1F 的电视对白，**正停在等待下箭头的状态**） | 0 px（`diff_pixels_no_exclude = 0`，无排除区） |
| `field_sign`（告示牌，收尾无箭头） | 0 px |
| `battle_moves` / `battle_intro` / `battle_sendout`（战斗文本框与光标） | 0 px |

下箭头的实现是 `game.rs::draw_down_arrow`：`down_arrows.png` 的 10×12 源矩形，
按 `sDownArrowYCoords = {0,16,32,16}` 每 `CURSOR_DELAY`（8 帧）走一相，索引 0 透明，
笔位停在最后一次成页的字符处——与 `TextPrinterDrawDownArrow`（src/text.c:471）
逐行对应；文本框是 `frame.bin`（`menu_message` 的 18 个 tile）+ 窗口自身的
`stdpal_0` 配色。两者都已被 oracle 的上面几个场景锁住。

## 二、水面问题：复现

`tools/mgba/pond_probe.lua`（新）：从 `pallet_outdoor.ss1`（玩家宅外 (6,8)）向西
到 x=4、向南 11 格到最底行、再向东两格到 (6,19)，正好面对池塘；抓两张相隔 16 帧
的截图，并把 **BG0-3 寄存器 + 13 组 BG 调色板 + BG1/BG3 的整张 32×32 tilemap**
写出来。

同一位置用端口渲染（`--map PalletTown --spawn 6,19`）对照：

| | 真机 | 端口 |
|---|---|---|
| 池塘的**左半**（地图 x 7-10） | 主图块 416-419（general 的**动画**水面）+ palette 4 | 同左，**并且动画**（16 帧里确实在变）✓ |
| 池塘的**右半**（地图 x 11-13） | 同上（整片都是 416-419 + palette 4） | **平板的深蓝**，不随动画变化 ✗ |
| 真机 BG3 直方图（整屏） | `416-419 / palette 4` 共 **114** 个条目；**没有任何 palette 11 的条目** | — |

也就是说：真机那一屏的水**全部**用 general 的 416..419 画（就是 `tileset_anims.json`
里 `Water_Current_LandWatersEdge` 覆盖的范围，tile_offset 416、48 个 tile、period 16、
phase 1、8 帧），而端口在右半画的是**另一套图形**。

## 三、已经排除的原因

逐项核对过，**都是对的**：

- 地图块数据：端口的 `assets/maps/PalletTown/map.bin` 与反编译的
  `data/layouts/PalletTown/map.bin` **逐单元相同**（0 处差异）；
- metatile 数据：端口的 `metatiles_secondary.bin` 与
  `data/tilesets/secondary/pallet_town/metatiles.bin` 相同（662 = `{658,674,674,658}`），
  而且**这两个条目的字节模式在 baserom 里都能搜到**（0x2a28d8 / 0x2a2aa8），说明
  不是抽取问题；
- 图块美术：端口的 `tiles.bin` 与 general / pallet_town 的 `tiles.png`
  逐 tile 逐像素相同（720 = 640 主 + 80 副）；
- 调色板：端口 bank 4 的 entry 5 = `(74,148,222)`（真机该处的浅蓝）；
- 动画表：ROM 只有 6 个 tileset 有动画（general、celadoncity、silphco、mtember、
  vermiliongym、celadongym），与 `assets/tileset_anims.json` 完全一致；pallet_town
  的副图块表**本来就没有动画**；
- 动画命令：`QueueAnimTiles_General_Water_Current_LandWatersEdge`
  （src/tileset_anims.c:213）写 48 个 tile 到 `BG_VRAM + TILE_OFFSET_4BPP(416)`、
  在 `timer % 16 == 1` 时用第 `timer / 16` 帧——端口这边**完全相同**；
- 端口的动画写入路径覆盖当前地图 + 连接邻居 + 边界（在 Route21_North (12,48)
  验证过边界外也在动）。

## 四、差异的准确形状（本轮新证据）

同一位置（真机 `pos = (6,19)`，端口 `--spawn 6,19`），两张相隔 16 帧的截图做
**逐 8×8 tile 的变化图**（颜色容差 ±2）：

| | 变化的区域 |
|---|---|
| **真机** pondA→pondB | 只有 tx 8-15 / ty 13-16（**花**的动画）；**池塘整片不动** |
| **端口** 100→116 | tx 16-23 / ty 5-19（一片水面）在变 |

也就是说：真机这一屏的水**完全不参与动画**（用的是副图块表的深水美术，波纹是画
在图块里的），而**端口在动一片**——两边对同一批格子选了**不同的图块**。

## 五、还差的一步（下一步从这里接）

需要查清楚"端口对池塘那些格子选了哪个 (metatile, tile, palette)"，因为：

- 真机那一屏的 BG3 直方图里，`416-419 / palette 4` 有 114 个条目、**没有一个
  palette 11 的条目**；而按地图数据，池塘东侧那几格应当是 metatile 662/670
  （palette 11 的副图块）——说明真机在那几格画的**不是** 662/670 原样，
  要么 metatile 被改写过，要么那几格根本是**连接**（Route21_North）的行。
- 端口侧目前没有"列出可见窗口每格 (tile, pal)"的入口：加一个 `--debug-tilemap`
  或单元测试，把屏幕每个 8×8 的 `(tile, pal)` 打出来，再与真机对齐比较，
  就能一步定位是"格子选错"还是"tile 选错"。

（本轮试过两次真机侧的"可见窗口"换算：BGxHOFS/VOFS 是只写寄存器、读回来是垃圾，
靠内容锚点对齐又没对上，所以那两次的窗口不可用；上面第四节的对齐是**同一个位置
的两张截图直接对齐**，可靠。）

## 五、探针与本轮产物

- `tools/mgba/pond_probe.lua`（真机：池塘两张帧 + BG 寄存器/调色板/tilemap dump）
- 本笔记（证据与排除项）

端口的渲染对照（本轮生成，未入库）：`/tmp/m660/{port_100,port_116}.png`（端口两
帧）、`/tmp/m660/rom/{pondA,pondB,bg.txt}`（真机）。
