# M884：MB_PC（0x83）的真实归属 —— 更正 M883 的扫描（属性是 4 字节/条）

日期：2026-09-22。**这份更正 `docs/regression-m883/mb_pc_scan.txt` 的结论。**

## 1. 我 M883 扫错在哪

M883 我把 `metatile_attributes.bin` 当**每 metatile 2 字节**读（`a & 0xFF`），于是
得到"MB_PC 只在 `gTileset_Building` 的 id 196/198、落在民宅、**宝可梦中心没有**"。
错的：

* **属性是每 metatile 4 字节**（`data/tilesets/primary/building/metatile_attributes.bin`
  2560 B，而 `metatiles.bin` 10240 B / 16 = **640** 个 metatile → 2560/640 = 4 ✓），
  行为字段是 **`a & 0x1FF`** —— 这正是端口 `crates/firered-data/src/maps.rs:155-179`
  的 `parse_metatiles` 的解码方式（端口的招牌/柜台/遇敌行为都靠它，可信）。
* 2 字节读数在 index 196 命中的其实是 metatile 98 的字节 —— **196 = 98 × 2**，
  也就是说我读到的那个 "196/198 是 MB_PC" 其实就是 **98/99** ✓。
* `NUM_METATILES_IN_PRIMARY = 640`（不是 512 ✗）—— 端口的常量也是 640
  （`maps.rs:36`）。

## 2. 按端口自己的解码重扫

* **带 MB_PC 的 metatile**：只有 primary tileset `gTileset_Building` 的 **id 98 / 99**
  （640 个 metatile 里的两个）。其它 tileset（含所有的 secondary）**一个都没有**。
* **承载它们的 layout（12 个）**：

```
PokemonCenter_1F_Layout            (11, 1)   17 张地图：Viridian / Pewter / Route4 / Route10 /
                                              Cerulean / Vermilion / Lavender / Celadon /
                                              Fuchsia / Saffron / Cinnabar / 二岛 / 三岛 /
                                              四岛 / 五岛 / 六岛 / 七岛 的 _PokemonCenter_1F
PokemonCenter_2F_Layout            (3, 3)    18 张 _PokemonCenter_2F（含 IndigoPlateau）
IndigoPlateau_PokemonCenter_1F_Layout (17, 9)
OneIsland_PokemonCenter_1F_Layout  (9, 1)    OneIsland_PokemonCenter_2F_Layout (3, 3)
CinnabarIsland_PokemonLab_ExperimentRoom_Layout / _ResearchRoom_Layout   (1, 1)
Route5_PokemonDayCare_Layout (10, 1)  FourIsland_PokemonDayCare_Layout (10, 1)
SilphCo_11F_Layout (5, 7)   TrainerTower_Lobby_Layout (0, 10)
TwoIsland_JoyfulGameCorner_Layout (10, 1)
```

也就是说：**每个宝可梦中心 1F 的终端在 (11,1)**（玩家站在 (11,2) 面朝上），
2F（连线大厅那一层）在 (3,3)；民宅那几个"像 PC 的柜子"其实**没有** MB_PC，
是普通家具。端口原来硬编码的 **(12,7) 桌子，原作里按 A 毫无反应**（这一点 M883
的 ROM 实测是对的 —— 我当时测的就是 (12,8)/(12,7)）。

## 3. 触发器怎么改的（本切片做完的部分）

`crates/firered-app/src/game.rs`：

* 新增 `const MB_PC: u16 = 0x83`；
* 原来那段

  ```rust
  if self.map.name().ends_with("_PokemonCenter_1F") && (fx, fy) == (12, 7) { … }
  ```

  换成 **`if self.map.behavior_at(fx, fy) == MB_PC { … }`** —— 照
  `MetatileBehavior_IsPC`（src/metatile_behavior.c:408-412 → `GetInteractedMetatileScript`，
  field_control_avatar.c:517-518 交给 `EventScript_PC`）；
* 15 处测试固定装置从 `game_on(…Center_1F, 11, 7)` + `press(Right)`（面朝那张假桌子）
  改成 `game_on(…, 11, 2)` + `press(Up)`（面朝真终端），3 处只是借中心当背景的
  治疗动画测试改到柜台前的普通格 (7,4)；
* 新单测 `game::tests::only_mb_pc_tiles_open_the_storage`：Route4 与 Viridian 的
  (11,2) 面朝上都能开；旧的 (12,8) 面朝上不开；柜台前的普通地板不开。

## 4. 存储屏：这轮**没有**搬（现状与缺口）

Bill's PC 那一屏端口现在还是自绘占位（`docs/regression-m884/port_page1_placeholder.png`：
"BOX1 0/30 <1>" + 自绘框 + 一行 "Welcome to the POKéMON PC!"）。原作的屏是三层 + 精灵：

