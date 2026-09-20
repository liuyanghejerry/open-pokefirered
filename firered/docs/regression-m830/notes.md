# M830 — 开机链的时钟校准：版权页的淡入淡出、白闪的混合公式、GF 窗的起点

## 这一轮查出的四件事

上一轮把第一幕的构图对齐后，`boot_compare` 的门控帧还剩几处对不上。逐帧量 ROM 的
**亮度曲线**（整屏亮度和）之后，四处都是"时钟/公式"级的错：

1. **版权页的淡入起点与时长**。这一版（`REVISION < 0xA`）的版权页是
   `((vu16*)PLTT)[0] = RGB_WHITEALPHA` + `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0,
   RGB_WHITEALPHA)`（src/intro.c:936-947）——**从白淡入**，而我此前写成从黑淡入。
   ROM 的实测：第 1–12 帧整屏纯白（`gMain.state` 的 0 号状态在装载），12–28 帧淡到
   画面，然后停到 154 帧。
2. **版权页的淡出是到黑**（`case 140` 的 `BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16,
   RGB_BLACK)`），和淡入的颜色无关。实测 ROM 的淡出是 **154→170**（我先前按 140 起，
   早了 14 帧——ROM 的 `gMain.state` 比绝对帧号滞后十四帧，就是它自己的开机与 state 0
   的装载）。
3. **白闪要按 `BlendPalette` 的 5 位公式**，不是 8 位线性插值。
   `n5 = c5 + (((31 - c5) * y) >> 4)`，再按 GBA 的展开 `(n5 << 3) | (n5 >> 2)`
   （src/blend_palette.c:5-20）。为此给 `game.rs` 补了 `apply_white_fade`（与既有的
   `apply_black_fade` 一对）。改之前中间那几帧整屏都在差（≈21k px），改完 716 帧直接
   归零。
4. **第一幕的白闪平台与步进**：`BeginNormalPaletteFade` 自己会先走一次 update，且
   `objPaletteToggle` 让**每隔一帧**才落一步——所以画面全白停 4 帧（ROM 的 708–711），
   之后每两帧掉 4 个单位（712/713 = 0.725、714/715 = 0.486、716/717 = 0.207、718 清）。
   端口的 `Scene1` 现在按这个走，`SCENE1_SETUP_FRAMES = 1`。

另外把版权页与 GF 场景之间的黑场（`CB2_SetUpIntro` 那一段）按实测校准成 24 帧，
ROM 的窗口第一行落在第 200 帧这件事对上了。

## 验收

`boot_compare` 的门控从十一帧扩到十三帧，新增版权页淡出的 158/170 两帧：

```
{"90":0, "130":0, "158":0, "170":0, "200":0, "206":0,
 "500":0, "700":0, "708":0, "710":0, "716":0, "728":0, "756":0}   verdict: pass
```

**十三帧零像素差**。整条链现在的对齐是：版权页 1–198 帧（含两端淡变）逐帧一致、
GF 窗口从 200 帧起逐帧一致、第一幕的白闪与草窗多帧一致。

## 还差的

- GF 幕里带闪光的帧仍有一点残差（210 帧 11px、240 帧 104px、300 帧 248px）——粒子
  细节，比之前小了一个数量级。
- 第一幕 720/732/740 三帧仍是 4.1–4.6k（草的六帧循环相位），748/752 两帧 20k
  （幕尾比 ROM 早约两帧）。
- 第二幕（平移 + 耿鬼/尼多力诺）与第三幕（打斗）还没做；开场音乐 id 表未补。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1245 passed / 0 failed / 5 ignored** |
| `cargo test -p firered-data --lib` | **310 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13** |
| `scripts/boot_compare.py` | **十三帧全 0 px** |
