# M593 — 野外对话框：原作自己的框体、笔位与下箭头（+ 多行重叠的根治）

用户报的三件事里，"地图边缘之外的动态 tile" 已经在上一轮单独修掉（提交 `01de59d`）；
这一轮把剩下的两件做完：**普通对话文本框的样式** 与 **对话下箭头**。
两件都不是调参——端口从来没画过原作的那套美术：它的野外框是手绘近似
（`bg = 0xF8F8F8` 的方框加 `border = 0x606060` 的 1px 边），下箭头是框右下角一个
手绘三角形（固定位置 `(SCREEN_W-14, SCREEN_H-10)`）。

修法就是照原作：**把 `menu_message` 的框体瓦片抽出来按 `WindowFunc_DrawDialogueFrame`
铺**，**把 `down_arrows` 的相位抽出来按打印机的笔位贴**。顺路修掉一个更严重的
问题：**多行页面全画在同一行上**（`pen_y` 从不随行走，两行文字互相叠印）。

## 一、原作配方（全部从 ROM 像素量出来，不是照反编译源码抄的）

| 项 | 值 | 出处 / 量法 |
|---|---|---|
| 窗口模板 | bg 0，tilemap (2,15)，26x4 格 = 208x32 px，屏幕 (16,120) | `src/new_menu_helpers.c:34`（`sStandardTextBox_WindowTemplates[0]`） |
| 框体 | 30x6 格，从 (0,14) 起（屏幕 x 0..239，y 112..159） | `WindowFunc_DrawDialogueFrame`（`src/new_menu_helpers.c:520`） |
| 框体美术 | `graphics/text_window/menu_message.png`（48x24 = 18 个 8x8 4bpp 瓦片） | `LoadStdWindowFrameGfx`（:450）→ `LoadMenuMessageWindowGfx` |
| 调色板 | `stdpal_0.pal` —— 端口已有的 `text_codes::WINDOW_PALETTE` | `GetTextWindowPalette(0)` |
| 文本笔位 | 窗口内 (0, 1)：屏幕 (16,121) | 量：`M`/`A`/`T` 的字形墨迹都从 cell 第 3 行起（`latin_normal`），贴到屏幕上反推 |
| 行距 | **15 px** | 量：两行笔位 121 → 136；`\l` 滚动前后差也是 15 px（同一常量） |
| 字距 | **不加** `letterSpacing` | 量：TV 第二行 33 字符收在窗口 x=184，正是宽度表之和；`RenderText` 只对日文加 `letterSpacing`（`src/text.c:840-856`，`japanese` 分支之外只加 `width`） |
| 下箭头 | `graphics/fonts/down_arrows.png` 的 10x12 矩形，源 x = 0/16/32/16，每 8 帧一相位 | `TextPrinterDrawDownArrow`（`src/text.c:471-518`，`CURSOR_DELAY` = 8）——**贴打印机的当前笔位**，不是框角 |

### 框体瓦片的排布：反编译源码与 ROM 不一致（以 ROM 为准）

反编译的 `WindowFunc_DrawDialogueFrame` 把"收口"瓦片（5/6/8/9 的 V 翻转）放在
倒数第二行、直边瓦片（10..13 的 V 翻转）放在最后一行；ROM 的实际像素是**反过来**
的：直边在 16/17 行，收口在最后一行 18。因为 10..13 四个瓦片本身上下对称，两者只差
那一行收口的位置——用 8x8 整块匹配（含透明像素：ROM 那里露的是地图）判定
(0,18) 只能是 `V(5)`、(0,17) 只能是 `10`，没有歧义。端口按 ROM 的排布实现。

## 二、改了什么

1. **框体**：`crates/firered-app/src/game.rs::draw_field_message_frame`（新）按上表
   铺 30x6 格；索引 0 透明（地图透出来），颜色走 `WINDOW_PALETTE`。
   资产来自 `tools/firered-asset-converter/convert.py::extract_text_window` →
   `assets/text_window/{frame,down_arrows}.bin` + 生成的
   `crates/firered-data/src/text_window_gen.rs`（两张表都是原始 4bpp 位图）。
