# M606 — 皮卡丘页进 oracle（第 26 个场景）

三页皮卡丘的像素对齐（M604/M605）现在有了回归网：`intro_pikachu` 是第 26 个场景，
真机一张稳态帧对端口 32 帧窗口，**0 px / phase 0**，校准 3/3。

## 一、ROM 侧：setup drive 多存一份 savestate

`rom_setup_states` 的那 146 轮 `hold A 4; wait 40` 里，**第 7 轮**正好落在皮卡丘第 1 页
（前 7 页是操作说明的 7 屏占位：`i=0..4` 是说明页、`i=5` 转场黑帧、`i=6` 淡入中、
`i=7/8/9` 是三页皮卡丘，探针 `/tmp/fd/probe_pages.txt` 逐轮 `shot` 实测）。这一轮
`save states/intro_pikachu.ss1`：`save` 不消耗模拟帧，后面的 savestate 不受影响。

场景脚本与 `intro_oak` 同款：`load` + `wait 30` + `shot`（一张稳态帧就够，
相位由端口侧的 32 帧窗口去停）。

## 二、端口侧：等打字机走完再抓

皮卡丘第 1 页有 223 个字，端口 4 帧/字 → 约 900 帧。驱动里**不能**用 A 快进：页 7 上
A 在「还没印完」时是快进、在「印完了」时就是翻页，两者只差一帧 —— 所以采用
「先按 A 走到 `intro.page == 7`，然后停下等 `shown` 连续 8 帧不变」。

抓 32 帧（`ANIMATED_FRAMES`）：身体每 30 帧翻一次、箭头每 8 帧一步、耳朵/眼睛在这一段
都停在第 0 帧 —— 任何 ROM 相位都能在窗口里找到同相的一帧，比较器挑差异最小的那帧。

## 三、验证

```
python3 scripts/visual_oracle.py --strict --scenes bedroom,intro_pikachu --output /tmp/vo-pika
  [compare] intro_pikachu: 0.0% (0px) offset=[0,0] bbox=None -> pass   (phase_frame 0)
```
真机帧自查：左上角 585 个皮卡丘色像素、顶条 (0,123,198)、框内墨色 (99,99,99)、
箭头 (231,8,8) —— 确实是那一页，不是黑帧或别的转场帧。

全电池（26 场景）与 M605 基线一致：0 px 场景 23 个（新增 `intro_pikachu`），
`summary_flip` 26 px（pass），两条招式动画照旧 `needs_review`（223 / 371 px）。

## 四、下一轮

- **M607 页面淡入淡出**：进第 1 页 `BeginNormalPaletteFade(PALETTES_ALL, 2, 16, 0, 0)`
  （8 帧，整屏调色板乘性淡入）；翻页是 BLDCNT `TGT1_BG0|alpha|TGT2_BG1` + BLDALPHA
  `tBlendTarget` 每帧 ±2 的交叉淡化（进出各 8 帧）—— 现在只对齐了稳态帧。
- 之后：操作说明 3 页的美术（三窗口 + `controls_guide_page_2/3.bin`）、打字机分页
  （`\p` 停车）、命名屏、YES/NO 框、地图名横幅。
