# M412 — 玩家背影图（开场，含滑入）

原作开场画的是**训练家背影图**而不是宝可梦：`BattleIntroDrawTrainersOrMonsSprites`
对玩家侧（B_POSITION_PLAYER_LEFT）一律 `EmitDrawTrainerPic`，宝可梦是"送出"时才用
`LoadBattleMonGfxAndAnimate` 顶替它。Safari 战里玩家的 battler 数据会被清零
（同函数里的 `BATTLE_TYPE_SAFARI` 分支），**永远没有宝可梦出场**，背影图一直留着。

## 原作参数（src/battle_controller_player.c `PlayerHandleDrawTrainerPic`）

```c
xPos = 80;                                              // 单打
CreateSprite(&gMultiuseSpriteTemplate, xPos, (8 - gTrainerBackPicCoords[id].size) * 4 + 80, ...);
gSprites[...].x2 = DISPLAY_WIDTH;   // 240，从右侧滑入
gSprites[...].data[0] = -2;         // SpriteCB_TrainerSlideIn：每帧 x2 -= 2
callback = SpriteCB_TrainerSlideIn;
```
⇒ 单打：精灵中心 (80,80)（size 8 ⇒ y = (8-8)*4+80 = 80），64x64 的中心到角矢量
(-32,-32) ⇒ **美术左上 (48,48)**；滑入 240px / 2px 每帧 = **120 帧**。
背影图资源 `gTrainerBackPicTable`：两人（Red/Leaf）各 64x320（5 帧：待机 + 投球
动画），战斗画**第 0 帧**。

## 验证（ROM 开场帧逐像素）

用模板匹配把 `red_back_pic.png` 第 0 帧滑过抓来的 ROM 开场帧
（docs/regression-m408/rom_intro.png）：
**最佳偏移正好 (48,48)，221/221 个采样像素全部命中** ✓；实现后再对同一区域做整帧
比对：**0 px 差异**（`back_pic_compare.png` 是两侧该区域的并排放大图）。

## 实现

- `convert.py` 新增 `extract_trainer_back_pics`：Red/Leaf 的 64x64 第 0 帧 →
  `assets/trainer_back_pics/{red,leaf}_back_pic.bin`；
  `battle_gen` 暴露 `TRAINER_BACK_PIC_{RED,LEAF}`，`battle_bg::trainer_back_pic(name)`
  与 `TRAINER_BACK_PIC_X/Y = (48,48)`。
- `battle.rs`：`show_back_pic = self.safari || phase == Intro` 时画背影图，
  `x2 = max(0, 240 - 2 * self.frame)`（战斗自己的帧计数）；否则照旧画宝可梦背影。
- 单测 `player_back_pic_slides_in_and_stays_in_safari`：第 0 帧在屏外 → 120 帧后
  到位（>500 px 命中）→ 清开场后被宝可梦顶替（<50 px）→ Safari 战全程保留。

## 顺带发现（下一刀）

同一张 ROM 开场帧在**敌方位立绘**区域与我们差 ~1900px（bbox 约 x150..215,
y14..94）：原作的立绘此时可能还在滑入（也是 `SpriteCB_TrainerSlideIn`），而我们的
立绘是"瞬间出现、且用同一个 64x64 槽位"，需要单独对齐（含立绘的入场滑入与调色板）。
