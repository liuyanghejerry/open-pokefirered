# M661 — TRAINER CARD 正面：侦察（真机帧 + 版面 + 素材清单）

START 菜单的 PLAYER 行目前是文字占位（徽章列表）。这轮照 M658/M659 的套路先把
**真机帧、版面参数、素材清单**固定下来，实现放到下一步。

## 一、真机帧

`tools/mgba/card_probe.lua`：从 `pallet_outdoor.ss1` 开 START，先按一次 B 归位
（savestate 可能停在别的页面），UP×12 到顶（POKéDEX），再 DOWN×3 到玩家名行，
A 进卡面，随后每帧截图。落点用两张带帮助栏的截图留证：`row_top.png`（POKéDEX）、
`row_player.png`（帮助栏 “Check your money and other game data.”）。

成品帧取自探针的 `card_090.png`（未入库，截图留在 /tmp/m661/rom/；与其它里程碑的
做法一致——docs 只放笔记），内容：

- 蓝绿色底纹（**BG0**，`bg.bin` 的 tilemap）
- 圆角卡片本体：标题带 “TRAINER CARD”（左）与 “IDNo.11291”（右）
- 左侧文字：`NAME:` / `MONEY ₽3000` / `TIME 0:01`，中间一行在无图鉴时为空
  （有图鉴时是 POKéDEX 计数）
- 右侧：主角的**训练家立绘**（facility class RED）
- 底部：`BADGES` 标签 + 8 个徽章框（编号 1..8）

## 二、版面（源码）

`src/trainer_card.c`：

| 元素 | 位置/说明 |
|---|---|
| BG0 | 底纹：`sTrainerCardBgTemplates[0]`，charBase 0 / mapBase 27 / screenSize 2 / priority 2；tilemap `bg.bin`（`DrawCardScreenBackground`） |
| BG1 | 卡片本体所在的窗口层：mapBase 29，priority 0 |
| BG2 | mapBase 30，priority 3（最低） |
| BG3 | 徽章/星星窗口层：mapBase 31，**baseTile 192**，priority 1 |
| 窗口 0 | bg1，tile (2,15)，26×4，palette 15 —— 底部文字带 |
| 窗口 1 | bg1，tile (1,1)，**27×18**，palette 15 —— 卡片本体（`DrawCardFrontOrBack` 把 `front.bin` 灌进它的 pixel buffer） |
| 窗口 2 | **bg3**，tile (19,5)，9×10，palette **8** —— 徽章区 |
| 字体 | `sTrainerCardFontIds[] = {FONT_SMALL, FONT_NORMAL, FONT_SMALL}`；正文 `TEXT_COLOR_DARK_GRAY`/`LIGHT_GRAY`，数字用红 (`TEXT_COLOR_RED`/`LIGHT_RED`) |
| 立绘 | `sTrainerPicOffsets[CARD_TYPE_FRLG][MALE] = {13, 4}`（`CreateTrainerCardTrainerPic`，facility class RED） |

## 三、素材清单（`graphics/trainer_card/`）

| 文件 | 用途 |
|---|---|
| `tiles.4bpp.lz`（`gKantoTrainerCard_Gfx`，src/graphics.c:1182） | 卡片本体的图块 |
| `badges.4bpp.lz`（`sKantoTrainerCardBadges_Gfx`） | 8 个徽章图块（BG3） |
| `stickers.4bpp.lz`（`sTrainerCardStickers_Gfx`） | 贴纸（FRLG 卡） |
| `bg.bin.lz` / `front.bin.lz` / `back.bin.lz` / `front_link.bin.lz` | 底纹 / 正面 / 背面 / 联机正面的 tilemap |
| `green/bronze/silver/gold.gbapal`、`female_bg.gbapal`（另有一套 rse/） | 卡片配色（按星星数换色） |

## 四、真机帧上量到的文字行（x16..150 的暗色墨迹带）

| 带 | y | x 范围 | 对应 |
|---|---|---|---|
| 40..47 | 40-47 | 28..103 | `NAME:` + 名字 |
| 65..74 | 65-74 | 28..179 | `MONEY` + `₽3000` |
| 98..106 | 98-106 | 28..141 | `TIME` + `0:01` |
| 152..153 / 6..7 | — | 9..179 | 卡片外框的上下边 |

（`BADGES` 与徽章框在更下面、颜色较浅，没被暗色阈值抓到；实现时按源码的窗口
(19,5) 9×10 与 `DrawStarsAndBadgesOnCard` 定位。）