2. **文本几何**：窗口 (16,120) 208x32；笔位 (0,1) + 每行 15 px；**不加字距**；
   每行 `pen_y = 1 - scroll_px + row*15`（顺手根治多行重叠）。
3. **下箭头**：`draw_down_arrow`（新）按 `sDownArrowYCoords` 取相位，贴
   **打印机停下的笔位**；`Dialogue::wait_frames` 是它的相位钟。
4. **文本**：TV 的台词 `...I better go, too.` → `…I better go, too.`（原作是省略号
   字符，端口之前写成了三个点）。

## 三、验证

新 oracle 场景 `field_dialogue`（第 22 个）：ROM 从 `house_1f.ss1` 绕过桌子走到 TV
前 (6,2)，按一次 A，等 400 帧停在 `\l` 的等待处（两行已打完、下箭头亮着）；
端口 warp 到同一格、同样的输入。箭头有相位，场景一次抓 32 帧（整整一轮）交给比较端
dock 相位（`ANIMATED_SCENES`）。

结果：**0 px**（`/tmp/vo-m593b`，wall 116.0s，`phase_frame` 5）。全电池 22 个场景
**20 个 0 px**，另有 `summary_flip` 26 px（pass）与两条招式动画 223/371 px
（既有缺口，与本轮无关）；校准 3/3。一轮 32 帧里 16 帧与原作完全相同，另外 16 帧只差
下箭头的相位（29 px，全在箭头自己的 10x6 墨迹里）。

内容回归 **23/23**（`/tmp/m593-content`，17.7s）。

连续流程（playthrough）**pass**：11/11 里程碑（m01–m09 + m11 + m10）、**553** 场战斗、
10 次白屏、wall **500.7s** —— 与本轮之前逐项一致（`docs/regression-m593/playthrough_report.json`；
报告里 `engine_commit` 写的是 `01de59d`，因为那一趟二进制在提交前就已构建，行为与
本轮提交一致）。

单测：`the_field_box_is_the_roms_dialogue_frame` 把框体的九个位置、笔位与箭头钉在
不依赖 ROM 的断言上（`menu_message` 的 `ffff`/`cc` 行落在 y 115..117、侧边柱、
窗口从 x=16 起、箭头 10x12 的第一行墨迹）；`the_window_codes_move_the_pen_and_wipe_spans`、
`the_highlight_code_paints_the_glyph_cells` 等按新几何更新了坐标。
app **1087** / data **271**。

## 四、踩到并记下来的两个坑

- **框体是"位图"不是"瓦片数组"**：`menu_message.png` 48 px 宽，gbagfx 的 4bpp 是
  行连续的——同一行相邻瓦片的行是交错的。第一版按 `tile*32 + y*4` 取，画出来是一张
  错位的马赛克（oracle 场景抓个正着）。
- **场景必须放在自己的 server 里**：`field_dialogue` 排在 battle 块之后，共享 server
  那时正卡在战斗里 —— warp 落回地图了，但输入全进了战斗菜单，抓回来的是战斗画面。
  它现在和 `battle_intro` / `mail_read_text` / `double_battle` 一样单独起进程。

## 五、留着没做的

- **signpost 框型**（`msgbox …, MSGBOX_SIGN` 走 `signpost.png` + `stdpal_1`）没做：
  端口的 `Dialogue` 不区分"招牌"与"对话"，而 `field_dialogue` 场景用的 TV 是普通
  `msgbox`（用 `menu_message` 框），所以本轮的像素证据只覆盖后者。
- **开场（Oak 讲话 / 操作说明 / 皮卡丘页）的框**没动：那几屏在 ROM 里各有自己的窗口
  模板（`sControlsGuide_WindowTemplate_Page1` (0,7) 30x4、`Page2` 的 (6,3)/(6,15)…，
  oak_speech.c:178-230），文本笔位也逐屏不同（(2,0)/(6,0)/(3,5)）。`IntroScene` 现在是
  一个固定布局的手绘框，改成原作需要逐屏模板 + ROM 像素验证，留作后话。
- 用户报的第三件（地图边缘之外的动态 tile）已在 `01de59d` 修掉。
