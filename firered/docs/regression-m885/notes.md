# M885 — 存储屏本体：底图搬进来了，动态那几件还没收口

日期：2026-09-22。范围：`tools/firered-asset-converter/convert.py`
（新增 `extract_pokemon_storage_screen`）、`assets/pokemon_storage/screen.bin`（新资产）、
`crates/firered-data/src/{battle_gen.rs,battle_bg.rs}`、
`crates/firered-app/src/game.rs`（`PcMenu::page == 1` 的渲染换成 ROM 的底图 + 箱子名）、
`docs/regression-m885/`（证据）。

## 1. 这轮做到的

### 1.1 存储屏的底图抽出来了（`extract_pokemon_storage_screen`）

照 M883 抽物品 PC 的那套做法，把原作那一屏的**三层 BG 加两块 BG1 面板**合成一张
240×160 RGBA（**153600 B**）：

| 层 | 素材 | 落位 |
|---|---|---|
| BG3 | `scrolling_bg.{png,bin}` | 全屏（`SetScrollingBackground`，tasks.c:2107-2112） |
| BG2 | `wallpapers/forest/{tiles.png,tilemap.bin}` | 20×18 tile 的矩形，tile (10,2)（`DrawWallpaper`，graphics.c:1225-1230；Box 1 默认就是 Forest，`SetBoxWallpaper(boxId, boxId%4)`，menu.c:420） |
| BG1 | `menu.{png,bin}`（tile 基址 256）+ `interface.pal` | 全屏（`LoadPokeStorageMenuGfx`/`InitPalettesAndSprites`，tasks.c:2124-2151） |
| BG1 面板 | `party_menu.bin` 的**最后两行** | tile (10,0)（「PARTY POKéMON」条，`TilemapUtil_SetPos` :2343） |
| BG1 面板 | `close_box_button.bin` 的前两行 | tile (21,0)（「CLOSE BOX」，:2344） |

调色板取自各素材自己的 PNG / ROM 真正加载的 `.pal`（`interface.pal`、`party_menu.pal`），
按 GBA 5 位通道回写。**与真机那一帧逐像素比：35248/38400 = 91.8%**（`composed_screen.png`
对 `rom_storage_frame.png`）—— 差的那 8.2% 就是下面 §3 那几件动态的东西。
两处踩坑记一下：壁纸的**像素索引是它自己 32 色调色板的全局下标**（不是低四位 + bank，
照 bank 取会把绿地的颜色取错）；「PARTY POKéMON」条的 tilemap 是 `party_menu.bin` 的
**第 20/21 行**（不是第 0 行），「CLOSE BOX」是 `close_box_button.bin` 的**前 9×2**（不是 6×6）
—— 这两处的位置我是拿 tilemap 与真机帧做匹配定出来的（分数 0）。

16 种壁纸**只带了 Box 1 的 Forest**（其余 15 种 = 每种 `tiles.png` ~0.7 KB + `tilemap.bin`
720 B ≈ 1.5 KB，合计 ~22 KB），其余记成缺口；端口**任何一箱**现在都显示 Forest
（端口自己的 `wallpapers` 那 16 张 M336 资产没有用在这屏上）。

### 1.2 端口接上了（`PcMenu::page == 1`）

`crates/firered-app/src/game.rs` 的箱子页原来画的是自绘占位（"BOX1 0/30 <1>" 标题带、
自绘凹槽框、底部提示带、"Welcome to the POKéMON PC!" 那行）。现在：

* 整屏 blit `battle_bg::pokemon_storage_screen()`；
* 箱子名按原作画在木框条上（白字 + (57,57,57) 影，`InitBoxTitle` 那条 sprite 的位置）；
* 自绘的 30 个凹槽框与底部提示带删掉（ROM 的格子记号在壁纸美术里）；
* 端口自己的提示行只在真有话说时画（`WELCOME_PC_LINE` 那句不再画）；
* mon 图标与 START 概要页照旧。