## 五、实现（本轮）

- `convert.py::extract_trainer_card` + `write_trainer_card_gen` → `assets/trainer_card/`
  （`tiles.bin` 192 tile、`badges.bin` 32 tile、`front.bin`/`bg.bin` 30×20 条目、
  `cards_pal.bin` 六套卡片调色板（**blue/green/bronze/silver/gold/female_bg**，
  对应 `sKantoTrainerCardPals[]` 的顺序）、`badges_pal.bin`、`star_pal.bin`）
  + `crates/firered-data/src/trainer_card_gen.rs`。
  新增 `_png_4bpp_tiles()`：**逐 tile 连续**的 4bpp 打包（`_png_4bpp` 是整图行主序，
  只有图集宽度 = 1 tile 时才等价——dex 的条带是这样，卡片 16 tile/行的图集不是；
  这轮踩过：用整图布局读 `idx*32` 会整屏错位）。
- `battle.rs::draw_trainer_card`：BG2（`bg.bin`）+ BG0（`front.bin`）用卡片调色板
  画 30×20，再画窗口 1 的文字（NAME (20,29)、IDNo (142,10)、MONEY (20,56)、
  POKéDEX (20,72)、TIME (20,88)，右对齐量照源码的 `-122/-120 - 6*len`），
  `MenuState::Player` 换成它；`--card` 的夹具也补上了菜单进场等待（原来只按一帧，
  截到的是菜单入场动画）。
- 结果：与真机帧的差异 **38400 → 8696 像素**（`--screenshot --card` 对
  `/tmp/m661/rom/card_090.png`）。

## 五点五、第二轮：调色板与夹具对齐（差异 8696 → 3095）

- **`cards_pal.bin` 之前只抽了 16 色**：卡片的三套 bank 是 **48 色**（`blue.pal` 的 JASC
  header 写的就是 48），`parse_jasc_pal` 的契约是"单 bank、16 色"，会把它截断——
  新增 `read_jasc_pal_all()` 按 header 的 count 读全。这一条把底纹从浅黄变回真机的
  青绿 `(49,156,148)`。
- **渲染用的调色板是五组 bank**：卡片自己的 0..2（`sKantoTrainerCardPals[stars]`）
  之外，卡面美术还引用 **bank 3**（徽章，`BG_PLTT_ID(3)`）与 **bank 4**（星，
  `:1498/1507`），所以画表要带齐 80 色。
- **窗口 15 的文字配色**：`sTrainerCardTextColors`（DARK_GRAY/LIGHT_GRAY）在真机帧上
  落在 `(99,99,99)` / `(214,214,206)`——与图鉴屏 palette 15 的同两个槽位一致，
  端口现在共用 `DEX_PALETTE[15]` 的 2/3 号槽（这一条把文字行的 484 px 差异清掉）。
- **BG0 不做窗口裁剪**：试过按 `WIN0H = WIN_RANGE(0, 0xC0)`（x 0..192）裁剪，
  反而更差（4599→9076），说明帧上的卡片右缘是 `front.bin` 自己的第 29 列美术
  （透明/边框交替），窗口在静止态不构成可见裁剪。
- **夹具对齐**：`--card` 现在把 name/id/money/play_frames 设成真机帧的值
  （AAAAAAA / 11291 / ₽3000 / 0:01），像素差只反映渲染。

### 第三轮：立绘与徽章/星（4699 → 2674）

- **训练家立绘**：`CreateTrainerCardTrainerPicSprite(pic, TRUE, 13, 4, 8, 2)`
  （src/trainer_card.c:1930）是把 64×64 的正面图 **blit 进窗口 2 的 pixel buffer**
  的 (13,4)（`CreateTrainerCardSprite` 的 `BlitBitmapRectToWindow`，
  src/trainer_pokemon_sprites.c:223），窗口 2 在 tile (19,5) → 屏幕 (152,40)，
  所以立绘落在 **(165,44)**；FRLG 卡用 `TRAINER_PIC_RED` / `TRAINER_PIC_LEAF`
  （`PlayerGenderToFrontTrainerPicId`），paletteSlot 8 就是窗口模板的
  paletteNum 8。端口直接 blit `battle_bg::trainer_pic(...)` 的 RGBA，
  对齐后立绘区域与真机帧一致。
