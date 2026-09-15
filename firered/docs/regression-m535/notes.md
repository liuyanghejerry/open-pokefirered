# M535 — 双打战斗画面：布局测量 + 四框槽位修正 + 双方队伍球条

M428/M429 已经把双打的场地与血条框**素材**接上（`double_battle.rs` 的
`draw_field`），这轮照 decomp 把双打的**布局**逐条量齐，修掉两处与原作不符的
地方（玩家侧四框内容错位 8px、队伍球条整条没画），并把断言落成渲染级测试。

## 1. 布局表（坐标 / 尺寸 / 行号）

坐标一律是 **OAM 精灵中心**（原作 `sprite->x/y`），美术左上角 = 中心 − 尺寸/2。

### 1.1 四个血条框

| 槽位 | `B_POSITION_*` | battler | 精灵中心 | 128×32 美术左上 | 尺寸 |
|---|---|---|---|---|---|
| 玩家左 | PLAYER_LEFT = 0 | 0 | **(159, 75)** | (127, 59) | 128×32 |
| 对手左 | OPPONENT_LEFT = 1 | 1 | **(44, 19)** | (12, 3) | 128×32 |
| 玩家右 | PLAYER_RIGHT = 2 | 2 | **(171, 100)** | (139, 84) | 128×32 |
| 对手右 | OPPONENT_RIGHT = 3 | 3 | **(32, 44)** | (0, 28) | 128×32 |

- 坐标：`InitBattlerHealthboxCoords` 的 `IsDoubleBattle()` 分支
  （`src/battle_interface.c:737-753`；单打是 (:730-736) 的 (158,88)/(44,30)）。
- 构成：每个框是**两个 64×32 精灵**——主精灵 + 右半
  （`CreateBattlerHealthboxSprites` 的双打分支 `:572-596`；右半由
  `SpriteCB_HealthBoxOther` 停在 `box.x + 64`，`:659-668`），OAM 64×32
  (`sOamData_Healthbox` `:91-95`)。两片 doubles 美术都是 128×32。
- 常量：`B_POSITION_*` `include/constants/battle.h:28-31`，`BATTLE_TYPE_DOUBLE`
  `:47`，`GetBattlerPosition` `src/battle_anim_mons.c:826-829`。
- 入场：`StartHealthboxSlideIn`（`src/pokeball.c:1230-1249`）`x2 = 0x73` =
  115px、5px/帧，负方向给对手侧；**玩家右框**换 `SpriteCB_HealthboxSlideInDelayed`
  再等 20 帧（`:1247-1258`）。本端口 `box_slide_dx` 即这组数字。

### 1.2 框内元素（玩家侧整体内缩 8px）

| 元素 | 对手框（=单打对手框） | 玩家框（双打） | 依据 |
|---|---|---|---|
| 昵称 run | 美术 **x8**，行 5..15（主精灵 tile 1） | 美术 **x16**（主精灵 tile 2）+ 溢出格 x64 | `UpdateNickInHealthbox` `:1536`（玩家）/`:1546`（对手） |
| 等级 `{LV_2}`+3 位右对齐 | 美术 **x64..87**（tile `0x400>>5 = 32`） | 美术 **x72..95**（`0x420>>5 = 33`） | `UpdateLvlInHealthbox` `:759-788`（玩家双打 `:779`、对手 `:784`） |
| `HP` 标签（2 格 16px） | 美术 **x24..39** | 美术 **x32..47** | `SpriteCB_HealthBar` `:641-654` + `MoveBattleBarGraphically` `:1914-1925` |
| 血条 48px（6 格） | 美术 **x40..87** | 美术 **x48..95** | 同上（`B_HEALTHBAR_NUM_PIXELS` 48 `:1844`） |
| 异常徽章 24×8 | 美术 **(8, 16)**（tile `0x11` = 17） | 美术 **(16, 16)**（tile `0x12` = 18） | `UpdateStatusIconInHealthbox` `:1605-1617` |
| EXP 条 | **双打没有**（`!isDoubles` 门） | 没有 | `UpdateHealthboxAttribute` `:1799` |

血条的挂法：`SpriteCB_HealthBar` 把血条精灵放在 `box.x + 8`（对手）/
`box.x + 16`（`HEALTHBAR_TYPE_PLAYER_DOUBLE`）；血条精灵自己是
16px 的 `HP` 标签 + 48px 条的 64px 块（`sHealthBar_Subsprites_{Player,Opponent}` `:212-262`），
块左沿 = 精灵中心 − 16，所以块内容 = 对手美术 24/40、玩家美术 32/48。
这与单打里已经过 ROM 帧校验的同一组数字一致（`battle.rs` 的敌人 24/40、
玩家 32/48）。

双打的 HP **数字**另有 `hpNumbersNoBars` 通道（`UpdateHpTextInHealthboxInDoubles`
`:864-926`，数字写进**血条精灵**的 tile），默认关；START 键切换
（`SwapHpBarsWithHpText` `:992-1080`，调用点 `battle_controller_player.c:306`、
`battle_controller_oak_old_man.c:274`）。**未做**，见 §4。

