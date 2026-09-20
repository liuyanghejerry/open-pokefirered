# M832 — 开场电影第二幕：森林平移 + 耿鬼/尼多力诺的远景与特写

第一幕（705–759）上一轮已经逐帧归零；这一轮做第二幕（`IntroCB_Scene2`，756–895）：
远景的森林/前景草木对向平移、两只宝可梦的精灵，然后是两张特写的对向平移，直到交打斗幕
的白擦。**除了一帧（832）之外全部逐帧零像素差**。

## 一、素材：三块配色 + 一次 5 位量化

`scene_2/bg.pal` 不是一块调色板而是**三块**（48 色）：

```
LoadPalette(sScene2_Bg_Pal, BG_PLTT_ID(1), sizeof(sScene2_Bg_Pal));   // 填 BG 槽 1、2、3
```

对应 tilemap 里 bank 1/2/3 的图块；bank 0 仍是 GF 幕留下的那块底色调色板（背景色），
bank 5/6 分别是 `gengar.pal` 与 `nidorino_close.pal`（slot 5/6）。所以
`extract_scene2()` 按条目里的 bank 逐块取色，并把每个 8 位色按构建流程
（`gbagfx` 截断到 5 位、LCD 再展开回 8 位）折算——这一条是实测出来的：`.pal` 里的
213 在 ROM 上显示成 214。

图层都是「整张地图」尺寸（256 宽 × 256/512 高），平移会**环绕**，所以端口加了
`blit_wrapped()`（两轴取模）；远景的两只宝可梦是 64×64 的 OBJ，`blit_sprite()` 按
`CreateSprite` 的中心点落位（Gengar (72,80)、Nidorino (168,80)）。

## 二、时钟：三条测出来的偏移

对着 ROM 逐帧量（亮度曲线 + 5 位白闪公式反解 + 合成器拟合），第二幕的骨架是：

| 帧 | 事件 |
|---|---|
| 756–759 | 全白（第一幕白擦延续 + 本幕 `BlendPalettes(ALL & ~1, 16, RGB_WHITE)`）|
| 758 | 森林/草木开始平移（`0xE0` 与 `0x110` 每帧）|
| 760/762/764/766 | 白闪每两帧掉 4 个单位 |
| 766 | 画面清 |
| 832 | 切特写（背景下移到地图下半、草木隐、两张特写显）|
| 833 | 特写开始平移（Gengar +0x20、Nidorino -0x24 每帧）|
| 895 | 白擦交第三幕 |

端口因此有三处偏移量：远近平移领先一帧（`SCENE2_PAN_DELAY=1`，寄存器写是缓冲的）、
远景相位时钟从进入后的第 6 帧起（`SCENE2_FADE_TAIL=6`）、特写相位另有一段尾部
（`SCENE2_CUT_TAIL=3`，即原作 `case 5` 的 DMA 等待与显隐各占一帧）。

## 三、OBJ 调色板慢半拍

白闪那几帧一开始差 3.4k：ROM 的**精灵**比背景晚一帧掉档。原因是
`UpdateNormalPaletteFade` 的 `objPaletteToggle`——同一次调用只写一半：偶数次写 BG
各槽、奇数次写 OBJ 各槽，所以精灵的调色板永远落后背景**一次调用**（也就是晚一帧），
`PALETTES_ALL & ~1` 同时包含 BG 与 OBJ。端口给 `Scene2` 加了 `white_obj`：每帧开头
取上一帧的 `white`（`self.white_obj = self.white`），精灵用 `white_obj` 调色、背景用
`white`。改完白闪的奇偶帧、以及清屏后的那一帧全部归零。

## 四、还差的一帧

**832** 那一帧仍是 3.4k 残差：ROM 此时正在把特写的 tilemap 拷进 VRAM
（`case 5` 的 `IsDma3ManagerBusyWithBgCopy()` 等待窗口），画面上是**拷贝一半**的状态
（同一只耿鬼出现在两个纵向偏移上）。端口不模拟搬运顺序，这一帧画的是搬运完成的构图。
这是本幕唯一未对齐的帧。

