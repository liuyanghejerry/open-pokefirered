# M889 — 存储屏的箱子选项菜单（`Task_PCMainMenu`）做出来并上门控

日期：2026-09-22。范围：`crates/firered-app/src/game.rs`（`PcKind` + 五行菜单的
绘制/输入、`draw_pc_main_menu`、`PcMenu::over_the_field` 与两处绘制分发、五个
被影响的旧单测移到卧室那台 PC）、`scripts/visual_oracle.py`（两个新场景 +
`PC_MENU_*` 常量）、`scripts/battery.sh` 与 `docs/TEST_REGRESSION.md` 的场景数、
`docs/regression-m889/`。

## 0. 这一屏到底是哪一屏（先定读法）

原作的「箱子选项菜单」有两处容易混：

* **`Task_PCMainMenu` + `sMainMenuTexts`**（`src/pokemon_storage_system_menu.c`）
  —— **存储系统自己的根菜单**：`WITHDRAW POKéMON` / `DEPOSIT POKéMON` /
  `MOVE POKéMON` / `MOVE ITEMS` / `SEE YA!` 五行，**盖在野外地图上**（窗口之外
  能看见柜台、地板和角落里的 NPC）。这一屏在 `EventScript_PC` →「Which PC should
  be accessed?」→「SOMEONE'S PC」→「POKéMON Storage System opened.」之后出现。
  本轮做的就是它。
* 箱子屏**内部**的另两个菜单（箱子标题的 NAME/WALLPAPER/JUMP、怪格子上的
  WITHDRAW/SUMMARY/MARK/RELEASE/CANCEL）—— **不在本轮**。
* 字段名 `sBoxOptionMenuItems` / `InitBoxOptionsMenu` 是本 decomp 里**不存在**的
  （那是 pokeemerald 的名字），别照抄。

端口这一侧：`PcMenu::page 0` 原来是端口自己的四行占位菜单
（`POKéMON STORAGE` / `ITEM STORAGE` / `HEAL POKéMON` / `CLOSE`），它同时服务
**关卡 PC**（`MB_PC` 格子）与**卧室 PC**（`PalletTown_PlayersHouse_2F` 的
`special BedroomPC`）。现在按机器分开：关卡 PC 走原作那一屏，卧室 PC 保持原样
（M883 的 stand-in，物品 PC 那一串屏还挂在它上面）。

## 1. 五行怎么落的（逐件核出来）

