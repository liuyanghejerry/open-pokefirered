# M638 — 玩家自选框型 1..10：素材 + 按框型绘制（TYPE 10 / TYPE 9 真机 0 px）

M637 的 OPTION 屏里 FRAME 行原来只改字面值：原作这一行一按就
`LoadBgTiles(1, GetUserWindowGraphics(option[MENUITEM_FRAMETYPE])->tiles, …)` +
`LoadPalette(..., BG_PLT_ID(2), …)`（src/option_menu.c:377-381），把**整个自选框的
图样**换掉。这一轮把十套框样落地，并让所有 `draw_user_window` 的窗口跟着走。

## 一、原作事实

- `gUserFrames[10]`（src/text_window_graphics.c:42）= `graphics/text_window/
  type1.png` … `type10.png`，每套是一张 **24x24** 的圆角框图 + 自己的 16 色调色板
  （`typeN.gbapal`）。
- 摆法是 `DrawTextBorderOuter`（src/text_window.c:107）：把图按 3x3 的 8x8 瓦片
  铺在窗口四周 —— 瓦片 0/1/2 在顶（左角、横条、右角），3/5 在左右竖条，6/7/8 在底，
  中间的瓦片 4 不用。窗口的像素矩形是 `(tilemapLeft, tilemapTop, width, height)`，
  框因此从 `cx-8, cy-8` 起、到 `cx+cw+7, cy+ch+7` 止 —— 最外圈的那一列/行在
  type1/type10 里是索引 0（透明），所以真机帧上框的最外 1px 是背景色。
- **十套的调色板并不相同**：type1 的就是标准窗调色板的框用一半（10 = 74,74,107、
  13 = 140,140,206、14 = 115,107,132、11 = 222,214,222、12 = 173,189,173、
  15 = 41,49,49），type10 换成一整套粉紫（10 = 231,206,239 …15 = 82,49,74），
  type2 的 10-14 是品红占位（该图只用到 1 和 15）。抽取时十份都要存。
- 素材是**一张 24 px 宽的 4bpp 图**：一行 12 字节，瓦片按列切。按"每瓦片 32 字节
  紧凑排"去读会错位（本轮踩过：框会读成斜纹）。

## 二、端口实现

- `assets/text_window/user_frames.bin`（10 x 288 字节）、`user_frame_pal.bin`
  （10 x 48 字节）与 `text_window_gen.rs` 的 `USER_FRAME_TILES` /
  `USER_FRAME_PALETTES`，由 `extract_text_window` 从参考仓库的 PNG 抽出。
- `battle::draw_user_window` 改成按瓦片画（`DrawTextBorderOuter` 的摆法），
  索引 0 不画；窗口自身的白底照旧填白（`FillWindowPixelBuffer` PIXEL_FILL(1)）。
  原先手写的"七圈环"实现（M462/M614 起量出来的）删除 —— type1 的渲染结果不变，
  但最外那 1px 现在正确地透出背景。
- 框型是**存档块里的全局**（原作 `gSaveBlock2Ptr->optionsWindowFrameType`，每个
  `DrawTextBorderOuter` 都会读）：端口放在 `battle::USER_FRAME_TYPE`
  （`AtomicU8`）+ `set_user_frame_type` / `user_frame_type`，于是背包 A 菜单、
  队伍、邮件、YES/NO 框等所有用 `draw_user_window` 的窗口一次跟上，不必改它们的
  签名。
- `FireRedGame.frame_type` 进存档（`SaveState::frame_type`，`serde(default)` 兼容
  旧档），载入时写回全局；菜单开着时逐帧从 `StartMenu.frame_type` 同步（一变就
  写全局，等于原作的即时重绘）。
- `StartMenu::option_frame_label()` = `format!("TYPE{:>2}", n)`（M637 的
  `STR_CONV_MODE_RIGHT_ALIGN, 2`）。

## 三、验证

- oracle 新场景 `option_menu` 全电池 32 场景：**29 pass + 3 个既有 needs_review
  （223 / 371 / 228 px，与 M637 前逐像素相同）**，无回归。
- 真机抽查（FRAME 行按 LEFT / 再 LEFT，即 TYPE 10 / TYPE 9）：与端口帧
  **0 px**（`/tmp/fd/rom_option_type10.png` vs `ours_option_type10.png`、
  `rom_option_type9.png` vs `ours_option_type9.png`）——框的图样、颜色、选中带、
  取值文字全中。
- 单测：`option_frame_row_switches_the_user_window_art`（行→全局→存档往返）、
  `user_window_frame_types_draw_different_art`（type1 与 type10 的框像素不同，
  且 type10 落的是它自己的粉紫）。
- `cargo test -p firered-app` 1112 通过（+2）；content regression 全过；
  playthrough 11/11。

## 四、遗留

1. 对话框（`menu_message.png` 的蓝框）、署名板、std 框都不是"玩家自选框"，
   与原作一致地不跟 FRAME 走 —— 无需处理，仅记录边界。
2. OPTION 屏进出的淡入淡出、菜单按键连发（JOY_REPT）仍见
   `docs/regression-m637/notes.md` 第四节。

## 五、文件

- `firered/tools/firered-asset-converter/convert.py`：`extract_text_window` 增十套
  框图与调色板；`write_text_window_gen` 发 `USER_FRAME_PALETTES`。
- `firered/assets/text_window/user_frames.bin`、`user_frame_pal.bin`
- `firered/crates/firered-data/src/text_window_gen.rs`、`src/save.rs`
- `firered/crates/firered-app/src/battle.rs`（`draw_user_window` / 全局 / 标签）、
  `src/game.rs`（`frame_type` 存档与同步 + 两条单测）
