# M883 — 两块 PC 屏：物品存储进 0 px 门控；Bill's PC 的现状与卡点

日期：2026-09-22。范围：`tools/firered-asset-converter/convert.py`
（新增 `extract_item_pc_screen`）、`assets/item_pc/bg.bin`（新资产）、
`assets/item_icons.bin`（重生成）、`scripts/gen_item_icons.py`（5 位通道）、
`crates/firered-data/src/{battle_gen.rs,battle_bg.rs}`、
`crates/firered-app/src/{game.rs,battle.rs}`、`scripts/visual_oracle.py`
（新场景 `pc_item_storage`）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`
（场景数 51 → 52）、`docs/regression-m883/`（证据）。

上一轮（M881/M882）把战斗与摇晃收完，`visual_oracle.py` 的 52 个场景里**PC 一块屏
都没有** —— 而道具 PC 就在游戏第一间房（主角卧室）。本轮把它补上，并顺手查清
Bill's PC 那一屏为什么这轮还上不了。

## 1. 场景怎么造的

### 1.1 ROM 侧（`rom_pc_item_scene_lines`）

卧室那台 PC 是 map 的 bg event（`PalletTown_PlayersHouse_2F_EventScript_PC`，
(1,1)），所以从 `bedroom.ss1` 走过去就行：

```
load bedroom.ss1, wait 30
hold LEFT 200, wait 30      # 西墙停在 x=1（不会漂）
hold UP 200,  wait 30       # 上到 (1,2)，面朝 (1,1) 的 PC
hold A 4 + wait 120  × 4    # 交互 → 开机语 → BedroomPC → ITEM STORAGE → WITHDRAW ITEM
wait 30, shot
```

A 按几次是**扫出来的**（`/tmp/m883/rom_pc_sweep.py`：每次按完停 120 帧拍一张，
逐张与物品列表那张比）：`p1` 37046 px、`p2` 35802、`p3` 35574（都没到），
**`p4` = 0 px（就是物品列表）**，`p5` 11087（已经把光标那一行的
WITHDRAW / GIVE / CANCEL 菜单开出来了）、`p6` 9978、`p7` 2567。
120 帧的间隔远长于一行字（4 帧/字）打完所需，所以不会被吞。

### 1.2 端口侧

`rust_scenes` 里的新块（放在整条链的**最后**，并且走之前把终端关掉 —— PC 开着会
把后面场景的 START/A 全吞掉，M883 之前就是这么把 `bag_open` 弄红的）：

```
warp PalletTown_PlayersHouse_2F (1,2); face up; A×N 直到 mode == "pc"
tap down            # 根页 0：POKéMON STORAGE → ITEM STORAGE
tap a  → pc_page == 2（物品子菜单）
tap a  → pc_page == 3（WITHDRAW 的列表）
capture
…然后 tap b 直到退出终端（3 → 2 → 0 → 关）
```

### 1.3 结果

`python3 scripts/visual_oracle.py --scenes bedroom,bag_open,field_party,field_party_menu,summary_info,summary_moves,pc_item_storage,pokecenter`
→ **exit 0，八张全 0 px**（`pokecenter` 的 17..63/52..71 那一块是既有的
游荡 NPC 排除带，不在本轮范围）。新场景那两张对比图：
`docs/regression-m883/{rom,ours}_pc_item_storage.png`。

## 2. 照出来并修掉的东西（六条）

1. **这一屏根本没有底图**。原作的物品 PC 是 BG1 的一张整屏美术
   （`graphics/item_pc/bg.png` + `bg.bin` + `gItemPcBgPals`）：橙色
   WITHDRAW/DEPOSIT 牌、列表窗的框与横线纸、右侧绿色滚动条、底部蓝描述带。
   `ItemPc_InitWindows` 把每个窗口都用 index 0 填（`FillWindowPixelBuffer(i,
   0x00)`，透明），所以窗口只是文本框 —— 屏幕上看到的就是这张图。
   新增 `extract_item_pc_screen`（对照 `extract_bag_screen` 的体例）把它合成成
   `assets/item_pc/bg.bin`（240×160 RGBA，153600 B），生成表里加
   `ITEM_PC_BG`、`battle_bg::item_pc_bg()`。调色板取自 PNG 自身的 48 色，按 GBA
   的 5 位通道回写（`(c >> 3) << 3 | (c >> 5)`）—— 逐字节对得上真机那一帧
   （背景部分 92.2% 的像素与真机完全相同，其余是画在上面的文字与精灵）。
   端口原来画的是自绘面板（`draw_panel`，白底 + 灰框）。
2. **新游戏的 PC 里没有 POTION**。原作 `NewGameInitPCItems`
   （src/player_pc.c:129-137）给新档的 PC 塞一个 POTION；端口让 `pc_items` 空着，
   所以这一屏只剩 CANCEL 一行（真机是 "POTION ×1" + CANCEL）。现在构造时给上。
3. **物品图标的调色板差 1**。`scripts/gen_item_icons.py` 直接把 PNG 的 8 位值写进
   资源，而真机是 5 位通道展开后的值（POTION 瓶身真机 (132,99,173)，端口
   (131,98,172)，每个通道少 1）。生成器现在做 5 位展开，`item_icons.bin` 重生成。
4. **ListMenu 的 ▶ 光标画错了**。原作那是**字形**：十行、最宽五行、深灰主体 +
   浅灰影（`cursorPal` 2 / `cursorShadowPal` 3），屏幕位置 (58, y+2)；端口用的是
   7×7 单色三角（`draw_cursor`）且位置差 1。新增 `battle::draw_list_cursor`
   （十行的字形表），物品 PC 的两处光标改用它。
5. **行文字与数量的颜色/写法**。行文字是深灰 (99,99,99) + 浅灰影 (214,214,206)
   （`sTextColors[1]`），端口原来是无影的单色；数量是 `gText_TimesStrVar1`
   （"×" + 右对齐三位数字，`ConvertIntToDecimalStringN(…, RIGHT_ALIGN, 3)`），
   端口原来写 "xN"（数字挤在 "x" 后面）。
6. **描述与牌子的排版**。描述是白字 + 深灰影（`sTextColors[3]`）、从窗口 1 的
   (0,3) 起、**14 像素一行**（端口原来画在自绘面板上、深色字、15 像素一行）；
   牌子上的 "WITHDRAW\nITEM" 是 FONT_SMALL 白字 + 深灰影、14 像素一行
   （`ItemPc_PrintWithdrawItem`，item_pc.c:578-581）。存入那一屏的牌子是
   "DEPOSIT ITEM" 且**居中**（bag.c:236-237）—— 这条只有源码依据，没有场景门控。

## 3. Bill's PC（宝可梦存储）这一轮**没上**，卡在三处

任务书要的两块屏，第二块这轮只做到"查清为什么不能像第一块那样顺手做掉"：

1. **端口那一屏是自绘的占位**。`PcMenu::page == 1` 画的是自己的一套布局
   （"BOX1 0/30 <1>" 标题带 + 30 个凹槽框 + 壁纸 + 一行 "Welcome to the POKéMON
   PC!"），证据图 `docs/regression-m883/port_box_page.png`。原作的存储屏是另一套
   美术与排版：`graphics/pokemon_storage/` 的 `menu.png`/`menu.bin`（界面
   tilemap）、`interface.pal`、`party_slot_empty.bin`/`party_slot_filled.bin`
   （队伍格）、`cursor.png`/`cursor_shadow.png`、`scrolling_bg.png`（壁纸层）
   外加 16 张壁纸（端口只有壁纸那一层，M336）。把它做到 0 px = 把整块存储界面
   （底图 + 队伍格 + 箱子格 + 光标 + 消息窗 + 箱子名文字）搬过来，
   比物品 PC 这一屏大一档。
2. **入口在原作里不是宝可梦中心**。原作开 storage 的是 **`MB_PC`（0x83）metatile**
   （`GetInteractedMetatileScript` → `EventScript_PC`）；全份地图数据里带 `MB_PC`
   的只有 `gTileset_Building` 的 id 196/198，落在**民宅**（House5 系：Celadon /
   Lavender / Saffron 那几间 + Copycat 家），**没有任何宝可梦中心有**（逐格解码与
   ROM 实测见 `docs/regression-m883/mb_pc_scan.txt`）。
3. **端口那边两个方向都不对**：它把"宝可梦中心的 (12,7) 桌子"硬编码成 PC
   （`game.rs` 的 `_PokemonCenter_1F` 分支），而 ROM 在同一格按 A 什么都不会发生
   （走到 (12,8) 面朝上、A 按 7 次，屏幕一直停在场上）；反过来，原作真正能开
   storage 的 `MB_PC` 格端口**完全没建**（`metatile_texts.rs` 的注释里写着这五行
   "not here"）。

所以 Bill's PC 想上门控，需要三件事一起做：**给端口补 `MB_PC` 交互**（这会顺手修掉
"中心桌子凭空是 PC"这条），**找一个民宅 savestate**（House5 / Copycat 家）当固定装置，
以及**把存储屏整块搬过来**。这是一轮自己的活，本轮没做，也**没有**把它塞进
`SCENES` 里当红场景 —— 场景表里只有真能 0 px 的那 52 个。

（这条不是"顺手能修"的：改 `MB_PC` 会把端口现有的中心 PC 行为拿掉，
`the_pc_terminal_boots_with_its_own_cue` 等几条单测与内容回归都建在它上面，
得连它们一起改；留给下一轮。）

## 4. 单测

| 单测 | 钉住的 |
|---|---|
| `game::tests::a_new_game_pc_carries_one_potion`（新） | 新档的口袋 PC 里有 1 个 POTION（`NewGameInitPCItems`），且只有它 |
| `game::tests::the_item_pc_screen_draws_the_rom_background`（新） | 物品屏画的是 ROM 的 BG（(20,12) 就是那张图的橙色 (231,132,41)，不是面板）；▶ 光标第一行的两色 (99,99,99)/(214,214,206) 在 (58,12)/(59,12)；描述带里白字与深灰影各 >200 px（不是深色字画在白面板上） |
| `game::tests::item_icon_palettes_carry_the_gba_five_bit_values`（新） | 图标调色板是 5 位通道值：POTION 的瓶身有 (132,99,173)、没有 PNG 的原值 (131,98,172) |
| `game::tests::pokemon_center_pc_storage`（改） | 原有的存取/取出/交出流程按"PC 里本来就有 1 个 POTION"重算（原来假设 PC 是空的） |

`cargo test -p firered-app --lib`：**1348 passed / 0 failed / 10 ignored**
（M882 的 1345 + 3 条新单测）。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1348 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle `bedroom,bag_open,field_party,field_party_menu,summary_info,summary_moves,pc_item_storage,pokecenter` | **exit 0，八张全 0 px**（`pokecenter` 那块是既有排除带） |
| `python3 scripts/content_regression.py` | **37/37，exit 0**（含 `bedroom_pc`） |
| `python3 scripts/playthrough_frlg.py` | **13/13，842.9 s，exit 0** |
| `bash scripts/battery.sh --out /tmp/m883/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，28 分 26 秒，exit 0**（`oracle` 284 s 全 **52 场景** —— 新场景在整场会话里也 0 px；`playthrough` 827 s 13/13） |

