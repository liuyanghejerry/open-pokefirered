# M827 — 开机链第二屏：GAME FREAK 标志那一段（`IntroCB_Init` → `…_RevealLogo`）

## 缺口

M826 做了版权页，后面照原作是 GAME FREAK 标志那一幕（`src/intro.c:1117-1265`）：黑场里
从屏幕中间张开一条 96px 的"戏院"窗口（`WIN1V` 从 0 长到 ±48），一颗星从右往左飞过并撒
下小闪光，随后名字的小闪光、大字闪光、"GAME FREAK inc." 的名字与鸟形标志淡入，最后
"PRESENTS" 出现、名字与标志淡出——再进开场电影。端口此前版权页之后直接进标题。

## 落地

- **素材**（converter 的 `extract_gf_scene`，跟版权页同一个 `--boot-only`）：
  `gf_bg.bin`（`bg.png` 经 `bg.bin` 的 32x20 图块表拼成 240x160）、`gf_text.bin`
  （"GAME FREAK inc."，144x16）、`gf_logo.bin`（鸟形标志 32x64）、`gf_presents.bin`
  （64x8 两半）、`gf_star.bin`（16x16）、`gf_sparkles_small.bin`（四个 8x8 帧）、
  `gf_sparkles_big.bin`（四个 32x32 帧）。
  - 一个真坑：`game_freak.png` 是 L 模式，**gbagfx 把亮度反过来映射**（255 → 索引 0，
    0 → 索引 15）——所以字身是白（15），字纸背景是索引 0，而索引 0 正是窗口的填充色
    （`FillWindowPixelBuffer(…, PIXEL_FILL(0))`）＝背景的深蓝，窗口因此"融进"背景。
    第一版没反过来，画出来是"白底蓝字"。
- **场景**（`firered_app::boot::GameFreakScene`）：按 ROM 的状态机逐拍实现——
  `Init`（2 帧）→ `OpenWindow`（每帧 +8 直到 ±48）→ `Star`（`MUS_GAME_FREAK` 那拍起
  星星，x 每帧 −6、y +1、`y2` 走 `gSineTable` 的正弦偏移，每 8 帧撒一颗小闪光，x < −8
  消失；30 帧后开名字小闪光的任务，90 帧后进 RevealName）→ `RevealName`（大闪光任务、
  40 帧、96 帧的 BG2 混合、50 帧）→ `RevealLogo`（32 帧的 OBJ 混合 → 标志进窗口 →
  PRESENTS → 90 帧 → 40 帧淡出 → `ResetSpriteData` → 20 帧）。
  - 闪光的 RNG 就是 ROM 的 `ISO_RANDOMIZE1`，种子 `354128453`，所以星尾那串小闪光是
    逐帧对得上的。
  - **`StartBlendTask` 是每两帧才走一步**（`Task_SmoothBlendLayers` 的 `tEvWhich`
    轮流推进 EvA/EvB，`src/menu2.c:609-631`）：48 步 = **96 帧**、16 步 = 32 帧、
    20 步 = 40 帧。第一版当成"帧数"，文字淡入快了一倍（420 帧时 ROM 还是半透明灰、
    端口已经全白）。
- **黑场那一段**：版权页淡出之后到窗口张开之间有 **38 帧**纯黑（ROM 的 `CB2_SetUpIntro`
  三个状态 + 各自的 DMA/`FreeTempTileDataBuffers` 等待 + `IntroCB_Init`），
  `BootPhase::Setup` 就是它；数字是**量出来的**——ROM 的窗口第一行落在第 200 帧。

## 验收：逐像素对 ROM

`scripts/boot_compare.py`（M826 那个）默认帧扩到开机链的四个点：

```
{"90": 0, "130": 0, "200": 0, "206": 0, "500": 0, "700": 0}   verdict: pass
```

- 90/130：版权页停留期（M826）；
- 200/206：窗口从 ±8 张到 ±48 的那两帧；
- 500/700：名字+标志完全淡入、PRESENTS 起来的时刻。

**六个帧零像素差**。带闪光的中间帧（340/380/420/460/540/580/620/660）残差
340–850 px，是闪光粒子本身的细节（见下）。

## 测试

- `boot.rs::the_logo_scene_runs_the_rom_beats`（新）：黑场 38 帧 → 窗口每帧 8px 张到
  ±48 → 星星入场且每帧 −6px → 名字闪光任务起来 → 整幕跑完把游戏交给标题。
- 版权页两条测试跟着 `Setup` 那一拍调整。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1244 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13** |
| `scripts/boot_compare.py` | **90/130/200/206/500/700 全部 0 px** |
| `scripts/verify_script_coverage.py` | 0 problems |

## 已知差异 / 下一步

- **闪光粒子的细节还差一点**：带闪光的帧残差 340–850 px（位置/帧号对不齐，不是缺元素）。
  下一步按 `SpriteCB_SparklesSmall_Star/Name`、`SpriteCB_SparklesBig` 逐帧核。
- **开场电影三幕还没有**（`IntroCB_Scene1/2/3`：草的近景 → 平移 → 耿鬼/尼多力诺那场
  打斗），所以现在这一幕演完直接交标题；`Root` 那个 enum 就是给它们留的位置。
- 标志那一幕的 `MUS_GAME_FREAK` 还没起（`firered_data::sfx` 里没有这条 id 常量，
  音频那条链要先补 id 表）。


## 追加（同一轮的收尾核实）

按像素把这一幕的后半段逐帧核了一遍，发现两件事并改掉：

1. **PRESENTS 在这个 ROM 里根本没有**。`GFScene_CreatePresentsSprite()` 是
   `#if REVISION >= 1`（src/intro.c:1247-1249），端口对照的是 1.0 USA 那版
   （`firered.sha1`，REVISION 0）。帧证据：第 660 帧 ROM 只剩淡出的字与标志、
   700 帧带子空着、720 帧直接进第一幕（草的近景）——中间没有任何 PRESENTS。
   端口的 `presents` 那一路删掉了（代码里留了出处与量测的注释）。
2. **闪光的两处小错**：名字闪光切到 LOOP 动画后我按"帧号 4..7"取图，超出了那张
   16x16 四帧表；LOOP 用的是同一组四帧（`sAnim_SparklesSmall_*`）。改掉后
   第 580/620 帧的残差从 341px 掉到 48px。

改完之后逐帧残差：**200/206/500/700 仍是 0**，580/620 = 48px，420/460/540 约
660–730px（闪光粒子细节），660/680 约 1300px（标志与文字淡出的最后一拍）。
下一步：闪光粒子的逐帧核对（`SpriteCB_SparklesSmall_Star/Name`、
`SpriteCB_SparklesBig`）与标志淡出的最后一拍，然后是开场电影三幕。