| 层 | 素材 | 端口有没有 |
|---|---|---|
| BG1 界面 | `graphics/pokemon_storage/menu.png`(128x72，144 个 8x8) + `menu.bin`(640 项，tile id 基址 **256**) + `interface.pal`(16 色 1 bank) | ✗（我把这层合成出来过：`composed_interface_bg.png`，只覆盖左侧面板那一片，与真机那帧 24% 像素相同） |
| BG3 壁纸 | `scrolling_bg.png`/`scrolling_bg.bin` + `sScrollingBg_Pal`（BG 调色板 3）；**每箱自己的壁纸**在 `graphics/pokemon_storage/wallpapers/<name>/{tiles.4bpp.lz,tilemap.bin.lz,tiles.gbapal}`（16 种：forest/city/desert/savanna/crag/volcano/snow/…） | 只有壁纸那一层的旧资产（M336），其余 ✗ |
| BG0 窗口 | 箱子名/数量/消息（`gPokeStorage*` 的 window 模板） | ✗ |
| 精灵 | `party_slot_empty.bin` / `party_slot_filled.bin`（队伍格）、`cursor.png`/`cursor_shadow.png`、`item_info_frame.png`、箱子/队伍里的小图标（端口有图标 ✓）、滚动箭头 | 部分（图标 ✓、箭头 ✓） |

所以"第一屏至少要有：蓝色背景/滚动条、BOX 名与数量、队伍那一列、光标、底部提示"
这一条**这轮没做到** —— 它是把上面三层 + 精灵一起搬进来的活，比物品 PC 那一屏
（单张 BG + 文字）大一档，我这一轮的时间只够把它拆清楚。

## 5. 场景：ROM 侧驱动打通了，端口屏没搬 → **没注册**（不为红灯）

ROM 侧（`docs/regression-m884/rom_box_probe.py`）：从 `viridian.ss1` 走完
`pokecenter` 那条驱动到柜台 (7,4)，再 `RIGHT 64` → (11,4)、`UP 32` → (11,2)、
`UP 8`（转身，撞在上面的柜台上）、然后 **A ×7、每次隔 200 帧** —— 第 7 次之后
存储屏 settled（截图 `rom_storage_screen.png`：左上 "PKMN DATA" 面板、中上
"PARTY POKéMON" + 白箭头、右上 "CLOSE BOX"、中间木框 "BOX 1" 名条、大片绿色
壁纸区、左下灰面板）。

端口侧只要：`warp (11,2)` → face up → A（`MB_PC` 现在能开）→ 根页第 0 行
POKéMON STORAGE → 54 帧开机动画 → `pc_page == 1`。

**但 page 1 还是占位**，拿它去比整屏必然红 ✗ —— 所以本轮**没有**把
`pc_pokemon_storage` 加进 `SCENES`：场景表里仍然只有真能 0 px 的那 52 个，电池保持全绿。

## 6. 单测

| 单测 | 钉住的 |
|---|---|
| `game::tests::only_mb_pc_tiles_open_the_storage`（新） | 两个中心的 (11,2) 面朝上开 storage；旧硬编码的 (12,8) 不开；柜台前普通格不开 |
| 15 处既有 PC 测试（改） | 固定装置从 (11,7)/面朝右 换成 (11,2)/面朝上（真终端），行为不变 |

`cargo test -p firered-app --lib`：**1349 passed / 0 failed / 10 ignored**
（M883 的 1348 + 1 条新单测）。

## 7. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1349 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle `bedroom,pc_item_storage,pokecenter` | **exit 0，三张全 0 px** |
| `python3 scripts/content_regression.py` | **37/37，exit 0**（含 `bedroom_pc`） |
| `python3 scripts/playthrough_frlg.py` | **13/13，837.2 s，exit 0** |
| `bash scripts/battery.sh --out /tmp/m884/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，29 分 9 秒，exit 0**（oracle 278 s 全 52 场景、playthrough 839 s 13/13；日志 `docs/regression-m884/battery.log`） |

## 8. 还欠的 / 下一步的精确清单

1. **搬存储屏**（§4 的表）：`convert.py` 加一个 `extract_pokemon_storage_screen`
   （BG1 的 `menu.png`+`menu.bin`+`interface.pal`，tile id 基址 256；
   `scrolling_bg` 那层；Box 1 默认壁纸那一张），生成表 `battle_gen.rs` 接上；
   端口的 `PcMenu::page == 1` 照 `pokemon_storage_system_tasks.c` 的布局画
   （箱子名条、6x5 格子、队伍那一列、光标、底部提示）。
2. 壁纸 16 种：先只带 Box 1 的那一张（`graphics/pokemon_storage/wallpapers/` 里
   每种 = `tiles.4bpp.lz` + `tilemap.bin.lz` + `tiles.gbapal`，按 Box 1 的默认值挑），
   其余记成缺口。
3. **上场景**：`pc_pokemon_storage`（ROM 侧 `rom_box_probe.py` 的链 + 端口侧
   warp/A/根页），逐帧 0 px；那之后才把它加进 `SCENES` 并把场景数改 53。
4. 存储屏的 *箱子选项菜单*（WITHDRAW POKéMON / DEPOSIT POKéMON / MOVE POKéMON /
   MOVE ITEMS / SEE YA!，截图在探针里）不在"第一屏"里，另算一条。
