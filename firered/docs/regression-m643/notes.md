# M643 — 队伍屏**出场**淡变接线（进场等装载状态机）

先按源码接**出场**（`ExitPartyMenu`：`(PALETTES_ALL, -2, 0, 16)` ⇒ deltaY 4，参数
真机已验、无歧义）；**进场**（`ShowPartyMenu`）暂缓：真机读数叠着该屏自己的
gMain.state 0..22 窗口分帧装载，要连装载顺序一起抄才能帧帧对齐（见第四节）。

（历史：先试过把进出一起接，两条"学习招式"用例走到别的分支，短时间没定位干净，
按"不留半验证状态"的纪律回退；这次只接出场，只有两条用例需要补等待。）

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

## 三、这轮接线做了什么（出场保留，进场回退）

- `StartMenu::close_party()`（`begin_with_delay(0, 16, -2)`）+ 队伍 arm 顶部 tick/
  吞输入/落地回 Root + 绘制末尾 `apply_black_fade`；三处回 Root 的出口（START、B、
  换位确认）都走它。**进场保持瞬切**（`open_party()` 先留了名字没接）。
- 把 game.rs 两处"脚本选怪"与"背包道具选怪"的 `m.state = Party` 换成 `m.open_party()`；
- 测试夹具按背包那次的做法改（`open_party()` 等淡变、退出多等一次、Root 绘制仪式后
  补 `pump_menu`）。

## 三点五、验证

- `cargo test -p firered-app` **1116 通过**：接线后只有两条用例需要补等待
  （`start_menu_opens_and_shows_party` 与 `bag_menu_uses_items` 分别在"B 回 Root"与
  "药水用完回 Root"处多等 14 帧），没有为了过测试把输入门关掉。
- oracle 全电池 33 场景：**30 pass + 3 个既有 needs_review**（223 / 371 / 228 px，
  逐像素与上一轮相同）；playthrough **11/11**。
- 出场段的真机读数（M643 第一节的表）与 M642 的机制（每 2 帧一步）在两屏上都一致；
  端口的出场淡变逐帧取值由 `PaletteFade` 的既有单测覆盖（负 delay ⇒ deltaY 4）。

## 四、卡在哪（下次的切入点）

1. **进场淡变**：等把 `ShowPartyMenu` 的 gMain.state 0..22 装载顺序抄成"每帧画什么"
   的表（BG/窗口/调色板各自就位的帧号）再一起做；用"每个 state 的帧数"做单测，
   而不是靠流程用例。
2. **流程敏感用例**（记录）：把进出一起接时，"选怪 → 招式列表 → 教学 YES/NO"这段里
   `movechoice` 已开出、队伍页淡变未落地时按下的 A 被吞，随后跨到 give-up 分支。
   只接出场后无此现象；再碰进场时要盯这条链。
3. 顺带记：`until_choice` 这类"狂按 A 直到出现选择"的夹具对方波式输入门很敏感；
   给页面接线后，这类夹具最好加"先等页面静默"的前置。
4. 真机比对的小坑：端口探针的夹具必须和 ROM savestate 一致（本次一侧是"选怪"模式、
   另一侧是普通队伍页，颜色对不上），否则整帧比对无意义。
