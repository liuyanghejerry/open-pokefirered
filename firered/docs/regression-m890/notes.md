# M890 — 「Which PC should be accessed?」选择器（`CreatePCMenu`）与两条路

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`PcMenu` 的
`selecting` / `nested` / `box_option`、`pc_selector_rows` / `pc_selector_width` /
`draw_pc_selector`、page 0 的分支、`EventScript_PC` 那两处 metatile 调用、
`pc_select` / `pc_leaving` 两个调试字段、六条单测与若干旧单测的驱动）、
`scripts/visual_oracle.py`（新场景 `pc_selector` + 三个存储场景的驱动更新）、
`scripts/battery.sh` 与 `docs/TEST_REGRESSION.md` 的场景数、`docs/regression-m890/`。

## 1. `EventScript_PC` 那条链：每一句文案与每个分支

`data/scripts/pc.inc`（行号即该文件）+ `src/script_menu.c` + `src/player_pc.c`：

| # | 脚本 / 代码 | 屏幕 | 端口 |
|---|---|---|---|
| 1 | `EventScript_PC`（:1-12）：`goto_if_questlog` / `lockall` / `goto_if_set FLAG_SYS_PC_STORAGE_DISABLED, EventScript_PCDisabled`（:16-19 那条"这台 PC 现在不能用"，一岛 1F 用） | — | 不做 questlog 分支；`FLAG_SYS_PC_STORAGE_DISABLED` 分支没接（没有场景走到） |
| 2 | `setvar VAR_0x8004, 0` + `special AnimatePcTurnOn`：`Task_AnimatePcTurnOn` 每 6 帧翻一次屏幕、五态后停在**亮**（`PcTurnOnUpdateMetatileId` 读 `VAR_0x8004`：0 = 通用机器的 `PCOff` 0x062 → `PCOn` 0x063，1/2 = 玩家自己那台的 0x28F → 0x28A） | 地图上那格机器点亮 | ✅ `start_pc_turn_on()` + `setvar VAR_0x8004, 0`（**这行必须有**：卧室那台的脚本会把变量留成 1，见 §4） |
| 3 | `playse SE_PC_ON` | — | ✅ |
| 4 | `msgbox Text_BootedUpPC` = "{PLAYER} booted up the PC." | 野外对话框一页 | ❌ **不画**（端口直接从选择器开始，见 §5） |
| 5 | `EventScript_PCMainMenu`（:21-27）：`message Text_AccessWhichPC` = "Which PC should be accessed?" + `waitmessage` + `special CreatePCMenu`（`src/script_menu.c:977`）+ `waitstate` | **选择器**：就地开一张窗口 + 底下那口野外对话框 | ✅ 本切片的主角，见 §2 |
| 6 | `switch VAR_RESULT`（:29-38）：0 → 存储，1 → 玩家自己的 PC，2 → 大木的 PC，3 → 名人堂，4 与 `SCR_MENU_CANCEL` → 关机 | 选择器的行 | ✅ 行映射见 §2；2/3 的屏没做（见 §5） |
| 7 | 0：`EventScript_AccessPokemonStorage`（:48-58）：`playse SE_PC_LOGIN` → `call_if_unset FLAG_SYS_NOT_SOMEONES_PC, EventScript_AccessSomeonesPC`（"Accessed Someone's PC."）/ `call_if_set …, EventScript_AccessBillsPC`（"Accessed BILL's PC."）→ `msgbox Text_OpenedPkmnStorage` = "POKéMON Storage System opened." → `special ShowPokemonStorageSystemPC` → `waitstate` → 回 :21 | 两句对话框，然后 M889 的五根菜单 | ⚠️ **两句不画**（§5）；直接进 M889 的根菜单（`selecting = false`，`page = 0`） |
| 8 | 1：`EventScript_AccessPlayersPC`（:40-46）：`playse SE_PC_LOGIN` → `msgbox Text_AccessedPlayersPC` = "Accessed {PLAYER}'s PC." → `special PlayerPC`（`src/player_pc.c:163`，三项：ITEM STORAGE / MAILBOX / TURN OFF）→ `waitstate` → 回 :21 | 玩家 PC 的菜单 → 物品存储那一串屏（M883） | ✅ 复用 M883 那台菜单当"玩家自己的 PC"（`kind = Bedroom`、`nested = true`）；它的收尾回选择器 |
| 9 | 2：`EventScript_AccessProfOaksPC`（:88-101）：`goto_if_unset FLAG_SYS_POKEDEX_GET, EventScript_TurnOffPC` → "Accessed PROF. OAK's PC." → "Have your POKéMON rated?" YES/NO → 评分页 → "Closed link to PROF. OAK's PC." → 回 :21 | 评分页 | ❌ 行会出现（图鉴 flag 决定），A 只回选择器（§5） |
| 10 | 3：`EventScript_AccessHallOfFame`（:73-86）：`goto_if_unset FLAG_SYS_GAME_CLEAR, EventScript_TurnOffPC` → `special HallOfFamePCBeginFade` → 名人堂 PC | 名人堂 PC | ❌ 同上 |
| 11 | 关机：`EventScript_TurnOffPC`（:78-85）`setvar VAR_0x8004, 0` + `playse SE_PC_OFF` + `special AnimatePcTurnOff`（把机器写回 `PCOff`）+ `releaseall` | 回野外 | ✅ `PcMenu` 关闭时做（仅 `kind == Field` —— 卧室那台有自己的脚本） |

