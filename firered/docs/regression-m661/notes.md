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

## 五、下一步（实现）

1. `convert.py::extract_trainer_card`：抽 `tiles/badges/stickers` + 四个 tilemap +
   `green/bronze/silver/gold/female_bg` 调色板 → `assets/trainer_card/` +
   `crates/firered-data/src/trainer_card_gen.rs`；
2. `battle.rs` 的 `MenuState::Player` 换成真卡片：BG0 底纹（64×32 tilemap）、
   卡片本体（`front.bin` 的 27×18 窗口）、BG3 徽章窗（9×10，baseTile 192）、
   立绘 sprite（`sTrainerPicOffsets`）与四行文字（位置照第四节；
   空白行在有图鉴时改成计数）；
3. 用 `--screenshot --card` 与本节的真机帧逐像素对比（同 M659 的方法），
   差别写进 notes。

## 六、本轮产物

- `tools/mgba/card_probe.lua`（真机抓帧，带落点截图留证）
- `docs/regression-m661/rom_card_front.png`（成品帧）
- 本笔记