（`assets/item_icons.bin` 重生成后 `bag_open` 仍然 0 px —— 那一屏的物品图标颜色本就
落在 5 位格点上，所以这次修正只对像 POTION 这种非格点颜色可见。）

## 6. 还欠的 / 不确定

* **Bill's PC 那一屏**（§3）：要么整块搬存储界面，要么先只做"第一屏"；无论哪条，
  入口都得先补 `MB_PC`，顺带修掉"中心桌子凭空是 PC"。
* **`pc_item_storage` 的 A 次数依赖驱动**：4 次是按当前 savestate + 120 帧间隔扫出来
  的；换 savestate 或改间隔都要重扫（注释里写了）。抽签式的偏差不会静默通过 ——
  比的是整屏。
* **存入那一屏（page 4）的牌子**（"DEPOSIT ITEM" 居中）只有源码依据、没有场景门控；
  它的列表、数量提示与 GIVE 分支沿用原有单测。
* **物品 PC 的其它子屏**（数量提示、GIVE 的选怪页、SELECT 换位）本轮没上场景，
  只有既有单测覆盖。

（场景表里的顺序：新块排在 `bag_open` 之后 —— 整场会话里各场景共用一台游戏，
它必须自己在最后把终端关掉，否则后面场景的 START/A 会被 PC 吞掉。第一次排到
`starter_yesno` 之后时就是这么红的：进块时那个 YES/NO 框还开着，A 全被它吃掉。）