**"两个 PC" 的条件**（`CreatePCMenuWindow`，`src/script_menu.c:986-1034`）：

| 行 | 文案 | 条件 |
|---|---|---|
| 0 | `gText_SomeoneSPc` = "SOMEONE'S PC" / `gText_BillSPc` = "BILL'S PC" | `FLAG_SYS_NOT_SOMEONES_PC` 清 / 置（`EventScript_AccessPokemonStorage` 那两句同源） |
| 1 | `gText_SPc` = "{PLAYER}'s PC"（`Menu_PrintFormatIntlPlayerName`，menu2.c:495；名字 5 字时走 `AddTextPrinterParameterized5`，间距都是 0 ⇒ 与普通打印机等价） | 恒有 |
| 2 | `gText_ProfOakSPc` = "PROF. OAK's PC" | `FLAG_SYS_POKEDEX_GET` |
| 3 | `gText_HallOfFame_2` = "HALL OF FAME" | `FLAG_SYS_GAME_CLEAR`（此时窗口高度按 5 行算，且大木那行**无条件**也印） |
| 末行 | `gText_LogOff` = "LOG OFF" | 恒有，y = 2 + 16×(行数−1) |

窗口：`CreateWindowFromRect(0, 0, windowWidth, numItems * 2)` ⇒ tilemap (1,1) = 内容
px **(8,8)**、宽 **13 格**（`FLAG_SYS_POKEDEX_GET` 时 14；`GetStringTilesWide(gText_SPc)`
落到 `switch` 的 `default` 支），高 **2 格/行**；框用 `SetStdWindowBorderStyle` =
`DrawStdFrameWithCustomTileAndPalette(STD_WINDOW_*)`，与 M889 的窗口**同一套用户窗框**。
**"直接开某一个"**：卧室那台（`PalletTown_PlayersHouse_2F` 的 `special BedroomPC`，
`src/player_pc.c:151`）**不经选择器**，直接进玩家 PC 菜单 ✓ 端口照旧；
一岛的 `EventScript_PCDisabled` 是"别开"那条 ✓ 端口没接（见 §5）。

## 2. 选择器怎么落的（端口）

* `PcKind::Field` 的 `PcMenu` 现在开局就带 `selecting = true`：A 上门 → 选择器 →
  （选完）才是 M889 的根菜单，page 依旧 0（`over_the_field()` 那条绘制分发不用改，
  两者都盖在野外的世界帧之后）。
* 行由 `pc_selector_rows(game)` 现算（三个 flag + `game.player_name`），窗口宽由
  `pc_selector_width` 给，经 `PcMenu::draw` 的参数 `selector: &PcSelector` 传进去
  （`draw` 拿不到 `FireRedApp`，这些数据由 `Game::draw_pc_overlay` 现取）。
* 输入照 `CreateMCMenuInputHandlerTask`（src/script_menu.c:787-843）：
  **`tWrapAround = count > 3`** —— 三行不环绕、四/五行环绕；A 给出行号、B 是
  `SCR_MENU_CANCEL`；0/1 两行各 `playse SE_PC_LOGIN`（脚本里 :34/:43），
  末行与 B 一样关机（`EventScript_TurnOffPC`）。
* 收尾回环：M889 的根菜单 SEE YA!/B 现在**不再关终端**，而是回选择器
  （`EventScript_AccessPokemonStorage` 的 `goto EventScript_PCMainMenu`）；玩家 PC
  那台菜单的 CLOSE/B 同理（`nested` 记着"它是选择器开出来的"）。只有选择器自己的
  LOG OFF/B 才真的关掉终端并灭灯。

**实测**（`docs/regression-m890/cmp_pc_selector.png`，双方 5-bit 量化后逐像素）：

```
pc_selector: 0 px   （窗口 (8,8) 104x48、三行 pen (16, 10/26/42)、▶ (9,12)、
                     底部 "Which PC should be accessed?" pen (16,121)）
```

## 3. 两条路 + 光标回位

* **Bill's PC（存储）**：选择器第 0 行 → 根菜单 → 第 0 行 → 箱子 ✓（`pc_pokemon_storage`
  与 `pc_storage_empty` 两个场景改了两处驱动后仍 0 px）。
* **ITEM STORAGE（玩家 PC）**：选择器第 1 行 → M883 那台菜单 → ITEM STORAGE →
  物品子菜单 → 列表 ✓ —— **关卡 PC → 物品存储这条路补回来了**（M889 §5 欠的那条）。
  单测 `the_pc_selector_opens_both_paths` 走的就是它，两个方向的收尾也都测了。
