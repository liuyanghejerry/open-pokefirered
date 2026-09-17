# M637 — START 菜单的 OPTION 屏按原作实现（0 px）

M636 取证的真机帧现在有了对应的实现：`MenuState::Option` 从"深色面板 + 两行"
换成原作 `CB2_OptionsMenuFromStartMenu`（src/option_menu.c）的三窗口布局。
oracle 新场景 `option_menu` 与真机帧逐像素相等，全屏 0 px。

## 一、实现（crates/firered-app/src/battle.rs `StartMenu::draw_option_screen`）

- 背景全黑（三种窗口之外的字段在 OPTION 屏上是关掉的）；
- **顶部条**（bg2 (0,0) 30x2）：`PIXEL_FILL(15)` 的蓝 (0,123,198)，串
  `gText_PickSwitchCancel` = `{DPAD_UPDOWN}PICK {DPAD_LEFTRIGHT}SWITCH
  {A_BUTTON}{B_BUTTON}CANCEL`，右对齐在 **0xE4**（`OptionMenu_PickSwitchCancel`,
  :322 —— 不是命名屏的 `DISPLAY_WIDTH - 4`）；
- **标题窗**（bg1 (2,3) 26x2）：std 框 + 白底，"OPTION" 打在窗内 (8,1)，
  色用 DARK_GRAY/LIGHT_GRAY（`AddTextPrinterParameterized` 的默认色）；
- **列表窗**（bg0 (2,7) 26x12）：`draw_user_window`（玩家自选框），七行
  `sOptionMenuItemCounts` 全上；
- **选中行**：`UpdateSettingSelectionDisplay`（:593）把 WIN0 架在
  `13 * selection + 0x3A` 起的 14 行、x 16..224 上，`InitOptionMenuBg`（:253）
  的 `BLDCNT` = `TGT1_BG0 | BLEND | LIGHTEN`（0xC0 —— 原作把两个效果位或起来，
  实际是 **darken** 效果 3）配 `BLDY` = 2，于是列表窗里除该行外的 BG0 内容整体
  压暗一档；框（bg1）、标题（bg1）、顶条（bg2）不压。

## 二、这一轮量出来的原作细节

| 事实 | 出处 / 量法 |
|---|---|
| 行距 13 px，标签 x = 窗内 8（绝对 24） | 真机帧墨带 61/74/87/100/113/126/139；`LoadOptionMenuItemNames` 的 `(i*14 + 2) - i` |
| 取值 x = 窗内 0x82（绝对 146） | `BufferOptionMenuString` :463 |
| 标签墨 (99,99,99)/影 (214,214,206)，取值墨 **LIGHT_RED (255,189,115)**/影 **RED (231,8,8)** | 真机帧：`sOptionMenuTextColor` = {TRANSPARENT, LIGHT_RED, RED}（:163）—— 注意前景是浅红、影是纯红 |
| 顶部条图标在 keypad 图上分别是 A(0,4)、B(8,4)、D-pad↕(0,20)、D-pad↔(8,20)，8x8 墨块画在 y+4 | 逐像素对真机帧；图标像素值 3 = 浅灰、4 = 红（↕ 箭头尖），`DrawKeypadIcon` 直接把这些索引写进窗口（窗调色板 = `WINDOW_PALETTE`） |
| `BLDY=2` 的压暗：R 通道 `r - (r*2)/16`（先截断），G/B 通道 `g - ceil(g*2/16)` | mGBA 32 位通路的 `_darken` 把乘积按字段缩放后再与掩码，G/B 保留了小数、R 没有；真机帧的 (255,255,255)→(224,223,223)、(214,214,206)→(188,187,180)、(231,8,8)→(203,7,7) 等全部对上。**GBA 本体是 5 位运算**，会与这套值差 ±1；oracle 比的是 mGBA，故按 mGBA 落地，函数注释里写明了 |
| FRAME 行的取值是 `"TYPE"` + `ConvertIntToDecimalStringN(..., STR_CONV_MODE_RIGHT_ALIGN, 2)` | 枚举 `STR_CONV_MODE_RIGHT_ALIGN = 1`（include/string_util.h:9），所以 "TYPE 1"…"TYPE 9" 前导一个空格、"TYPE10" 没有。真机帧两态都拍到了（初始帧 1 在 x177，LEFT 后 10 在 x171） |
| UP/DOWN 七行**环绕**、LEFT/RIGHT 取值环绕 | `OptionMenu_ProcessInput` :399 |
| A 或 B 退出 | 同上（原作 A/B 都返回，退出后回到地面并保持 START 菜单打开） |

## 三、真机证据

- `docs/regression-m636/rom_option.png`（初始态，光标第 0 行）—— oracle 场景
  `option_menu` 与端口 **0 px**（`/tmp/vo-m637/report.json`）。
- 抽查 1：光标移到第 4 行（BUTTON MODE）后两侧 **0 px**（`/tmp/fd/rom_option_row4.png`
  vs `/tmp/fd/ours_option_row4.png`）—— 验证选中带随光标移动。
- 抽查 2：光标到 FRAME 行、按一次 LEFT（值 0 → 9，显示 "TYPE10"）后，**除窗体框型
  区域外 0 px**：原作在这一步会
  `LoadBgTiles(1, GetUserWindowGraphics(option[MENUITEM_FRAMETYPE])->tiles, ...)`
  （:379）当场换掉整个列表窗的**自选框图样**，端口只有一种框样 → 4195 px 差异全部
  落在 8..231 x 48..159 的框带上。**这是下一步的独立任务（见下）。**

## 四、遗留

1. **自选框型 1..10**：`graphics/text_window/type1.png` … `type10.png` 十套九宫格
   （原作由 `GetUserWindowGraphics(option[MENUITEM_FRAMETYPE])` 取）。端口目前只有
   一套（= 原作的 TYPE 1），改 FRAME 不会换样，且该设置存在存档里、影响全局窗口。
2. **进出场淡入淡出**：原作进 OPTION 走 `BeginNormalPaletteFade(PALETTES_ALL, 0,
   0x10, 0, RGB_BLACK)`（16 帧）、退出同理；端口是瞬切。oracle 场景等满了 180 帧，
   静态帧不受影响。
3. **按键连发（JOY_REPT）**：原作七个菜单的 UP/DOWN/LEFT/RIGHT 都是 JOY_REPT，
   端口一律 `is_just_pressed`。这是所有菜单共用的底层机制，值得单开一轮。
4. 其它 OPTION 取值（TEXT SPEED/BATTLE SCENE）已在端口内有对应行为；
   BATTLE STYLE / SOUND / BUTTON MODE 目前只落到字段。

## 五、文件

- `crates/firered-app/src/battle.rs`：`draw_option_screen`、`bldy2`、`option_step`、
  七个新选项字段、输入分支；
- `crates/firered-app/src/game.rs`：`draw_keypad_icon` 改成按 `WINDOW_PALETTE`
  取色（补上 3/4 号色）、新增 `draw_small_icon_text` / `small_icon_text_width`、
  `draw_std_tiles_window` 公开给 battle.rs；
- `scripts/visual_oracle.py`：新场景 `option_menu`（ROM 侧 `rom_option_menu_scene_lines`
  + 端口侧驱动）。
