# M915 — 送出的**教练立绘**：走位按原作重做（那一帧美术还差一张）

日期：2026-09-24。M914 的渲染级对位查出：球的飞行期间真机看不到玩家教练立绘、端口整块
画着（~1200 px）。这一片把那条走位按原作重做 —— 残差 **1200–1600 → 66–229 px**。

## 1. 原作机制（不是「没有 SlideOut」）

M914 的笔记说「全库没有 `SpriteCB_TrainerSlideOut`」是对的，但**离场是有的**，在
`PlayerHandleIntroTrainerBallThrow`（src/battle_controller_player.c:2709-2733）：

```c
    SetSpritePrimaryCoordsFromSecondaryCoords(&gSprites[gBattlerSpriteIds[gActiveBattler]]); // x += x2; x2 = 0
    .data[0] = 50;                       // sTransl_Speed —— 50 帧
    .data[2] = -40;                      // sTransl_DestX
    .callback = PlayerThrowBall_StartAnimLinearTranslation;
    StoreSpriteCallbackInData6(..., SpriteCB_FreePlayerSpriteLoadMonSprite);   // 走完就销毁
    StartSpriteAnim(sprite, 1);          // 抛球姿势（背面图的第 2 帧）
```

`PlayerThrowBall_StartAnimLinearTranslation` 就是那条**线性子像素走位**（M913 同一个
`AnimTranslateLinear`）。64x64 精灵的 `x` 是中心，所以 `DestX = -40` 是**从立绘的 (48)
走到完全出左屏 (-72) —— 120 px 摊在 50 帧上（2.4 px/帧）**。

端口原来那条是自己编的：`-(2 * t.min(32))`，只走 64 px，**永远半挂在屏上**（这正是
M914 那个 ~1200 px 常量差的来源）。

## 2. 真机读数（同一台时钟，`/tmp/m912` 那 521 帧）

用「左带 x4..34、y58..120 里暖色像素」当立绘的出现量（底噪 96 px）：

| t | 出现量 | 说明 |
|---|---|---|
| ≤ −6 | 96（底噪） | 立绘还没进这一带 |
| 0..12 | 159→729 | 立绘的身体进入左带（走位中段） |
| 14..28 | 523→98 | 立绘走出左带 |
| ≥ 30 | 96 | 完全离屏 |

即：**走位从 t≈−6 起、到 t≈44 走完**（120 px / 2.4 ≈ 50 帧 ✓ 与代码吻合），而球在
t=21 出现 —— **两者相差 27 帧**。端口这边是「走位从 t=0、球在 t=21」= 21 帧 ✗，
所以除了速度/距离，端口整条送出的时钟比原作**压缩了 6 帧**（见 §4）。

## 3. 改了什么

`battle.rs`：

* `SEND_OUT_TRAINER_OUT` 32 → **50**（走位的帧数），新增 `SEND_OUT_TRAINER_WALK = 120`；
* 立绘的 `x2`：`-(120 * min(t,50) / 50)`（原来是 `-(2 * min(t,32))`）。

门控：受影响场景全 0 px（bedroom/battle_intro/battle_sendout/double_battle）、
单测 1389/0/10、电池见 §5。

## 4. 还没收的（下次直接接着做）

* **6 帧压缩**：真机「走位起点 → 球出现」= 27 帧，端口是 21。所以端口的
  `SEND_OUT_BALL_START` 21 → 应是 **27**，连带 `SEND_OUT_RELEASE` 67 → 73、
  `SEND_OUT_FLASH` 81 → 87、`SEND_OUT_MATERIALIZE` 91 → 97。这条会牵动
  `battle_sendout` 场景抓的那一格（它抓 t=110，落在材质化之后的稳态，所以**现在
  0 px 也说明不了它**），改的时候要把那一格的 `g.step` 一起移。
* **立绘的抛球姿势**：原作在抛球那一格 `StartSpriteAnim(sprite, 1)`（背面图的第 2 帧），
  端口的资产 `assets/trainer_back_pics/red_back_pic.bin` 只有 **1 帧**（16384 B =
  64x64x4）。要 0 px 得让抽取器把整张 `graphics/trainers/back_pics/red_back_pic.png`
  收进来（应是 64x128）再按帧取。
* **血条带**：改完之后 `battle_throw` 场景的早期帧（t≈21..30）还差一条 x0..213、
  y52..112 的宽带（两个血条那两行），端口 `SEND_OUT_BOX_IN = 84` 与真机对不上；
  球本身只剩 ±2–4 px（M913 §4 那条弧线尾部）。
* 上面三条收完，M914 的 `battle_throw` 场景（配方在 `docs/regression-m914` §1）接回来
  应当直接绿 —— 它现在还是红的，所以代码仍然**不进树**（本片只回退那份场景改动）。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | 1389 passed / 0 failed / 10 ignored |
| 受影响场景（bedroom/battle_intro/battle_sendout/double_battle） | 全 0 px |
| oracle 全 70 场景（严格模式） | 全 pass |
| `playthrough_frlg.py` | 13/13（467 战 / 6 白屏，836.6s） |
| 电池（21 阶段，`/tmp/m915/battery/`） | **全部 PASS**（35 分 32 秒） |
