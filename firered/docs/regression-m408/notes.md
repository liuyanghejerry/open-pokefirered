# M408 — 血条框随"送出"滑入（开场帧与 ROM 对齐）

M407 收尾：原作的血条框不是一开场就在——精灵在 `BattleIntroDrawPartySummaryScreens`
里创建（坐标 240,160，**不可见**），到送出时才 `SetHealthboxSpriteVisible` +
`StartHealthboxSlideIn`。所以 ROM 的开场帧里只有球条、没有血条框，而我们此前从第一帧
就画框（球条只好画在框上面）。

## ROM 逐帧量到的滑入（/tmp 抓帧，脚本同 regression-m407）

`StartHealthboxSlideIn`（src/pokeball.c:1230）：`x2 = 0x73`(115)、`sSpeedX = 5`；
玩家侧 +115（从右进），对手侧 −115（从左进），`SpriteCB_HealthboxSlideIn` 每帧
`sprite->x2 -= sSpeedX` 到 0，共 23 帧。

| 帧 | 玩家框左缘 x | 对手框右缘 x |
|---|---|---|
| 滑入前 | 无（不可见） | 无（不可见） |
| 起 | 241（屏外） | −（屏外） |
| +3 帧 | 237 | 21 |
| +6 帧 | 222 | 36 |
| +9 帧 | 207 | 51 |
| +12 帧 | 192 | 66 |
| +15 帧 | 177 | 81 |
| +18 帧 | 162 | 96 |
| +21 帧 | 147 | 111 |
| +23 帧 | 127（静止 126） | 111（静止） |

每 3 帧 15px → **5px/帧**，总位移 115px → **23 帧**，与源码常量逐字吻合。

## 我方实现

- `Battle.box_entry: Option<u32>`：None = 开场消息期间（两个框推到各自屏幕外侧之外，
  与原作 `SetHealthboxSpriteVisible` 之前不可见等价——像素上一致）；Some(t) 后
  `dx = max(0, 115 − 5·t)`，玩家侧 +dx、对手侧 −dx，t 封顶 24。
- 框的美术与**全部字段**（昵称/性别/等级/状态徽章/HP 条/HP 数字/EXP 条）共用同一个 dx
  （与 M404 的 `dy` 同一手法）；safari 占位面板同样跟随。
- 球条绘制挪回血条框**之前**：原作 OAM 排序把框（subpriority 1）放在球（9）与托盘（10）
  前面；开场期间框在屏外，球条不受遮挡，之后框滑进来正好盖住淡出中的球条——与 ROM
  的先后次序一致。
- 单测 `healthbox_entry_slide_matches_the_rom_frames`：屏外 → 115 → 每帧 5px → 23 帧
  归零，并用整屏像素数确认"开场屏上没有框、落地后框在位"。三个既有绘制测试补
  `settle_intro()`（它们量的是落地后的版式）。

## 对照图

- `compare_intro.png`：ROM 开场帧（f=21252，球条 + 训练家立绘 + 消息框、无血条框）
  与我们同状态帧并排——现在两边都没有血条框，球条落在同一坐标。
- `ours_entry_slide.png`：我们清掉开场消息后 +1 / +8 / +16 / +40 帧的滑入过程。
