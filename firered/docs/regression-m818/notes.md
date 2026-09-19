# M818 — 新物种的图鉴页：捕获链最后一块（`displaydexinfo`）

## 缺口

`BattleScript_SuccessBallThrow`（data/battle_scripts_2.s:78-82）里
`printstring STRINGID_PKMNDATAADDEDTODEX` 之后还有一条 `displaydexinfo`：
`Cmd_displaydexinfo`（src/battle_script_commands.c:9662-9700）白闪一下，交给
`DexScreen_RegisterMonToPokedex`（src/pokedex_screen.c:3306-3324）——把该物种
**所属栖息类别的页面**摆出来（`DexScreen_CreateCategoryListGfx(TRUE)`），
选择光标落到新那一格上（`DexScreen_CreateCategoryPageSelectionCursor`，30 帧的
入场），随后 `DexScreen_DrawMonDexPage(TRUE)` 翻到条目页；玩家按 A/B 关掉
（`DoClosePokedex`），战斗才继续（接着是 `trygivecaughtmonnick`）。

端口此前只在捕捉后往 `dex_caught` 里记一笔，屏幕上什么也没有。

## 落地

- `game.rs`：`open_dex_entry(species)`——按 `dex_categories_gen::DEX_CATEGORY_PAGES`
  找到该物种的（类别、页、格），把端口的 Pokédex 菜单直接摆到那一页
  （`MenuState::DexCategory` + `dex_category/dex_page/dex_slot`），不走 START 菜单
  那套载入/淡入梯度（原作的登记页也是白闪之后直接出现）。
  看完按 B 退出来就是野外——和从 START 菜单开图鉴完全同一条路。
- 顺序照原作：`displaydexinfo` 在 `trygivecaughtmonnick` **之前**。起名问句仍然是
  战斗里问的（M817），所以端口把"Naming"推迟到图鉴页关掉之后：
  `pending_nickname` 记着答案，`dex_entry_open && menu.is_none()` 时在野外那一帧
  交棒给起名画面（`open_caught_mon_naming`）。
- 调试状态：`menu.state` 对四个图鉴状态（`Dex` / `DexArea` / `DexCategory` /
  `DexDetail`）改报 `"dex"`——此前它们落在 `"other"`，而驱动把 `"other"` 当成
  "宝可梦动作窗"，于是会在图鉴页面上乱按键（跑通流程 m11 就是这么红的）。

## 测试

- `game.rs::the_catch_asks_for_a_nickname_in_the_battle`（改）：两半都先断言
  `dex_entry_open`（新物种的登记页起来了）、关掉它之后再看向导——NO 不开起名画面，
  YES 开（并且是**在关掉图鉴页之后**开，即原作的先后）。
- 跑通流程里 `frlg.py::party_lead` 学会先 B 掉遗留的 `"dex"` 页（`clear_prompts` /
  `nav_to` 本来就会对 `mode == "menu"` 按 B）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1230 passed / 0 failed / 5 ignored** |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（501.0 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明与还欠的

- 原作的登记页还有两点没做：**白闪**（`BeginNormalPaletteFade(…, 16, RGB_WHITE)`）
  与**选择光标的 30 帧入场动画**，以及紧接着自动翻到的**条目页**（`DexScreen_DrawMon
  DexPage`）；端口把页面摆上去、光标停在那一格，条目页要玩家自己按 A。
- 到此捕获链（Gotcha → 图鉴那行 → 登记页 → 起名问句 → 入队/进电脑那行 → 起名画面）
  已经齐全。