| 件 | 原作 | 端口 |
|---|---|---|
| **窗口** | `sWindowTemplate_MainMenu`（`src/menu.c`）：bg 0、(1,1)、**17x10 tile**、palette 15、baseBlock 0x001 ⇒ 内容 px **(8,8) 136x80**；`CreatePCMainMenu` 走 `AddWindow` → `DrawStdWindowFrame`（`WindowFunc_DrawStandardFrame` 用 **STD_WINDOW** 那一套 tile+色板，而 `LoadStdWindowFrameGfx` 装进来的 `LoadUserWindowGfx` 就是**玩家在 OPTION 里选的那个窗框**，默认第 1 款）+ `FillWindowPixelBuffer(PIXEL_FILL(1))` 白底（窗口自己的 paletteNum = 15，所以白底与正文走 `WINDOW_PALETTE`） | `crate::battle::draw_user_window(fb, 8, 8, 136, 80)`（现成的用户窗框九宫格 + 白底；默认款就是真机那一帧的蓝色环），文字用 `WINDOW_PALETTE[2]/[3]`。实测：内框高亮 (140,140,206)、暗环 (115,107,132)、外阴影 (41,49,49)、内容纯白、墨迹 (99,99,99)、影 (214,214,206) —— 与真机逐像素一致 |
| **五行文案** | `sMainMenuTexts`（`pokemon_storage_system_menu.c:36`），字串在 `src/strings.c:672-681`；`PrintTextArray(windowId, FONT_NORMAL, GetMenuCursorDimensionByFont(FONT_NORMAL,0)=8, top=2, lineHeight=16, 5, …)` ⇒ 每行 pen = 窗口内 (8, 2+16i) = 屏幕 **(16, 10+16i)**，字形自身 3 px 上边距 ⇒ 墨迹从 **13+16i** 起 | `crate::battle::draw_text_shadow_ls(fb, 16, 10+16i, label, text_window_ink(), text_window_shadow(), 0)`（ink = `WINDOW_PALETTE[2]` = (99,99,99)、影 = `[3]` = (214,214,206)），五行照抄字串 |
| **光标** | 文本字形 `gText_SelectorArrow2`（charmap **0xEF**，就是 "▶"）：`Menu_InitCursor(windowId, FONT_NORMAL, 0, 2, 16, 5, whichMenu)`，`Menu_RedrawCursor`（menu.c:296）先清旧行再在窗口内 (0, 2+16i) 打这串字 ⇒ 屏幕 **(9, 12+16i)**；形状与 ListMenu 的同一枚（10 行，5 px 的三角，右侧一列浅影） | `crate::battle::draw_list_cursor(fb, 9, 12+16i)`（M883 就量过的那枚） |
| **环绕** | `STATE_HANDLE_INPUT`：UP 时 `--tNextOption < 0` → `OPTIONS_COUNT-1`(=4)；DOWN 时 `++tNextOption > 4` → 0；两个键都是 `JOY_NEW`（**没有按键重复**）；换行时给窗口 0 重印该选项的描述 | 同一条（`input.is_just_pressed`，两张表都按 5 行取模），换行时重画描述 |
| **底部描述** | `DrawDialogueFrame(0, FALSE)` + `FillWindowPixelBuffer(0, PIXEL_FILL(1))` + `AddTextPrinterParameterized2(0, FONT_NORMAL, sMainMenuTexts[cur].desc, …, TEXT_COLOR_DARK_GRAY/WHITE/LIGHT_GRAY)`：即**野外那口标准对话框**（`sStandardTextBox_WindowTemplates[0]`，窗口 (16,120) 208x32），描述两行 pen (16, 121) 与 (16, 136)（行距 15，与 `draw_dialogue` 同一套；实测墨迹 124/139） | `draw_field_message_frame(fb, false)` + 208x32 白底 + 两行 `draw_text_shadow_ls`，位置同 |
| **收尾** | `MENU_B_PRESSED` 与 `OPTION_EXIT`（= SEE YA!，`OPTION_EXIT` 就是第 5 行）走同一条：`ClearStdWindowAndFrame` 两张窗口 → `UnlockPlayerFieldControls` → `ScriptContext_Enable` → `DestroyTask`（**回野外**，不是回箱子页）；A 选前四行则 `FadeScreen(FADE_TO_BLACK)` → `EnterPokeStorage(option)` | B 与 SEE YA! 都 `return false` 关掉终端；前三行（WITHDRAW/DEPOSIT/MOVE/MOVE ITEMS）都落到端口 M346 的箱子页（见 §5），并接上原作那条 54 帧开机（`PcEnter::FadeOut` → `SE_PC_LOGIN` → `gKeyRepeatStartDelay = 20`） |

**实测对照**（`docs/regression-m889/menu_rows_diff.txt`，双方都量化到 GBA 5-bit 再比）：

```
row 0 (WITHDRAW):    0 px
row 1 (DEPOSIT):     0 px
row 2 (MOVE MONS):   0 px
row 3 (MOVE ITEMS):  0 px
row 4 (SEE YA!):     0 px
wrap (第 5 次 DOWN 回到第 0 行): rom vs port 0 px（且 rom 的 wrap 帧与 rom 的第 0 行帧完全相同）
```

这次对照的 ROM 帧来自 `viridian.ss1` 那条老链（中心柜台 → (11,2) 面朝上 → 五次 A，
第六次才进箱子），端口侧新场景抓的就是同一屏。五个选项连同五段描述现在全部有
0 px 证据（两个正式场景只门控前两行，见 §2）。

## 2. 新场景（54 → 56）与「为什么是 Viridian 的中心」

* `pc_storage_menu`：光标停在 **WITHDRAW POKéMON**（第 0 行）。
* `pc_storage_menu_deposit`：再按一次 DOWN，光标在 **DEPOSIT POKéMON**，底下
  描述换成「You can deposit your party…」。

两侧的驱动：

* ROM：M884 那条链走到中心的终端前，**先空等 420 帧**，再五次 A（每次隔 200 帧），
  第二次场景再补一次 DOWN。
