# M913 — 玩家侧送出的**飞行弧线**：按原作的 `InitAnimArcTranslation` 重写

日期：2026-09-24。M912 收了对手侧的 burst 相位，把「玩家侧那一台」的飞行弧线留给了这一片。
原来端口里那条是 `(60 + 8p, 60 + 51p²)`（从 (60,60) 单调加速下落到 (68,111)，29 帧），
和真机不是一回事。

## 1. 原作机制（src/pokeball.c + src/battle_anim_mons.c）

`SpriteCB_PlayerMonSendOut_1`（:912-922）：

```c
    sprite->data[0] = 25;                 // Speed
    sprite->data[2] = GetBattlerSpriteCoord(sBattler, BATTLER_COORD_X_2);
    sprite->data[4] = GetBattlerSpriteCoord(sBattler, BATTLER_COORD_Y_PIC_OFFSET) + 24;
    sprite->data[5] = -30;                // sTransl_ArcAmpl
    InitAnimArcTranslation(sprite);
```

球是 `CreateSprite(…, 32, 80, 29)` 之后 `x = 48; y = 70;` 建出来的 —— **起点是 (48, 70)**，
不是 (60, 60)。`InitAnimArcTranslation`（:757-764）把 `x/y` 记进 `sTransl_InitX/Y`，跑
`InitAnimLinearTranslation`（:988-1018）算出**线性**子像素步进（`xDelta = |Δx| << 8 / Speed`，
负方向靠**步进的 bit 0** 带符号），再令 `data[6] = 0x8000 / Speed`、`data[7] = 0`。

`TranslateAnimHorizontalArc`（:766-773）每帧：先 `AnimTranslateLinear`（把累加器重新算成
`x2/y2`），再 `data[7] += data[6]`、`y2 += Sin(data[7] >> 8, -30)` —— 所以那条弧是**偏移**
（半正弦，跨 `0..128/256` 圈 = 一次完整抬起-落下），不是速度。

中段还有一趟**三倍慢镜**（`SpriteCB_PlayerMonSendOut_2`，:925-988）：当相位高字节落在
`[35, 80)` 时把两个步进都 `/3`、`data[0]` 每三帧才减一 —— 于是**同一个相位上花的墙钟时间
变成三倍**。注意 `#define sBattler data[6]`（src/pokeball.c:347），所以那句
`sprite->data[7] += sprite->sBattler / 3` 里被除的是**相位步长本身**。

整段墙钟 = `Speed` + 慢镜拉长的部分 = **43 帧**。

## 2. 真机的读数与锚点

`/tmp/m912` 那窗抓帧里有玩家侧的整个抛出（球的 blob 逐帧中心量在笔记里）：

| 端口 t | 真机帧 | 球心 | 说明 |
|---|---|---|---|
| 21 | s0355 | (47.5, 69.5) | 出手（→ (48, 70) ✓） |
| 30 | s0364 | (55.0, 59.5) | 弧顶附近（抬起 ~10 px） |
| 44 | s0378 | (59.0, 65.0) | 慢镜里的悬停 |
| 56 | s0390 | (64.0, 81.5) | 加速下落 |
| 62 | s0396 | (68.0, 109) | 落点（之后被精灵挡住） |

锚点：白闪比释放晚 14 帧（与对手侧同一条 `LaunchBallFadeMonTask`）、粉色剪影从释放起 ——
两条独立读数都指向 **s0401 = 释放**；配上端口的 `SEND_OUT_RELEASE = 67` 得
**端口 t = 真机 s − 334**。于是：球的出场 = s0355 → 端口 **t=21**（原来写 34，晚了 13 帧），
落点 = s0397 → t=63 ✓（原来就对），释放 t=67 ✓、白闪 t=81 ✓、配色 t=91 ✓ ——**后面整条
时间线都不用动**。

## 3. 改了什么

* `battle.rs`：新增 `ball_throw_pos(start, dest, speed, frame)` —— 逐字复刻上面那条
  （线性子像素步进 + 位 0 带符号 + 半正弦弧 + `[35,80)` 三倍慢镜 + 每三帧减一）；
  玩家侧球的绘制换成它，`SEND_OUT_BALL_START` 34 → **21**、`SEND_OUT_BALL_END` 63 → **64**
  （43 帧）、新增 `SEND_OUT_BALL_SPEED = 25`。
* 新单测 `player_send_out_ball_arc_follows_the_rom`：起点、弧顶（不低于 y=62）、
  悬停后翻转、43 帧、落点在 (68,111) 两三个像素内，外加真机采样表（≤10 px）。

## 4. 还没收的尾巴

* 真机逐帧采样与模型仍有 **≤9 px** 的出入（中段偏 5–9）：球在飞行里自己转
  （`StartSpriteAffineAnim(sprite, 4)`），而我能测的「球色块」不含那张图的白色索引，
  中心本来就会随旋转抖 ±2~3 px。要更紧的对位得**渲染整帧**比（给这一窗加一个 oracle
  场景），单测钉结构、场景钉像素。
* 双打那台的 `SendOutPath::Throw` 还用自己的 `cx + dx*(1-p)` / `cy - 51*(1-p²)` 近似，
  同一条机制、另一组坐标，等有双打真机帧时一起收。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | 1389 passed / 0 failed / 10 ignored |
| 受影响场景 oracle（bedroom/battle_intro/battle_sendout/double_battle/intro_nidoran） | 全 0 px |
| oracle 全 70 场景（严格模式） | 全 pass |
| `playthrough_frlg.py` | 13/13（467 战 / 6 白屏，838.6s） |
| 电池（21 阶段，`/tmp/m913/battery/`） | **全部 PASS**（35 分 14 秒） |