- **徽章与星**（`DrawStarsAndBadgesOnCard`，:1554）：BG3 的格子坐标——星是
  (15, sStarYOffsets[FRLG]=7) 的 1×stars 条，tile 143（+baseTile 192）、palette 4；
  每枚已获得的徽章是 (4+3i, 16) 的 2×2 块，tile 为 `badges.bin` 的
  2i / 2i+1 / 2i+16 / 2i+17、palette 3。端口已按这条写（0 徽章时与真机一样什么都不画）。

### 第四轮：翻转位与立绘配色（2674 → **0**）

- **条目的翻转位**（`0x400`/`0x800`）：`front.bin` 的徽章框与卡片圆角是**镜像拼**出来的
  （例如 `0x42a` = tile 0x2a + hflip），渲染时丢掉翻转位就会把框画成碎片状。
  修掉后徽章带（8 个圆角框 + 数字）与卡片右缘那一列**一起**归零——之前的
  "约 1 格相位差"就是这条。
- **立绘配色**：`assets/trainer_pics/*.bin` 存的是源调色板的 8 位值（197,65,65），
  而真机显示的是 5 位扩展后的值（`v5<<3|v5>>2` = 198,66,66）——差 1。卡面按
  扩展值输出后，438 px 也清零。
- **结果**：`--screenshot --card` 与真机帧 `card_090.png` **逐像素 0 差异**
  （38400/38400 相同，与 M659 的图鉴表页同级）。
- 本轮的真机探针 `/tmp/m662/card_bg.lua` 还确认了：真机 BG0 与本地的
  `front.bin` **600/600 逐格相同**，BG3 的徽章带在 0 徽章时全 0（空框确实来自
  `front.bin`），星的条带在 BG3 的 (15,7) 起。

## 五点八、成绩锁进单测

`game.rs::the_trainer_card_draws_the_rom_chrome`：把真机帧上量到的 10 个点写成断言
（BG2 的青绿 (49,156,148) 与浅色带 (82,206,181)、卡片白底 (255,255,255)、标题带
(247,214,140)、"NAME:"/"TIME" 的墨色 (99,99,99)、徽章框边 (214,231,247)、立绘的
(214,214,222)/(206,148,115)），夹具与探针存档一致（AAAAAAA / 11291 / ₽3000 / 0:01），
所以这条测试守的就是"与真机帧 0 差异"这个事实。

## 五点九、进 oracle 电池

- 新场景 `trainer_card`（`scripts/visual_oracle.py`）：ROM 侧从 `pallet_outdoor.ss1`
  开 START、B 归位、UP×12 到顶、DOWN×3 到玩家名行、A，等 120 帧；
  端口侧 warp 到 PalletTown、用新加的调试命令把夹具数值设成真机存档的
  （`ROM_TRAINER_CARD_FIXTURE`：AAAAAAA / 11291 / ₽3000 / 0:01），再走同样三下。
  第一次跑就是 **0.0%（0px）→ pass**，整屏 0 差异从此由电池守着。
- 顺带补上一个真实行为：`BlinkTimeColon` 每 61 帧把 TIME 的冒号藏/现一次
  （src/trainer_card.c:1611），端口之前一直画着；现在按 `(age / 61) % 2` 闪，
  场景因此归入 `ANIMATED_SCENES`（相位由捕获窗口对齐，窗口取 64 帧覆盖整个周期）。
- 调试协议新增 `set_trainer_card { trainer_id, play_frames }`（wire 名
  snake_case，带解析单测），与既有的 `set_name`/`set_money` 一起构成这张卡片的
  夹具。

## 六、还差的（下一步）

按逐 8×8 的差异图，剩下四块：

1. ~~卡片右缘 1 列~~：已随翻转位修复归零。
2. **训练家立绘**（右侧，facility class RED）：需要 facility pic 素材 + sprite
   （`CreateTrainerCardTrainerPic`、`sTrainerPicOffsets[FRLG][MALE] = (13,4)`）。
3. **文字数据**：真机帧是 IDNo.11291 / MONEY ₽3000 / TIME 0:01、名字 AAAAAAA，
   端口是白板存档（95394/RED/0:00）——逐像素对比要先把夹具的数值对齐
   （`--load` 一份同值存档或给 `--card` 加参数）。
4. ~~徽章带的 8 个空框~~：已随翻转位修复归零（空框本来就来自 `front.bin`）。

## 六、本轮产物

- `tools/mgba/card_probe.lua`（真机抓帧，带落点截图留证）
- `docs/regression-m661/rom_card_front.png`（成品帧）
- 本笔记