* 端口：warp 到 `ViridianCity_PokemonCenter_1F` (11,2)、面朝上、**等 150 帧**、
  一次 A 直接开在根菜单上（`pc_page == 0`）。

两个都必须写清的地方：

1. **地图要选 Viridian 的中心，不是 Route4 的中心**。两张地图共用同一份
   `LAYOUT_POKEMON_CENTER_1F`（砖块、PC 格子全一样），所以 M886-M888 三个存储场景
   在 Route4 上照样 0 px —— 因为它们整屏都是存储界面。**这一屏把野外露出来了**：
   Viridian 的中心里是护士 (7,2)、绅士 (12,5)、角落的男孩 (4,7)、四处走的年轻人
   (2,3)；Route4 的中心里却是卖鲤鱼王的秃头大叔 (1,3)、男孩 (5,4)、青年 (14,4)、
   报纸 (12,6) —— 端口照 Route4 画就会多出两个 ROM 没有的 NPC（实测 5267 px）。
2. **420 帧与 150 帧都是"把姿态停到同一格"**。角落那个男孩是
   `MOVEMENT_TYPE_LOOK_AROUND`：原作 `MovementType_LookAround_Step4` 每
   `gMovementDelaysMedium[Random() & 3]`（16-64）帧用 `directions[Random() & 3]`
   换一个朝向（`data/../event_object_movement.c:3017-3064`），而 `EventScript_PC`
   开头的 `lockall` 一按 A 就把所有物件**冻住**（"lockall freezes all object events
   except the player immediately"，`src/scrcmd.c:1193`）—— 冻的是哪张脸取决于那次
   走路的 RNG。实测（对端口的 stand-in 比像素）：按 A 前空等 0-200 帧冻的是**正脸**
   （差 66 px，就在左下角那 14x10 里），380-500 帧冻的是**侧脸**（0 px），540 帧又
   换了（57 px）—— 420 落在 0 px 那段的中间。端口那
   一侧的 stand-in（`NpcMovement::LookAround`：`[Down,Up,Left,Right][i % 4]`）是
   一次到位、之后不再换 —— 但它在**出生冷却**（`24 + (i*11)%48`，最多 71 帧）
   走完前仍是初始的 Down，所以端口驱动要先等 150 帧（并断言男孩确实是 left），
   否则抓到的会是 Down 那张脸（**这个坑真的踩到过**：同一份驱动在
   `bedroom,pc_storage_menu,…` 三个场景的会话里 0 px，在七个场景的会话里变成
   66 px —— 差别只是按键前那几十帧里冷却有没有走完）。

## 3. 逐帧数字

* 新场景：`bedroom,pc_storage_menu,pc_storage_menu_deposit` ⇒ **两张全 0 px**，
  校准 3/3（`oracle_3scenes_report.json`）。
* 父亲点名的四个 + 新场景：`bedroom,pc_pokemon_storage,pc_storage_empty,pc_item_storage,pokecenter`
  ⇒ **五个全 0 px**；同一次里的两个新场景当时还是旧驱动，报 66 px
  （`oracle_7scenes_report.json` 就是那次七场景的报表，也是 §2 第 2 条那个坑的证据）。
* **全 56 场景（电池里的那一跑）**：exit 0，**56 个全 pass**，其中
  `pc_storage_menu` / `pc_storage_menu_deposit` 都是 **0 px**，点名的五个也都是
  0 px；其余非零的是既有的动画余量（`battle_move_anim` 182 px、`summary_flip`
  26 px、`starter_yesno` 20 px、`naming_screen` 19 px、`intro_gender` 6 px、
  `save_prompt` 2 px）。日志 `oracle_56scenes.log`、报表
  `oracle_56scenes_report.json`。
* 五行 + wrap：见 §1 的表（全 0 px）。