**与真机帧比：35063/38400 = 91.3%**（`port_storage_page.png`）。

## 2. 场景：**没有注册**（53 个场景那条没做到）

ROM 侧驱动已经通了（M884 探针：`viridian.ss1` → 柜台 → (11,2) → 面朝上 → A×7 →
存储屏 settled，见 `rom_box_probe.py`），端口侧驱动也通了
（`warp (11,2)` → 面朝上 → A（`MB_PC` 现在照原作判定）→ 根页第 0 行 POKéMON STORAGE
→ 54 帧开机 → `pc_page == 1`，见 `port_box_probe.py`）。但两端画出来还差 **3337 px
（8.7%）**，不可能 0 px，所以 `pc_pokemon_storage` **没有**加进 `SCENES` —— 场景表仍
52 个，电池保持全绿（没有用排除区、没有放宽比例）。

## 3. 差的是哪几件（都定位到像素了，下一轮照单做）

| 差件 | 证据 | 素材 |
|---|---|---|
| 木框条（箱子名那条的框） | 残差主连通块 2453 px，bbox (79,0)-(239,159)，真机的底色是奶油色 (255,231,214)/(255,222,206)，合成图是白 | `item_info_frame.png`（32×8 = 4 个 tile，沿条铺） |
| 箱子名的位置 | 120 + 26 px，bbox (148,25)-(165,33) 与 (167,24)-(170,33) | 端口现在画在 (122,26)，要按真机的 (≈140,24) 起 |
| 箱子左右两个箭头 | 残差里 (84,24) 与 (228,26) 两处 | `box_scroll_arrow.png`（8×32 = 2 个 16×16 帧） |
| 白色光标 | 59 px，bbox (93,49)-(105,55)（第一个箱子格上） | `cursor.png`（32×128 = 16 个 16×16 帧；与真机帧匹配最好的是**第 3 帧**，落位 (91,50)，SAD 2970） |
| PKMN DATA 面板 | 28 px，bbox (70,0)-(80,13) | `pkmn_data.bin`（8×4 tile 的 BG1 面板，任务里 `TilemapUtil_SetPos(TILEMAP_PKMN_DATA, 1, 0)`） |

（`box_scroll_arrow.png` 是 8×32，也就是**两帧 8×16**，不是我一开始按 16×16 切的 —— 下一轮
按 8×16 取。）

## 4. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1349 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle `bedroom,pc_item_storage,pokecenter` | **exit 0，三张全 0 px**（这屏换底图没有动到它们） |
| `python3 scripts/content_regression.py` | **37/37，exit 0** |
| `python3 scripts/playthrough_frlg.py` | **13/13，788.1 s，exit 0** |
| `bash scripts/battery.sh --out /tmp/m885/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，28 分 9 秒，exit 0**（oracle 287 s 全 52 场景、playthrough 790 s 13/13；日志 `docs/regression-m885/battery.log`） |

## 5. 还欠的 / 不确定

1. §3 那五件（木框条 / 箱子名位置 / 两个箭头 / 光标 / PKMN DATA 面板）做完才可能 0 px；
   之后把 `pc_pokemon_storage` 加进 `SCENES` 并把场景数改 53（`battery.sh` /
   `docs/TEST_REGRESSION.md` 同步）。
2. 16 种壁纸只带了 Forest；另外 15 种要么照 §1.1 的表扩（约 22 KB），要么保留
   "所有箱子都显示 Forest" 的现状并写清。
3. 存储屏的**箱子选项菜单**（WITHDRAW/DEPOSIT/MOVE POKéMON/MOVE ITEMS/SEE YA!）与
   队伍列/箱子格的**光标移动**都没做 —— 这轮只到"第一屏的静态底图 + 箱子名"。
4. `party_menu.bin` 那一条只在"队伍模式"（`sInPartyMenu`）下才整体展开，本轮只画了它
   的标题条两行；队伍图标那一列没接。
