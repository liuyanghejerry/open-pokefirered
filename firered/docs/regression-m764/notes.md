# M764 — Berry Crush 记录屏：前期 scope 的最后一条

M763 的笔记说前期 scope 只剩一条：华蓝市 5 号民居那块记录牌
（`CeruleanCity_House5_EventScript_BerryCrushRankings`）。它是这条量表的收尾。

## 一、原作怎么排的

那块牌（bg 事件 (3,1)）的脚本很短：`lockall` → `goto_if_questlog` →
`special ShowBerryCrushRankings` → `waitstate` → `releaseall` → `end`。

屏幕在 `Task_ShowBerryCrushRankings`（src/berry_crush.c:3095-3190）：

* `sWindowTemplate_BerryCrushRankings`（:545-554）：bg 0、(3, 4)、24x13 瓦片；
* 两行居中标题 "BERRY CRUSH"（y=2）与 "Pressing-Speed Rankings"（y=18）；
* 四行记录（y=42 + 14i，x=4）：左边 "{N} PLAYERS"（N = i+2），右边右对齐到 192px 的
  "{次数}.{百分秒} Times/sec."；
* **数据**：`gSaveBlock2Ptr->berryCrush.pressingSpeeds[4]`——高字节是按下次数
  （`ConvertIntToDecimalStringN(…, speed >> 8, RIGHT_ALIGN, 3)` 三位右对齐），低字节是
  一个时序位掩码，逐位按 `sPressingSpeedConversionTable`（:635-643，单位是亿分之一秒）
  加起来（`StringConvertIntToDecimalStringN(…, score / 1000000, LEADING_ZEROS, 2)`
  两位零填充）；
* A 或 B 关掉：`ScriptContext_Enable()` 让 `waitstate` 往下走（:3163-3168）。

## 二、端口这一轮改的

* 存档字段 `berry_pressing_speeds: [u16; 4]`（`SaveState`，`#[serde(default)]`）——
  只有 Berry Crush 会写它，而那是无线小游戏（M726 已记"端口不玩"），所以单机存档
  永远是零表，屏幕显示的正是"没玩过"的样子，与原作新存档一致；
* `berry_rankings` 屏幕状态 + `special ShowBerryCrushRankings`（与 `BedroomPC` 同一处
  接上 `ScriptWait::Overlay`，Overlay 的解除条件里也带上它）；
* 绘制 `draw_berry_rankings`：`draw_panel` + 端口自己的正文字体（`FONT_NORMAL_COPY_2`
  只是同一套字形的间距变体，文档里注明）；四行文字用 `berry_speed_row` 拼，排版规则
  照抄上面那三条；
* 输入：A 或 B 关掉（与 shop / PC 菜单同一条链）。

抽取器白名单加上 `ShowBerryCrushRankings`，重新生成资产：触发器表 473 → **474** 条可跑。

## 三、测试

新增 `the_berry_crush_rankings_screen_reads_the_saved_records`：

* 排版先单独钉住——`0x0000` → `"  0.00 Times/sec."`、`0x0500` → `"  5.00"`、
  `0x03A5` → `"  3.64"`（0xA5 的四个置位位分别是 50,000,000 + 12,500,000 +
  1,562,500 + 390,625 = 64,453,125 → 64 百分秒）；
* 再走真场景：记录牌在 (3,1)、玩家朝上按 A → 屏幕起来、脚本停在 `ScriptWait::Overlay`
  → 画一帧、窗口那一片面板色成片（>1000 像素）→ A 关掉 → 脚本收场。

## 四、电池

- `cargo test -p firered-app --lib`：**1211 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行：early-game **none missing（34 maps in scope, 4 hand-written）**、
  applymovement 1977 sites 0 missing、story_text 191 行 0 问题；`--calibrate` 4/4。

## 五、这一步之后

**前期 scope 的账已经平了**：34 张图里没有"缺的脚本"，剩下的 4 条手写是端口自己选的路
（博物馆向导、化石那对的特效走位等，各自在笔记里记过理由）。后面按队列走非前期的部分：

1. `cleartrainerflag`（补上之后 `PokemonLeague_HallOfFame_OnFrame` 可跑，殿堂那段回语料）；
2. `Route20` 的碎岩重置（补 `FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT` 同步 + 定
   `boulder_moves` 归属）；
3. 交互分支里剩下的手写体（`M750` 那张表在前期之外还有条目）；
4. 音频中间档（每样本 5–6 bit 自适应差分 + 2.7–3.2 倍率）与 Elite Four / Champion 的
   mugshot。
