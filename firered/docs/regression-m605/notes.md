# M605 — 皮卡丘三页整屏 0 px（文本原串 / 调色板 5bit / 闪烁箭头）

三页皮卡丘（含动画帧、闪烁箭头、顶条、整段文本）与真机逐像素相同：全屏 240x160 **0 px**。

## 一、皮卡丘页的文本 = ROM 原串（三页）

`gPikachuIntro_Text_Page1..3`（data/text/new_game_intro.inc:161-190）。关键：段间是**空行**
（`\n\n`），不是 `\p` —— 28x15 的大框一屏装得下 3+空+4 行。端口原来按操作说明那套写成了
`\p`，于是每页被切成两个子页。

- **行距 14**：`AddTextPrinterParameterized4(…, FONT_NORMAL, 3, 5, 1, 0, …)`（oak_speech.c:967）
  的 lineSpacing = 0，FONT_NORMAL 的 `maxLetterHeight` = 14；野外框那套是 15
  （真机行首 40, 54, 68, 96, 110, 124, 138 实测）。
- **空行要走笔位**：原来 `if take == 0 { break }` 让空行把后半段整段吃掉 —— 这一条就是框内
  4190 px 差异的主因。

## 二、`WINDOW_PALETTE` / `SIGNPOST_PALETTE` 的 5bit 展开

`graphics/text_window/stdpal_0.pal`、`stdpal_1.pal` 是 JASC（8 bit 近似），硬件回读是
`(v5<<3)|(v5>>2)`：两张表原来直接用 JASC 值，16 项里 12 项差 1（DARK_GRAY 98→**99**、
LIGHT_GRAY 213,213,205→**214,214,206**、RED 230→**231**、BLUE 49,82,205→**49,82,206**…）。
两张表现在都是硬件值，intro 的两条绘制路径改走 `text_window_ink()` / `text_window_shadow()`
与表同源。

这不只影响皮卡丘页：所有对话框文本、招牌、菜单的 8 bit 值都低 1（oracle 比较前量化到 5 bit，
所以从来没见过；8 bit 逐像素比才暴露）。9 条测试里写死的 98/213/205 等改成读表。

## 三、皮卡丘页的闪烁箭头（sprite 版，与野外框不同）

- `CreateTextCursorSprite(0, 226, 145, 0, 0)`（oak_speech.c:968）：**16x16 OBJ**，坐标是中心
  → 单元左上 (221,141)。
- `SpriteCB_TextCursor`（text.c:1305-1340）**不改帧**，只改 `y2`：0,1,2,1 每 `CURSOR_DELAY`
  = 8 帧一步；创建时 `sDelay = 8`，所以第一拍只倒计时、前 16 帧停在 0 →
  `text_cursor_y2(frames)`。
- 图与野外框那张 `down_arrows` 的 0 相位是同一张（真机逐像素比过）。

## 四、顶条

- 第 1 页只印 `gText_ABUTTONNext`（"ⒶNEXT"），2/3 页才加 "ⒷBACK"。
- 字母的墨迹比按钮图标高一行：ROM 的 "NEXT" 白字在 5..11、阴影在 12，图标占 5..12
  → 字母画在 y = 1、图标 y = 2。

## 五、验证

真机帧：`/tmp/fd/probe_pages.txt`（与 oracle setup 同款 drive，每轮 `shot`，i=7/8/9 = 皮卡丘三页）。
端口：`/tmp/fd/port_pika5.py`（等到每页打字机走完 `shown` 稳定，再逐帧抓，元数据带相位）。

| 页 | 真机帧 | 全屏差异 |
|---|---|---|
| 皮卡丘 1 | i07 | **0 px** |
| 皮卡丘 2 | i08 | **0 px** |
| 皮卡丘 3 | i09 | **0 px** |

单测：`the_pikachu_page_prints_both_paragraphs`（两段都印、行首 40/54/68/96/110/124/138）、
`the_text_cursor_bobs_on_its_own_clock`（0,0,0,1,1,2,2,1,1,0,0,1）。

app **1102 通过 / 5 忽略**，data 271 通过；oracle 全电池与 M604 基线一致：22/25 场景 0 px，
`summary_flip` 26 px（pass），唯二 `needs_review` 仍是既有的两条招式动画（223 / 371 px）。

## 六、还没做（下一轮）

- **oracle 场景 `intro_pikachu`**：setup drive 在 `i == 7` 存一份 savestate 即可，端口侧
  等 `intro.page == 7` 且 `shown` 稳定后抓 32 帧让比较器停相位 —— 三页已 0 px，加得上。
- **页面淡入淡出**：进第 1 页 `BeginNormalPaletteFade(PALETTES_ALL, 2, 16, 0, 0)`（8 帧）；
  翻页是 BLDCNT `TGT1_BG0|alpha|TGT2_BG1` + BLDALPHA 交叉淡化，`tBlendTarget` 每帧 ±2
  （进出各 8 帧）。这三页现在只在稳态帧上对齐过。
- **打字机分页**：操作说明的 7 屏（端口把 ROM 的 3 页摊成了 7 屏占位）与 Oak 页的 `\p`
  停车（ROM 每处 `\p` 等 A；端口目前一次印完整页）。皮卡丘页没有 `\p`，不受影响。