## 验收

`boot_compare` 门控从十九帧扩到**三十帧**（新增 760/766/780/800/820/830/833/850/880/894）：

```
{"90":0,"130":0,"158":0,"170":0,"200":0,"206":0,"500":0,"700":0,
 "705":0,"708":0,"712":0,"716":0,"722":0,"728":0,"740":0,"745":0,"750":0,"755":0,"759":0,
 "760":0,"766":0,"780":0,"800":0,"820":0,"830":0,"833":0,"850":0,"880":0,"894":0}   verdict: pass
```

三十帧全 0 px。另做了 **756–896 的逐帧扫描**：140 帧里只有 832 一帧非零（上面那条
DMA 瞬态），其余全 0 px。

单元测试新增 `the_second_shot_runs_the_rom_beats`：按帧号断言白闪各级、平移起点、
切特写与交幕帧。

## 还差的

- 第三幕（打斗：`IntroCB_Scene3_Entrance` / `_Fight`，含 swipe、recoil_dust 与
  尼多力诺的叫喊/跳跃/攻击动画）还没做；`Root` 里第二幕演完仍直接交标题。
  下一轮开工前已经摸清的部分（帧号与结构都对着 ROM 核过）：

  * 图层：`BG_SCENE3_GENGAR` 其实是 **BG0**（枚举从 0 起），`BG_SCENE3_BACKGROUND`
    是 BG1——所以窗口里写的是"BG1 | OBJ，清掉 BG0"，即**藏的是耿鬼层**、森林与精灵照常。
  * 两层的优先级：耿鬼层 0（在前）、森林 1；`sBgTemplates_Scene3` 的 screenSize 分别是
    2（耿鬼，256×512）与 0（森林，256×256，地图只有 32×20）。
  * 窗口：`WIN0V` = 32..128（band）、`WIN0H` = 0..120（左半），`WININ` 加上 BG1|OBJ、
    清掉 BG0；耿鬼层的 X 从 0x1800 起每帧 +0x400，到了 0x8000（约 923 帧）就
    `ClearGpuRegBits(DISPCNT, WIN0_ON)`，到 0xEF00 停（约 952 帧）。
    实测 900 帧：左半只有森林 + 走进来的尼多力诺，耿鬼层只在右半可见；
    952 帧 WIN0 已关，耿鬼铺满全屏——与上面完全自洽。
  * 入口的三个 task/精灵：`Scene3_Task_GengarBounce`（每 30 帧在 `tState<<15` 与
    0x1F000 之间切耿鬼层的 Y）、`Scene3_CreateNidorinoSprite` +
    `Scene3_StartNidorinoEntrance(0, 180, 52)`（x 从 0 走到 180，40 帧后每帧减速 1，
    16 倍定点）、`Scene3_CreateGrassSprite`（入口第 16 帧创建，296→52 每帧 5 px，
    到 52 之后把背景滚动从 0x400 降到 0x20 并继续滑出屏幕）。
  * 素材：`scene_3/bg.png`+`bg.bin`（256×160）、`gengar_anim.png`+`bin`（256×512）、
    `nidorino.png`（64×320 = 5 帧 64×64，入口用第 0 帧）、`grass.png`（64×64）、
    以及第四幕才用到的 `swipe.png`（32×160）与 `recoil_dust.png`（16×64）。
- 开场音乐 id 表（`MUS_GAME_FREAK` / `MUS_INTRO_FIGHT`）未补。
- GF 幕里带闪光的帧仍有小残差（210 帧 11px、240 帧 104px、300 帧 248px）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1246 passed / 0 failed / 5 ignored** |
| `cargo test -p firered-data --lib` | **310 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13** |
| `scripts/boot_compare.py` | **三十帧全 0 px** |