### 1.3 队伍球条（两侧各一条，六颗球）

| | 玩家 | 对手 |
|---|---|---|
| 托盘精灵锚点 | (232, 96)（原作 x=136 + 96） | (8, 40)（原作 x=104 − 96，H-flip） |
| 球 sprite i | (160 + 10i, **92**) | (30 + 10i, **36**)（队伍槽 s ↔ sprite 5−s） |
| 球的滑入计时 | `10 + 7i` 帧后起步 | `(6 − i) * 7 + 10` |
| 起步偏移 x2 | **+120** px | **−120** px |
| 球贴图 | 通常 +0 / 空位 +1 / 异常 +2 / 濒死 +3 | 同 |

- 全部出自 `CreatePartyStatusSummarySprites`（`src/battle_interface.c:1080-1249`）：
  坐标 `:1088-1105`（**双打的差别只有换人时**对手托盘 y=16，`:1103-1113`；
  开场与单打相同），球坐标/计时 `:1144-1173`，球的贴图选择 `:1175-1236`，
  球在盘上方 4px（`y - 4` `:1146`）。
- 淡出：`Task_HidePartyStatusSummary` `:1251-1305`（BLDALPHA 16 → 0，32 帧），
  侧自己的球条随该侧的抛出（`hidepartystatussummary`，
  `battle_controller_player.c:2802-2808` / `battle_controller_opponent.c:1718-1724`）。
- 本端口：玩家 (232,96)/球 (160+10i, 92)、对手 (8,40)/球 (30+10(5−s), 36)，
  与单打共用 `PartyTray`（几何在 M407 逐帧反解、单打已校验）。

### 1.4 立绘锚点

`sBattlerCoords[IS_DOUBLE_BATTLE]`（`src/battle_anim_mons.c:39-44`）：
玩家左 **(32, 80)**、对手左 **(200, 40)**、玩家右 **(90, 88)**、对手右 **(152, 32)**；
64×64 画布居中，再按物种 `MonCoords` 的 y_offset 微调
（`GetBattlerSpriteFinal_X/Y` `:110-120`）。本端口
`battle_bg::{player,enemy}_pic_origin_doubles`。

### 1.5 目标选择（原作语义，供后续对齐）

`HandleInputChooseTarget`（`battle_controller_player.c:319-470`）：

- 循环序是 `sTargetIdentities`（`:171`）= {PLAYER_LEFT, PLAYER_RIGHT,
  OPPONENT_RIGHT, OPPONENT_LEFT} —— **含己方搭档**；上下/左右分别走正反方向，
  缺席者跳过；
- 被选者的**精灵**眨眼：`SpriteCB_ShowAsMoveTarget` → `SpriteCB_BlinkVisible`
  每 8 帧取反可见（`battle_main.c:2020-2034`），离开时
  `SpriteCB_HideAsMoveTarget` 复原（`:2036-2041`）；
- 同时每帧对选中的**血条框**跑 `DoBounceEffect(…, BOUNCE_HEALTHBOX, 15, 1)`
  （`battle_main.c:2091-2130`，`y2 = Sin(index, 1) + 1`，index 从 128、每帧 +15）。

## 2. 本轮实现

| 项 | 内容 | 行号 |
|---|---|---|
| ✅ 玩家侧四框内容内缩 8px | 昵称 x16、等级域 x72、徽章 (16,16)、`HP` 标签 x32、血条 x48（对手侧保持 8/64/8/24/40） | §1.2 |
| ✅ 双方队伍球条 | `PartyTray` 接到 `DoubleBattle`：开场两侧各六颗滑入，各自抛出时淡出，两段淡完从盘上撤下 | §1.3 |
| ✅ 异常徽章读**在战**状态 | 原作读队伍记录（`GetMonData(..., MON_DATA_STATUS)`, `:1607`）；端口引擎的对战状态是 `DoubleBattler.status`，战后由 `finish_double` 写回队伍，所以优先读它、为 None 时回落到 `Mon.status`（进场即带异常的宝可梦仍显示徽章） | `:1605-1617` |
| ❌ 目标选择 | 只补了核对，行为未改（见 §4） | §1.5 |

## 3. 自测截图（`double-*.png`，7 张；证据帧由 `/tmp/m535_shots.py` 驱动）

脚本照 `frlg.Game` 建一场真的双打：warp Route 12 (19,65) → 给两只（CHAR-
MANDER 30 / SQUIRTLE 28）→ 面向 Young Couple Gia (19,64) 按 A
（`trainerbattle_double`, `YOUNG_COUPLE_GIA_JES`），随后按帧抓图。

