# M651 — 背包页进场：START 菜单淡出 + 装载黑场 + 淡入（真机逐帧）

M650 的收尾里写着"背包与 OPTION 的进场：原作里凡'离开大地图'的菜单行都会先走
`StartMenu_FadeScreenIfLeavingOverworld` 的 16 帧淡出，端口的背包行只做了自己的
淡入"。这轮用真机探针（`tools/mgba/bag_probe.lua`：实验室带队伍/背包的状态 →
START → 光标下移一格到 BAG → A，逐帧截图 + 整份 PLTT）把这条链量清楚，
并把**从 START 菜单进背包**这条路接上。

## 一、真机量出来的帧表

探针从 A 那帧（i=6）起逐帧记 PLTT；把序列按 5 位有符号混合
（`n = v - ceil(v*y/16)`，v 取该屏未淡变的基色，BG/OBJ 两半错帧）反解成 y 阶梯：

| 段 | 帧 | 证据 |
|---|---|---|
| START 菜单淡出（`StartMenu_FadeScreenIfLeavingOverworld` → `FadeScreen(FADE_TO_BLACK, 0)`，src/start_menu.c:444-455） | 16 | i=7 起 y 每 2 帧一档：BG 2@7,4@8,…,16@20，OBJ 慢一帧（16@21）——与 M650 队伍行的淡出一模一样（同一段代码，SAVE/EXIT/狩猎区退出才跳过，:449-455） |
| 背包自己的装载黑场（`CB2_BagMenuFromStartMenu` → `GoToBagMenu` → `CB2_OpenBagMenu` 的 `LoadBagMenuGraphics`，src/item_menu.c:345-521） | 14 | i=22..35 两半全黑 14 帧（含淡出收尾那帧则是 i=21..35 共 15 帧）；M650 队伍行同一数法量到 28 |
| 淡入（`ShowBagOrBeginWin0OpenTask` 的 `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`，src/item_menu.c:924） | 16 | i=36 起 BG 14,14,12,12,…,0（i=50），OBJ 慢一帧（0@51）：`deltaY` 2，是队伍页 `deltaY` 4（src/party_menu.c:597）的两倍长 |

从按下 A 到页面能吃输入：真机约 **45 帧**（i=6 按下，i=51 起淡入落地）。

**顺带量到、本轮没做的**：淡入期间还有一层窗口擦除。i=36 起画面自下而上每帧露出
16 行（i=36 只有 144..159 行可见，i=45 全屏），来自 `ShowBagOrBeginWin0OpenTask`
里 `Task_AnimateWin0v` 的 `data[0]=192, data[1]=-16`（src/item_menu.c:934-936 与
:955-968）。它在全黑里就已经开跑（起点量不到），只看得见 i=36..45 这 10 帧。见"留给下一轮的"。

## 二、端口实现

`battle.rs` 的 `PartyEntry` 泛化成 `MenuEntry` + `EntryPage`：

- `EntryPage { Party, Bag }` 带住每个页面自己的三件事实：装载黑场帧数
  （`PARTY_LOAD_FRAMES = 28` / `BAG_LOAD_FRAMES = 14`，都写了来源注释）、
  淡入的 `delay`（队伍 -2 → `deltaY` 4，背包 0 → `deltaY` 2，见
  src/party_menu.c:597 / src/item_menu.c:924）、以及落地后的 `MenuState`；
- `MenuEntry { FadeOut(EntryPage), Load(EntryPage, u32), FadeIn(EntryPage) }`：
  START 菜单淡出（16 帧，`begin(0, 16)`）→ 装载黑场（`begin(16, 16)` 钉住 y=16）
  → 淡入（`begin_with_delay(16, 0, delay)`）。整段期间 `update` 最前面吃掉输入
  并 `return true`——原作的门就是 `gPaletteFade.active` 本身。
- START 菜单 BAG 行（`self.cursor == 2`）不再瞬切：与 POKéMON 行同款，
  `fade = PaletteFade::begin(0, 16)` + `menu_entry = Some(FadeOut(EntryPage::Bag))`，
  落地时才切到 `MenuState::Bag`。淡出/黑场期间 state 还是 Root，所以画的是
  START 菜单变暗 → 全黑（Root 分支末尾的 `apply_black_fade(fb, self.fade.y())`
  正好管这一段），背包页在淡入前就已经能画好。
- 字段 `party_entry` 随之改名 `menu_entry`；`game.rs` 的夹具
  `pump_party_entry` 泛化成 `pump_menu_entry`（等 `menu_entry` 落地），
  16 处调用点（队伍页 8 处 + `open_bag` / `open_pouch` 与 5 处内联的
  "START → BAG → A"）全部改成等它，**没有关掉任何输入门**。