## 4. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1355 passed / 0 failed / 10 ignored**（M889 新增三条：窗口/五行/光标/描述落位、环绕与 SEE YA!/B 收尾、这一屏画在野外之上；另有五个旧单测从关卡 PC 挪到卧室 PC，见 §5） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle 七场景（四个点名 + `bedroom` + 两个新场景） | exit 0，点名四个 **0 px**（当时的两个新场景因 §2 的冷却问题报 66 px，已修；`oracle_7scenes_report.json`） |
| oracle 全 56 场景（严格模式） | exit 0，**56 个全 pass**，两个新场景 **0 px**，`oracle_56scenes.log` / `oracle_56scenes_report.json` |
| `python3 scripts/content_regression.py` | **37/37**，exit 0 |
| `python3 scripts/playthrough_frlg.py` | **13/13，711.4 s，exit 0**（467 场战斗、6 次白屏；`playthrough.log`） |
| `bash scripts/battery.sh --out /tmp/m889/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，30 分 6 秒，exit 0**（oracle 448 s 全 56 场景、playthrough 712 s 13/13；`battery.log`） |

## 5. 还欠的 / 不确定

1. **DEPOSIT / MOVE MONS / MOVE ITEMS 三行没有自己的屏**。原作 `EnterPokeStorage(option)`
   给三种模式各一套界面（deposit 带队伍列、move 是搬运视图）；端口的箱子页是 M346
   那套混合占位，所以这三行现在都落到它上面 —— 与原作"选哪行都进箱子"这一层是
   一致的（A 之后的行为），但进去之后的屏不是原作那一屏。
2. **「Which PC should be accessed?」这一层没有建模**。原作关卡 PC 先出
   SOMEONE'S PC / PLAYER'S PC / … 的选择器，端口直接从它这一步之后的存储根菜单开始；
   代价是**关卡 PC 现在没有通往 ITEM STORAGE / MAILBOX 的路**（原作走 PLAYER'S PC）。
   端口的物品 PC 那一串屏仍可从**卧室**那台 PC 进（M883），五个旧单测因此搬到了卧室
   （`pokemon_center_pc_storage`、`item_pc_icon_…`、`item_pc_cancel_…`、
   `item_pc_select_…`、`pc_heal_and_badge_count`）。
3. **存档员桌（`gText_PartyFull` / `gText_JustOnePkmn`）没做**：原作 WITHDRAW 在队伍
   满 6 只、DEPOSIT 在队伍只剩 1 只时把描述换成这两句（`STATE_ERROR_MSG`），端口没有
   这一态（要接的话得先有队伍满/只剩 1 只的固定装置）。
4. **换箱子（JUMP）与箱子标题菜单仍未建模**；光标换行时的
   `FillWindowPixelBuffer` + 重印（原作会连描述框一起重印）端口是整屏重画，视觉等价。
5. **从箱子页收尾回来时，光标不回到"刚才进去的那一行"**。原作有两个全局：
   `sPreviousBoxOption = GetCurrentBoxOption()`（`CB2_ExitPokeStorage`，
   `pokemon_storage_system_menu.c:398`）与 `FieldTask_ReturnToPcMenu`
   （:362-370，把 `tSelectedOption` 设回去），所以从 DEPOSIT 进去、退出来光标仍在
   DEPOSIT；端口在 `PcExit::Load` 收尾时统一 `cursor = 0`（这行是 M883 那台卧室 PC
   留下来的）——只影响"从第 1-3 行进去再退出来"这一条路，本轮没动它。
5. **`LOOK_AROUND` 仍是端口自己的 stand-in**（每个物件一个固定朝向，不随时间换脸），
   原作是随机换脸 —— 见 §2 第 2 条：这一屏能 0 px 靠的是"双方在同一时刻都停在同一
   张脸上"，不是因为端口把换脸实现了。真要实现，得让 `MovementType_LookAround` 用
   端口自己的 RNG/时钟走 16-64 帧的延迟表，而且**不能**用 `i % 4` 这种依赖会话索引
   的规则（同一张地图在不同会话里索引会不同）。
6. **卧室那台 PC 的根页仍是 M883 的 stand-in**（`POKéMON STORAGE` / `ITEM STORAGE` /
   `HEAL POKéMON` / `CLOSE`）：原作 `BedroomPC` 是三项（ITEM STORAGE / MAILBOX /
   TURN OFF）的 `sWindowTemplate_TopMenu_3Items` 菜单，`HEAL POKéMON` 更是端口自己
   加的。本轮不动它（M883 的场景与单测都挂在上面）。
