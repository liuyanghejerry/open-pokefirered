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

---

# M597 — 落上 Oak 页的整屏（背景 + 立绘 + 台座）

M596 量好之后，这一轮把 Oak 讲话页的**美术**落上并逐像素对上真机。

## 一、抽了什么（`tools/firered-asset-converter/convert.py::extract_intro`）

| 资产 | 来源 | 说明 |
|---|---|---|
| `assets/intro/oak_bg.bin` | `oak_speech_bg.png` + `oak_speech_bg.bin` | 10 个瓦片按 640 项 tilemap（32x20）铺成 **240x160 RGBA**，调色板用 PNG 内嵌的那份（= `bg_tiles.gbapal`，三屏共用，源码里是 INCBIN，checkout 只有 PNG） |
| `assets/intro/oak_pic.bin` | `oak/pic.png` | 64x96 **8bpp** 立绘 → RGBA（第一版只取了前 16 色，颜色全错，比对时才发现） |
| `assets/intro/platform.bin` | `platform.png` | 32x96 = **三张 32x32**（左/中/右），4bpp → RGBA |

生成常量在 `crates/firered-data/src/intro_gen.rs`。

## 二、`IntroScene` 的 Oak 页现在这么画

```
背景 (oak_bg) → 台座三片 (72 + 32i, 96) → 立绘 (88, 16) → 标准文本框 → 文本
```

- 台座位置的出处：`CreatePikachuOrPlatformSprites`（oak_speech.c）
  `CreateSprite(template, i * 32 + 88, 112, 1)` —— 32x32 OAM 的 (x,y) 是**中心**，
  所以左上角是 (72 + 32i, 96)。
- **顺序不能反**：台座是 OBJ priority 2、立绘是 BG2 priority 1 —— GBA 里数字小的
  在前面，所以立绘的脚**压在台座上**（先画台座再画立绘）。
- 立绘位置：真机上立绘自身的不透明区 (5,7) 落在屏幕 (93,23)，反推 64x96 单元的
  原点是 (88,16)。

## 三、逐像素结果（对照 ROM 的 Oak 页 `intro_030`）

| 区域 | 差异 |
|---|---|
| 整块上半屏（背景 + 立绘 + 台座，240x112 = **26880 px**） | **0 px** |
| 框体（窗口外，三圈） | 42 px —— 全在窗口右缘 x 224..231，**页面文本不同**造成（见下） |
| 窗口内文本 | 1616 px —— **页面切分不同**（端口把 Oak 讲话多段并成一页，ROM 是逐段一页） |

## 四、这一轮的第二个发现：**开场文本多加了 1px 字距**（已修）

拿同一页（`gOakSpeech_Text_WelcomeToTheWorld` 的最后一段，"People affectionately
refer to me / as the POKéMON PROFESSOR."）与真机逐像素比：

| | 第 1 行的墨迹范围 |
|---|---|
| ROM（`oak_028/029`） | x 16..**200** |
| 端口（修前） | x 16..**232** |

差的正是"每个字形多 1 px"：开场文本框走的是 `battle::draw_text_shadow`，它写死了
`letter_spacing = 1`（那是**野外**框的设定），而 `RenderText` 只对**日文**加
letterSpacing（src/text.c:840-856）——和 M593 修野外框时同一条规则。改用
`draw_text_shadow_ls(…, 0)` 后两端都是 x 16..200 ✓。

**页面切分其实是吻合的**：端口 `page_texts()` 把每段 `\p` 交给 `Dialogue` 的
分页器，得到的正是 ROM 那些段落（我先前判"切分不同"是因为拿端口第 10 页去比 ROM
的 `This world…` 页 —— 配错了页）。修完字距后：框体之外的上半屏 **26880 px 全等**、
第 1 行字带 **3120 px 全等（0 px）**。

## 五、下一轮

1. `intro_oak` oracle 场景：ROM 侧用 setup 的 A 推进序列停在某页，端口按
   `intro.page` 停在同页 → 整屏比较（含命名屏与"Let's go"页）。
2. `intro_oak` oracle 场景：ROM 侧用 setup 的 A 推进序列停在某页，端口按
   `intro.page` 停在同页 → 整屏比较。
3. 皮卡丘页与操作说明 6 屏（各自的窗口/笔位/美术，清单在 M596 那节）。
