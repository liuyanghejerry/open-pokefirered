# M413 — 敌方位训练家立绘：自己的坐标 + 入场滑入

M412 比对开场帧时发现敌方位立绘区域差 ~1900px：原作立绘用的是**立绘自己的**
battler 坐标（不是宝可梦那套），而且开场会**滑入**。

## 原作（src/battle_controller_opponent.c `OpponentHandleDrawTrainerPic`）

```c
CreateSprite(&gMultiuseSpriteTemplate, 176, (8 - gTrainerFrontPicCoords[id].size) * 4 + 40, ...);
gSprites[...].x2 = -DISPLAY_WIDTH;   // -240，从左侧滑入
gSprites[...].data[0] = 2;           // SpriteCB_TrainerSlideIn：每帧 x2 += 2
```
`gTrainerFrontPicCoords` 全表 **148 条都是 size 8**（64x64）⇒ 精灵中心 (176, 40)，
减去 64x64 的中心到角矢量 (-32,-32) ⇒ **美术左上 (144, 8)**；滑入 240px / 2px 每帧 =
**120 帧**（与玩家背影图同一支回调、方向相反）。

我们此前把立绘画在**宝可梦的坐标**（`enemy_pic_origin`）上 ⇒ 低 12px ✗。

## 验证

把 `TRAINER_PIC_RIVAL_EARLY` 滑过 ROM 开场帧做模板匹配：ROM 与我们**都给出
(144, 8)、42/195 采样点一致**（一致而非满分，是因为 ROM 那一帧立绘仍在滑入/调色板
相位差异；两边同值说明我们与 ROM 同处一个状态）。整帧比对：
**2103px → 1050px**（docs/regression-m412/rom_intro.png vs ours_intro.png）。

剩余 1050px 的构成（逐行分组）：

| 行 | 像素 | 位置 | 原因 |
|---|---|---|---|
| 32..38 | 117 | 对手球条 | ROM 帧是"开战 8 帧"、我们是 120 帧 —— 球还在逐个滑入（抓帧年龄差异，不是缺陷） |
| 88..94 | 96 | 我方球条 | 同上 |
| 123..133 | 749 | 消息文本 | 我们的 "RIVAL EARLY TERRY wants to battle!" vs ROM 的逐字排版（**下一刀：开场文案**） |
| 139..149 | 88 | 第二行 | 我们的 "Go!" |

## 实现

- `battle_bg::TRAINER_PIC_X/Y = (144, 8)`（立绘自己的坐标，注释里写明来源）。
- `battle.rs`：立绘用 `px0 = TRAINER_PIC_X + x2`、`x2 = min(0, -240 + 2*frame)`；
  宝可梦仍然用 `enemy_pic_origin`。
- M379 的旧单测改为：先跑 120 帧让立绘落位，再断言全部不透明像素落在 (144,8)。
