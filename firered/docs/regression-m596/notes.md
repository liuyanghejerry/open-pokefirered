# M596 — 开场三屏的量尺：窗口模板、笔位、图层与美术清单（+ Oak 讲话先落上标准框）

方向不变：不推剧情，先把前期剧情用到的功能特性对齐、把底层机制建好。这一轮开始啃
**新游戏开场**（操作说明 6 屏 / 皮卡丘 3 屏 / Oak 讲话）——先把它量清楚，再把其中
**美术无关的那一半（Oak 讲话的标准文本框）**落上。

## 一、量出来的事实（都对着罗马数/源码核过）

| 屏 | 窗口 | 笔位 | 美术 |
|---|---|---|---|
| **Oak 讲话** | **window 0**（`WIN_INTRO_TEXTBOX` == 0 == 标准 26x4 野外窗，(2,15)） | 同野外框：(0,1)、行距 15、不加字距 | 背景 BG1 + Oak 立绘（BG2/G 层）+ 台座 |
| 操作说明 | 自己的模板：第 1 屏 (0,7) 30x4；第 2/3 屏 (6,3) 24x6 / (6,10) 24x4 / (6,15) 24x4 | (2,0) / (6,0)… | `bg_tiles` + `controls_guide_page_{2,3}.bin` 的按键图 |
| 皮卡丘页 | `AddWindow(&sIntro_WindowTemplates[WIN_INTRO_TEXTBOX])` = **(1,4) 28x15** | `(3,5)` | `pikachu_intro/tilemap.bin` + 皮卡丘身体/耳朵/眼睛三块 |

- **`WIN_INTRO_TEXTBOX` 就是 0**：`enum { WIN_INTRO_TEXTBOX, … }`（oak_speech.c:22-27）
  且 Oak 讲话走 `InitStandardTextBoxWindows()`（:754）——所以那 28x15 的模板**是皮卡丘页
  给自己新建的**（:960），不是 Oak 讲话的。真机像素也证实：Oak 讲话的框就在
  y 115..156（标准野外框的位置）✓，与野外场景同一个 `DrawDialogueFrame`。
- Oak 讲话的文本：`FONT_MALE`（拉丁美术）+ `TEXT_COLOR_DARK_GRAY / WHITE /
  LIGHT_GRAY`（:1129）——和野外消息同一套颜色。
- 背景：BG1 = `oak_speech_bg.4bpp`（10 个瓦片）+ `oak_speech_bg.bin`（640 项 = 32x20
  的 tilemap，只用 7 个瓦片 id）+ 调色板 `bg_tiles.gbapal`（BG 槽 0，
  `sOakSpeech_Background_Pals`，三屏共用，:119/757）。
- Oak 立绘：`oak/pic.png`（64x96，8bpp）+ `oak/pal.gbapal` → 载进 **BG 调色板 6**
  （`LoadTrainerPic(OAK_PIC, 0)`，:1984-1986）。
- 台座：`platform.png`（32x96 = 三张 32x32）+ `platform.gbapal`，
  三个 sprite（LEFT/MIDDLE/RIGHT，32x32，blend）。

## 二、这一轮落了什么

**Oak 讲话页改用标准文本框**：`IntroScene::oak_speech_start()`（操作说明的 `\f` 分段数
+ 皮卡丘 3 页）+ `draw_intro_standard_box` —— 同一个 `draw_field_message_frame`、
同一个窗口 (16,120) 208x32、同一个笔位 (0,1) 与 15 px 行距、同一套颜色。操作说明与
皮卡丘页暂时仍用手绘占位框（它们有自己的窗口与美术，见上表）。

真机对照（本地，`/tmp/fd`）：ROM 的 Oak 页（`intro_120.png`：两行，墨迹行 124..133 /
139..148）与端口同一页的墨迹行**完全一致**（笔位 121 / 136，行距 15）；框体区域
（y 115..156）与野外场景同一份已验证过的画法。剩下的差距是**背景**：ROM 是渐变背景
+ Oak 立绘 + 台座，端口还是深色底。

## 三、验证

- app 单测 / data 单测见下（本轮只改了开场渲染，无新 oracle 场景：开场要从新档跑
  ~6400 帧的 A 推进，**留给下一轮**做成 `intro_oak` 场景 —— 驱动器已经写好
  （`/tmp/fd/port_intro.py` 的探针：按 `intro.page` 停在 Oak 页）。
- 与 ROM 的像素对照按上面的行/框核过。

## 四、下一轮（开场三屏的剩余部分）

1. 抽 `assets/intro/`：`bg_tiles.gbapal` + `oak_speech_bg.{png,bin}`（BG1 背景）+
   `oak/pic.png`+`pal`（立绘）+ `platform.png`+`pal`（台座）→ `IntroScene` 按
   BG1 + 立绘 + 台座 + 标准框画 Oak 页。
2. 加 oracle 场景 `intro_oak`：ROM 侧用 setup 的 A 推进序列（146 次 + 尾巴）停在
   Oak 页第 1/2 屏，端口侧按 `intro.page` 停在同页；比较整屏。
3. 皮卡丘页（(1,4) 28x15 + (3,5) 笔位 + 皮卡丘美术）与操作说明 6 屏（按键图 +
   各自的窗口模板）——按同样的"先量再画"顺序。