* **`sPreviousBoxOption`**：`CB2_ExitPokeStorage` 的
  `sPreviousBoxOption = GetCurrentBoxOption()`（pokemon_storage_system_tasks.c:398）
  由端口在进箱子那一下记进 `box_option`，`PcExit::Load` 收尾时交回
  （`FieldTask_ReturnToPcMenu`，:362-370）——从第 2 行（MOVE POKéMON）进去、退出来，
  光标就停在第 2 行 ✓（单测 `the_storage_root_menu_remembers_the_row_it_left`）。

## 4. 踩到的两个坑

1. **选择器那一屏也要等灯亮**：M890 让关卡 PC 也走 `AnimatePcTurnOn`，而那一格
   （11,1）在 (11,2) 的镜头里**露在选择器窗口之外**（窗口只到 x 120）。第一版抓帧
   在开机第 30 帧，闪灯还没停在"亮"上 ⇒ 168 px（bbox 就在那格机器上）；改成
   `g.step(60)` 后 0 px。
2. **`VAR_0x8004` 是全局的**：`PcTurnOnUpdateMetatileId` 按它选通用机器（0x062/0x063）
   还是玩家自己那台（0x28F/0x28A）。卧室那台的脚本会把它写成 1
   （`PalletTown_PlayersHouse_2F/scripts.inc:38`），而同一个会话里先跑过卧室/物品 PC
   的场景 —— 于是关卡的终端点亮的是**玩家自己那台**的 metatile，那一格画出来是另一种
   砖 ⇒ 168 px。照 `EventScript_PC` 补上 `setvar VAR_0x8004, 0` 才对齐（关机那侧
   `EventScript_TurnOffPC` 也一样）。

## 5. 逐帧数字

* `bedroom,pc_selector,pc_storage_menu,pc_storage_menu_deposit,pc_pokemon_storage,pc_storage_empty,pc_item_storage,pokecenter`
  ⇒ **八个全 0 px**，校准 3/3（`oracle_8scenes_report.json`）。
* **全 57 场景（电池里的那一跑）**：exit 0，**57 个全 pass**，其中
  `pc_selector` 与点名的七个（`bedroom`、`pc_storage_menu`、
  `pc_storage_menu_deposit`、`pc_pokemon_storage`、`pc_storage_empty`、
  `pc_item_storage`、`pokecenter`）都是 **0 px**；其余非零的仍是既有动画余量
  （`battle_move_anim`、`summary_flip`、`starter_yesno`、`naming_screen`、
  `intro_gender`、`save_prompt`）。日志 `oracle_57scenes.log`、报表
  `oracle_57scenes_report.json`。

## 6. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1360 passed / 0 failed / 10 ignored**（M890 新增五条：flag 决定的行、窗口与提示落位、两条路、光标回位、关卡机器的点灯/灭灯；另有九个"从关卡 PC 进箱子"的旧单测各补了一次选择器的 A） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle 八场景（点名四个 + `bedroom` + 新场景 + 三个存储场景） | exit 0，**八个全 0 px**（`oracle_8scenes_report.json`） |
| oracle 全 57 场景（严格模式） | exit 0，**57 个全 pass**，`pc_selector` 与七个 PC 场景 **0 px** |
| `python3 scripts/content_regression.py` | **37/37**，exit 0（含 `bedroom_pc`） |
| `python3 scripts/playthrough_frlg.py` | **13/13，836.2 s，exit 0**（467 场战斗、6 次白屏；`playthrough.log`） |
| `bash scripts/battery.sh --out /tmp/m890/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，32 分 3 秒，exit 0**（oracle 460 s 全 57 场景、playthrough 837 s 13/13；`battery.log`） |

## 7. 还欠的 / 不确定

1. **"PLAYER booted up the PC." 与两句 "Accessed…" / "POKéMON Storage System opened."
   没有画**：端口从 A 上门直接到选择器，选完直接切屏（原作这三处各是一页对话框，
   共多三次 A）。要接的话是给 `PcMenu` 加一个"先显示这几页"的状态机——本轮按"切小"
   没做，**四句文案见 §1 的表**。
2. **大木的 PC（评分）与名人堂 PC 只有行、没有屏**：两个 flag 打开时选择器会把行列出来
   （与原作一致），但 A 不切屏（原作的评分页与名人堂 PC 都没建模）。端口的图鉴评分文
   字（`firedred_data::pokedex::oaks_rating`）已经有了，将来接得起来。
3. **玩家 PC 那台菜单仍是 M883 的 stand-in**（`POKéMON STORAGE` / `ITEM STORAGE` /
   `HEAL POKéMON` / `CLOSE`），不是原作 `PlayerPC` 的三项（ITEM STORAGE / MAILBOX /
   TURN OFF）——所以"玩家 PC"这条路里比原作多出 `POKéMON STORAGE` 与 `HEAL POKéMON`
   两行，少 MAILBOX。这一轮按"切小"没动它（动了会牵到 M883 的场景与
   `content_regression` 的 `bedroom_pc`）。
4. **`FLAG_SYS_PC_STORAGE_DISABLED`（一岛那句"usual PC services unavailable"）没接**：
   没有场景走到那条分支。
5. `pc_leaving`（「Continue BOX?」的行号）与 `pc_select` 现在都进了调试状态，是给驱动器
   用的（B 在提示上只是**取消**，要退出必须 DOWN + A 选 NO）。