## 三、验证

- 新单测 `the_bag_page_fades_in_over_its_own_load`：逐帧取 `fade_y()`，断言整条
  阶梯是 `[0,2,…,16,14,12,…,0]`（淡入是 `deltaY` 2，比队伍那条长一倍）、
  黑场帧数落在 14..17、淡入期间状态已是 `Bag`；这 49 帧里**每帧都按着 B**，
  最后断言菜单还开着且停在 BAG —— 输入被整段吃掉。
- 既有用例：3 个开背包的用例（`bag_menu_uses_items`、
  `bag_target_chooser_heals_backup`、`town_map_opens_and_fly_warps`）因为多出
  这些帧失败，按 M650 的做法补 `pump_menu_entry` 等待夹具。
- `cargo test -p firered-app`：**1123 通过、5 ignored**（基线 1122 + 本轮新单测）。
- visual oracle 子集（`bedroom,menu_start,bag_open,field_party`，`--strict`）：
  四个场景全部 `0.0% (0px) -> pass`，`bag_open` 与 `field_party` 仍 0 px。
  顺带把同样走这条背包进场的 `mail_read` / `mail_read_text`（它的驱动器在 A 之后
  等 60 帧，本轮进场 49 帧）也跑了一遍：同样 `0.0% -> pass`。
- 真机探针文件：`tools/mgba/bag_probe.lua`；数据在 `/tmp/refprobe/bag_pltt.txt`、
  `bp_*.png`（截图）、`bag_menu.png`（确认光标确实停在 BAG 行）。

## 四、留给下一轮的

1. **背包进场的窗口擦除**：`Task_AnimateWin0v` 那 10 帧（自下而上、每帧 16 行）
   端口没做，因为本轮只对齐淡变阶梯、且 oracle 只比"稳定帧"。要做的话是在
   淡入段的 Bag 绘制里加一条渐进的横向遮罩（未露出的部分画黑），帧数 10、
   步长 16 行，起点与淡入同帧（i=36）。
2. **其它"离开大地图"的 START 菜单行**：按 src/start_menu.c:449-455，凡
   `sStartMenuCallback` 不是 SAVE / EXIT / 狩猎区退出的行都先走这 16 帧淡出。
   端口现状：POKéMON（M650）与本轮 BAG 已接；**POKéDEX**（cursor 0）、
   **OPTION**（cursor 5）、**PLAYER/TRAINER CARD**（cursor 3）仍是瞬切；
   OPTION 自己的进场淡入（src/option_menu.c:369）已在，缺的只是前面那 16 帧
   淡出；TOWN MAP、FAME CHECKER 等页同理（它们从菜单里再进入，另算）。
   量法与修法与本轮相同（探针改按 DOWN 的次数即可）。
3. **背包"从别处进入"的路**：`CB2_BagMenuFromBattle`（战斗中用道具，端口走
   `BattlePhase::BagMenu`）与脚本里的 `GoToBagMenu` 也会跑同一段
   `LoadBagMenuGraphics`，但进门方式不同（没有 START 菜单的淡出），接的时候
   只需 `EntryPage::Bag` 的装载黑场 + 淡入，别把 START 菜单那 16 帧带上。


## 五、追加：脚本/背包那条入口（`ChoosePartyMon`，M651 第二个提交）

START 菜单之外还有一条进队伍页的路：脚本的 `ChoosePartyMon`（`src/party_menu_specials.c:14`
→ `ChoosePartyMonByMenuType` → `InitPartyMenu`）和背包的"对谁用"。原作这条路**没有**
`StartMenu_FadeScreenIfLeavingOverworld`（它不是从 START 菜单走的），但仍然是那份
`ShowPartyMenu` 阶梯：state 21 直接 `BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)` 压黑、
state 22 淡入 —— 也就是"28 帧黑场 + 8 帧淡入"，输入同样由 `gPaletteFade.active` 关着。

端口做法：`StartMenu::begin_entry(page)`（不带淡出的入口）供 START 菜单以外的调用点用；
`game.rs` 的 `open_party_pick` 改走它。测试夹具 `press()` 现在也会像 warp/menu/encounter/sight
一样等页面进场（`pump_menu_entry`）—— 三条驱动方式不同的用例（脚本选择、换人、教学）另补显式等待。
新增单测 `the_script_party_pick_fades_in_over_the_same_load`：36..=38 帧才落地、期间按住 A 不生效。

顺带删掉 `match self.cursor` 里那个从初始导入就存在的重复死分支 `2 => {…dex…}`
（rustc 一直在报 unreachable pattern）。
