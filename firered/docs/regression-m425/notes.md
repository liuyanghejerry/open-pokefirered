# M425 — 招式动画的特效背景（`changebg`/`fadetobg`/`restorebg`）

M424 接上了 `setalpha` 与 `invisible`/`visible`；剩下的一半是**特效背景**：
`fadetobg`/`changebg` 把 BG2 换成 `gBattleAnimBackgroundTable` 里的背景
（`LoadMoveBg`，src/battle_anim.c:1102），`restorebg` 换回场地背景。

## 素材：27 张背景（本轮新抽）

转换器新增 `extract_move_anim_bgs()`：

- 表来自 `src/data/battle_anim.h` 的 `gBattleAnimBackgroundTable`（每行
  `{image, palette, tilemap}`），索引值来自 `include/constants/battle_anim.h`
  的 `#define BG_*`（脚本里的参数就是这个值）；
- 三个符号指向的源文件从 `src/graphics.c` 的 `INCBIN` 行解析（`*.4bpp.lz` →
  `*.png`、`*.bin.lz` → `*.bin`、`*.gbapal.lz` → 同名 `*.pal`，缺 `.pal` 时用
  PNG 自带调色板）；
- 按 `png_tiles` + 32×32 屏幕条目 + 4bpp 调色板合成 **240×112 RGBA**
  （BG2 与场地同滚动，即消息框没盖住的那 112 行）；
- 输出 `assets/move_anim_bgs.bin`（27 × 107520 B）+ `move_anim_bgs.json`（id/偏移）。

`backgrounds_check.png` 是其中四张（Dark / Ghost / Psychic / Thunder）的拼图，
Psychic 的红紫锯齿、Thunder 的白云一眼可辨。

## 接线

- `move_anim.rs`：新增活状态 `bg: Option<u8>`——`fadetobg <id>`/`changebg <id>` 置位、
  `restorebg` 清空；`Task_FadeToBg` 的淡入淡出（16 级、18+18 帧）由既有的
  `bg_fade` 时间线换算成 0..16 的暗度，`bg_state()` 一并给出。
- `battle.rs`：绘制战场背景时，若动画层切了特效背景就画它（否则画场地），
  再按 `bg_state()` 的暗度把 112 行战场压暗——`changebg` 是硬切（暗度 0）。
- `firered-data`：`move_anim_bg(id)` 返回 240×112 的 RGBA 切片。

## 验证

- 新增测试：`bg_switch_and_fade_are_live_state`（`fadetobg` 置位且淡出、
  `restorebg` 复位、`changebg` 硬切）与 `move_anim_backgrounds_compose`
  （240×112×4、按 id 取到不同art、越界 id 返回 None）。
- 全套电池：687 测试全绿（app 533 + data 154）；visual oracle 九场景
  0/0/0/0/0/4/0/0/0（校准 3/3）；内容回归 11/11；playthrough m01–m05。

## 已知余量

- `monbg`/`clearmonbg` 的**图层**语义（把 battler 精灵搬到 BG 层，使特效可以画在
  它后面）还没做：现在所有特效精灵都画在两只宝可梦之上。
- `fadetobgfromset` 的多背景选择（单打取对手侧）与本轮一致，但仍未逐帧比对过。
