# M643 —（取证，实现回退）队伍屏淡变：参数已量到，接线暂缓

本轮想把队伍屏的进出淡变接到 StartMenu 上，取证与接线都做了，但**两条"学习招式"用例
在接线后走了不同的流程**，短时间没能定位干净，于是按"不留半验证状态"的纪律把实现
回退（tree 回到 M642 的 1116 通过）。这里留下已量到的事实与下次的切入点。

## 一、原作参数（已核对源码）

| 屏 | 进场 | 出场 |
|---|---|---|
| 队伍 `ShowPartyMenu` / `ExitPartyMenu`（src/party_menu.c:597/611） | `BeginNormalPaletteFade(PALETTES_ALL, -2, 16, 0, RGB_BLACK)` | `(…, -2, 0, 16, …)` |
| 背包 `ShowBagOrBeginWin0OpenTask` / `FadeOutOfBagMenu`（item_menu.c:924/510） | `(…, 0, 16, 0)` | `(…, -2, 0, 16)` |

即：背包**进场 deltaY 2、出场 deltaY 4**；队伍**进出都是 deltaY 4**（M642：可见速率
再减半，每 2 帧一步）。

真机量法：从 bedroom savestate 走 START → POKéMON（第二行）→ A；或进屏后按 B 出场，
隔帧连拍读数：
- 出场：`(189,189,148) → (123,123,99) → 黑` = y 4 → 8 → ≥12，每 2 帧一步 ⇒ deltaY 4 ✓；
- 进场：可见档 y = 10, 8, 6, 4, 2, 0（每 2 帧一档）——看似 deltaY 2，但那几帧叠着
  `ShowPartyMenu` 的 gMain.state 0..22 **窗口分帧装载**（内容还没上屏），所以进场段
  不能只按 y 读数下结论；要和装载状态机一起做才能帧帧对齐。

## 二、输入门（原作确认）

队伍页的输入 task 同样门在 `!gPaletteFade.active` 上（party_menu.c:1121/1938/2032/
3064 等），所以淡变期间按键被吃掉是**原作行为**，不能为了过测试关掉。

## 三、这轮接线做了什么（已回退）

- `StartMenu::open_party()` / `close_party()`（进场 `begin_with_delay(16,0,-2)`、出场
  `(0,16,-2)`）+ 队伍 arm 顶部 tick/吞输入/落地回 Root + 绘制末尾 `apply_black_fade`；
- 把 game.rs 两处"脚本选怪"与"背包道具选怪"的 `m.state = Party` 换成 `m.open_party()`；
- 测试夹具按背包那次的做法改（`open_party()` 等淡变、退出多等一次、Root 绘制仪式后
  补 `pump_menu`）。

## 四、卡在哪（下次的切入点）

1. **流程敏感用例**：`the_move_maniac_teaches_a_relearnable_move` /
   `move_maniac_full_moveset_asks_before_forgetting` 在接线后走到了"没蘑菇"分支
   （日志：菜单 `Some("movechoice")` 且 `fade_active=true`，随后 box 变成
   "I need a MUSHROOM or two"）。怀疑与"选怪 → 招式列表 → 教学 YES/NO"这段里
   **队伍页淡变尚未落地时按下的 A 被吞**有关，但为何会跨到 give-up 分支还没定位。
2. 建议下次先只接**出场**（参数无歧义、真机已验），进场等把 `ShowPartyMenu` 的装载
   state 抄成表之后再一起做；并用"每个 state 的帧数"做单测，而不是靠流程用例。
3. 顺带记：`until_choice` 这类"狂按 A 直到出现选择"的夹具对方波式输入门很敏感，
   队伍/背包页接线后最好给它加一个"先等页面静默"的前置。
