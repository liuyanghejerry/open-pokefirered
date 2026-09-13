# M411 — Safari 专用血条框（`healthbox_safari.png`）

审计"战斗界面"里最后一块占位美术：Safari 战斗原先画的是自造面板
（"SAFARI ZONE / CATCH / FLEE / BALLS / STEPS"），原作是专用的一张血条框。

## 原作机制（src/battle_interface.c）

- `CreateSafariPlayerHealthboxSprites()`：两张 **64x64 精灵**
  （`sHealthboxSafariSpriteTemplate`，`oam.shape = SPRITE_SHAPE(64x64)`），第二张
  `oam.tileNum += 64`；`SpriteCB_HealthBoxOther` 把它钉在主精灵 **+64 px** 处
  ⇒ 合成后 128x64，两张精灵的内容各在自己的上半部（PNG 的 64x128 = 8 tile 宽 × 16
  tile 高，正好每张精灵 64 个 tile）。
- 位置：`InitBattlerHealthboxCoords` 的玩家单打坐标 (158, 88) 是**精灵中心**，
  64x64 的中心到角矢量 (-32,-32) ⇒ 美术左上 **(126, 56)**。
- 两条运行时文字（因此表里对应 tile 是草稿格，提取时抹成面板底色）：
  * `UpdateSafariBallsTextOnHealthbox`：`gText_SafariBalls`（"{HIGHLIGHT 2}SAFARI BALLS"）
    印在窗口 (0,3)，贴到 tile 0x40（两格）与 0x800（六格）；
  * `UpdateLeftNoOfBallsTextOnHealthbox`："{HIGHLIGHT RED}Left: {n}" 右对齐到窗口 x 47，
    贴到 tile 0x2C0（两格）与 0xA00（四格）。

## 实现

- `convert.py`：`compose_healthbox("healthbox_safari.png", 8, 8, 2)` + 把上述 tile
  （2,3,64..69 与 22,23,80..83）抹成 `healthbox.pal` 的 2 号色 ⇒
  `assets/battle_interface/healthbox_safari.bin`（128x64）。
- `verify_battle_art.py` 独立重合成同一张图（含同一组草稿格）⇒ **0 diffs**。
- `battle.rs` 的 safari 分支：在 (126,56) 贴美术（带进场滑入 `player_dx` 与
  菜单浮动 `bounce_off`），并在 (142,59) 印 "SAFARI BALLS"、把 "Left: {n}" 右对齐到
  x 221、y 75（= 贴块原点 + 窗口的 x 47 / y 3）。
- 单测 `safari_battle_draws_the_safari_healthbox`（美术落点 + 两处文字墨迹），
  以及 `#[ignore]` 的 `safari_frame_dump`（写 /tmp 供肉眼核对）。

## 已知边界

- 没有 ROM 帧可校验（Safari 战要打通到狩猎区），所以**文字坐标**是按贴块 tile 与窗口
  参数推的（上面两条的来源都写在注释里）；美术本身由 verify 脚本按像素守门。
- 本帧里 "Left: 0" 是测试用的默认背包（真实访问是 30 颗）。
- 玩家宝可梦精灵在 Safari 战里仍然画着（原作此时没有宝可梦出场）——另记一条待办。