| 帧 | 看到什么 |
|---|---|
| `double-1-tray` | 开场第一页：**两侧球条**同时滑入（上：对手 (8,40)，下：玩家 (232,96)），消息框 "YOUNG COUPLE GIA & JES want to battle!" |
| `double-2-sendout` | "Go! CHARMANDER SQUIRTLE!"：对手托盘六颗到位，玩家球在飞行中，两侧托盘随各自抛出开始淡出 |
| `double-3-boxes` | 稳态盘面：**四个血条框**（NIDORAN M Lv24 / NIDORAN F Lv24 / CHARMANDER Lv30 / SQUIRTLE Lv28，各带名字、等级、`HP` 与 48px 条）、四个立绘 (32,80)/(200,40)/(90,88)/(152,32)、行动窗 "What will CHARMANDER do?" |
| `double-5-target-lit` | 按 A 进目标选择后的亮相位：**画面与招式表帧逐字节相同**（6ccd46f6…）——目标选择不开窗口，只有被选精灵在眨（同原作） |
| `double-6-target-dark` | 再过 8 帧：**左侧目标（NIDORAN M）整只消失**（`SpriteCB_ShowAsMoveTarget` → `SpriteCB_BlinkVisible` 每 8 帧取反） |
| `double-7-target-right` | 右移一格 + 8 帧：**换成右侧目标消失、左侧复原**（游标走到了另一只） |
| `double-4-move-list` | 招式表（EMBER / METAL CLAW / SMOKESCREEN / SCARY FACE）+ PP/TYPE 窗；玩家第二个框 (171,100) 的下沿正好压在招式表的上沿（OBJ 优先级 1 高于 BG0 窗口，同原作） |

## 4. 剩余差距

1. **双打没有 oracle 场景**：visual oracle 的 18 个场景里没有双打，四框/球条的
   **绝对**像素级校验目前只有单打那张（`battle_oaks_lab_rival` 0.0%）。要做需要
   在 ROM 侧新增 savestate + 输入脚本（把双打驱动到 Route 12 并打完开场）。
2. **目标选择只覆盖两只对手**：原作循环含己方搭档（`sTargetIdentities`），
   `MOVE_TARGET_SELECTED` 在双打里可以打自己人；端口 `choose_action(target)` 的
   语义是对手槽位，扩到四格要动 `Action.target` 与伤害分派。
3. **血条框的 bounce 没做**：`DoBounceEffect(…, BOUNCE_HEALTHBOX, 15, 1)`
   （选目标时上下摆动）；眨眼已做。
4. **`hpNumbersNoBars`（START 切血条↔数字）没做**：`SwapHpBarsWithHpText`
   的双打分支（`:992-1080`）与 `UpdateHpTextInHealthboxInDoubles`（`:864-926`），
   数字画在血条精灵的 tile 上。
5. **换人时的球条**（对手 y=16、`isSwitchingMons` 路径）没接：端口只有开场的
   球条。
6. 双打框没有单打那样的性别符号/Unown 后缀拼接（`UpdateNickInHealthbox`
   的 `CHAR_MALE/CHAR_FEMALE` 分支 `:1518-1529`）。

## 5. 复测

| 电池 | 结果 |
|---|---|
| `cargo test -p firered-app` / `-p firered-data` | **822 / 228**（M535 前 816 / 228，+6 = tests535 六条） |
| `python3 scripts/content_regression.py --output /tmp/m535-content` | **13/13**（含 `route14-twins-double-battle`） |
| `python3 scripts/playthrough_frlg.py --output /tmp/m535-play` | **m01–m05 pass** |
| `python3 scripts/visual_oracle.py --output /tmp/m535-vo` | **18 场景全 pass**：十七场景 0px，`summary_flip` 两方向 40 帧最差 **26px = 0.0677%**；校准三态 0/0/64px 全 ok（**没有漂移**） |

三份报告与 `shots.py` 一并留在本目录（`content_report.json`、
`playthrough_report.json`、`visual_report.json`）。

测试（`double_battle::tests535`，全部渲染真帧后按像素断言）：

| 测试 | 断言 | 撤销实现会 FAIL |
|---|---|---|
| `the_four_boxes_stand_at_the_doubles_centres` | 四个中心 = (159,75)/(44,19)/(171,100)/(32,44)、美术左上 = 中心−(32,16)、两片美术 128×32、四框顺序与四只对应 | 改坐标即红 |
| `the_players_boxes_inset_their_slots_by_eight_pixels` | 玩家左框条在 x175..222 满绿、167..174 无条色；对手左框条在 x52..99、44..51 无条色 | ✅ 已验（还原 +8 → 红） |
| `the_player_and_foe_nickname_level_and_badge_slots_differ` | 昵称首字 x20（对手）/x143（玩家）、等级域 x76（对手）/x199+5（玩家）、徽章 x20/x143 | ✅ 已验（还原 → 红） |
| `both_sides_draw_a_six_ball_party_tray` | 12 颗球各自在 (160+10i,92)/(30+10(5−s),36) 命中球色、同一帧的"抽掉球条"对照盘更低；各自抛出后淡出并撤下 | ✅ 已验（去掉 blit → 红） |
| `the_four_battlers_stand_on_the_doubles_anchors` | 四只立绘在本锚点命中 >500px，偏移 24px 处下降 4 倍以上 | 改锚点即红 |
| `the_trays_count_actives_then_bench` | 球条按队伍全 6 格取（在战 2 + 后备 1 + 3 空位；濒死球/空位球各自的贴图） | 改计数即红 |
