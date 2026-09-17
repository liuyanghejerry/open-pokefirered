# M601 — 皮卡丘页的资产与量尺（渲染留下一轮）

开场的第三块屏（皮卡丘 3 页）先抽资产、量清楚，渲染下一轮做。

## 一、抽出来的（`convert.py::extract_intro_more` → `assets/intro/`）

| 资产 | 来源 | 说明 |
|---|---|---|
| `pika_bg.bin` | `bg_tiles.png` + `pikachu_intro/tilemap.bin` | 皮卡丘页的 BG1：共享背景瓦片（16x10）按 30x18 的 tilemap 铺在 **(0,2)**（`CopyToBgTilemapBufferRect(1, …, 0, 2, 30, 19)`，oak_speech.c:956），240x160 RGBA |
| `pikachu_body.bin` | `pikachu_intro/body.png` (32x64) | 身体（32x32 OAM，两帧动画） |
| `pikachu_ears.bin` | `pikachu_intro/ears.png` (32x32) | 耳朵（**32x16** OAM） |
| `pikachu_eyes.bin` | `pikachu_intro/eyes.png` (32x8) | 眼睛（**16x8** OAM，眨眼帧） |

## 二、量出来的

- **窗口**：`AddWindow(&sIntro_WindowTemplates[WIN_INTRO_TEXTBOX])` = **(1,4) 28x15** →
  224x120 px 在 (8,32)；`FillWindowPixelBuffer(…, PIXEL_FILL(0))` 后用
  `AddTextPrinterParameterized4(…, FONT_NORMAL, 3, 5, 1, 0, sTextColor_DarkGray, 0, …)`
  → **笔位 (3,5)**（屏幕 (11,37)），行距按 FONT_NORMAL 的 15。
- **面板底色**：窗口填的是**调色板 15 的 0 号**（intro 只把 64 色的共享背景调色板装进
  槽 0..3，槽 15 是这次场景自己留下的）——真机稳态值是 **(247,255,255)**（近白）。
- **顶部条**：`TopBarWindowPrintString(gText_ABUTTONNext_BBUTTONBack, 0, 1)`，
  真机稳态底色 **(0,123,198)**（亮蓝），文字是 "ⒶNEXT ⒷBACK"。
- **三块 sprite 的位置**（`CreatePikachuOrPlatformSprites` 的 PIKACHU 支：
  `CreateSprite(t, 16, 17, 2)` / `(16, 9, 3)` / `(24, 13, 1)`，坐标是**中心**）：
  身体左上 (0,1)、耳朵 (0,1)（32x16 → 中心 y 9 = 上边 1）、眼睛 (16,9)（16x8 → 中心 24,13）。
- **淡入淡出**：每页进出各一次 `BeginNormalPaletteFade`，所以抓稳态帧要避开淡入——
  本轮探针里 index 8 的连续四帧就是稳态（index 10 的四帧是 50% 淡出、index 11+ 全屏一色）。

## 三、验证

- BG1 抽取与真机稳态帧逐像素比：窗口/顶条/皮卡丘之外的区域全等（剩下的差异都落在
  皮卡丘 sprite 覆盖处）。
- app / data 套件（本轮只加了资产与常量，无行为改动）。
