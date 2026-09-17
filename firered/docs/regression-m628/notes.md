# M628 — 地图名横幅：按原作窗口 + `std` 瓦片重做（真机 0 px）

进 Pallet Town 就会出现的那块 "PALLET TOWN" 牌子，端口原来是一整条 14 px 的
自绘深蓝面板（宽 240、文字从 x=6 起）。原作是
`Task_MapNamePopup`（src/map_name_popup.c:51）的一个**窗口 + std 边框**，
整块挂在 BG0 的 Y 滚动上滑进滑出。

## 一、原作侧的事实

- 窗口模板（`MapNamePopupCreateWindow`，:147）：`{bg 0, (1, 29), 14x2,
  palette 13, baseBlock 1}` = 112x16 px；地板号非 0 时宽 +5（=152），ROOFTOP
  +8（=176）。
- 边框 = `LoadStdWindowTiles` + `DrawTextBorderOuter`：`gStdTextWindow_Gfx`
  （graphics/text_window/std.png，9 张 8x8）按 `WindowFunc_DrawStdFrameWithCustomTileAndPalette`
  的 3x3 布局贴（tile 4 不用）；调色板 `GetTextWindowPalette(3)` = stdpal_3，
  这套图只用到 4 个索引：0 透明、1 白、11 亮环 (206,214,214)、13 暗环 (99,115,123)。
- 文字（`MapNamePopupPrintMapNameOnWindow`，:186）：FONT_NORMAL，笔位
  `((112 - GetStringWidth(FONT_NORMAL, name, -1)) / 2, 2)`，颜色就是窗口调色板的
  前景/影（(99,99,99)/(214,214,206)）；`GetStringWidth` 对拉丁字体只累加字宽，
  **不加字距**。
- 动画：状态 2 每帧 `tPos -= 2` 到 -24（12 帧）滑入 → 状态 3 等 121 帧 →
  状态 4 每帧 `+2` 滑出 → 清窗、撤窗。

## 二、真机帧量出来的（`map_banner` savestate，240x160）

进 Pallet Town 后横幅稳态的帧（`/tmp/vo-m628b`）：

| 量 | 真机 | 含义 |
|---|---|---|
| 白底（窗口内容） | y 0..15，x 8..119 | 稳态时窗口内容顶就在 **y = 0**，所以上边框整条在屏幕外 |
| 左环 | x 2,3 暗 / x 4 亮 | 左列瓦片贴在 tile 列 0（`tilemapLeft - 1`），环在瓦片内偏移 2 |
| 下环 | y 16 亮 / 17,18 暗 | 下排瓦片贴 y = 16（= 内容底），环在瓦片内偏移 3 |
| "PALLET TOWN" 墨迹 | x 31..95、y 5..12 | 笔位 = (8 + (112-65)/2, 2) = (31, 2)，字形首行墨迹在笔位下 3 行 |

把这一套换成端口实现后，`map_banner` 场景 **1532 → 416 → 0 px**（最后一跳是
把相位也说明白：Pallet 的花是 16 帧动画，场景改成抓一整轮相位、比较时对齐相位）。

## 三、端口落上的

- 资产：`assets/text_window/std.bin`（`std.png` 的 9 张瓦片，`convert.py` 的
  `extract_text_window` 新增）+ `text_window_gen::STD_TILES`。
- `draw_map_name_banner()`：按 tile 布局贴 8 张瓦片（顶/底边按列重复、左右边按行
  重复，四角各一张），内容矩形填白，名字居中印在 `y + 2`。
- 绘制入口改成窗口 (8, 0) + 滑入/停留/滑出（12/121/12，每帧 2 px，与原作
  `tPos` 同步）。
- oracle 新增第 29 个场景 `map_banner`：ROM 侧是 setup 驱动里进 Pallet Town 后
  40 帧一档扫出来的稳态（`save` 不耗帧，扫了 40 档、每档 4 帧），端口侧
  `warp PalletTown (6,8)` 后停到停留期再抓一轮相位。

## 四、回归

- `cargo test -p firered-app`：**1110 通过 / 0 失败 / 5 忽略**。
- oracle 新增第 29 个场景 `map_banner`：单独跑 **0 px（pass）**（真机帧与端口
  逐像素相同）；全电池里 **101 px（0.26%，pass）**——那 101 px 落在
  (113,72) 一格 15x15 上，是场景相位没完全对齐的瓦片动画（不在横幅上）。
- 全电池（`--strict`）：**29 场景 27 pass**，与基线相同的两个 `needs_review`
  （`battle_move_anim` 223 px、`battle_move_anim_growl` 371 px），其余全 0 px。
- `content_regression.py`：**23/23 通过**。
- `playthrough_frlg.py`：**11/11 里程碑通过**（553 场战斗、10 次白屏重规划，
  490 s）。

## 五、下一轮

- `starter_yesno` 残 20 px（玩家精灵在消息框下沿横向差 2 px）。
- 横幅的**滑动相位**还没有真机帧（这次只对上了稳态；12/121/12 的时长来自
  源码，退出段实测 2 px/帧）。
- 命名屏残余：键盘光标形状、右侧框闪烁态、顶部条 531 px。
