# M886 — 存储屏：五件差件逐件解掉，`pc_pokemon_storage` 注册（53 个场景，0 px）

日期：2026-09-22。范围：`tools/firered-asset-converter/convert.py`
（`extract_pokemon_storage_screen` 修好 + 新增 `extract_pokemon_storage_sprites`）、
新资产 `assets/pokemon_storage/{scroll_pattern.bin,cursor.bin,cursor_shadow.bin}`、
`assets/pokemon_storage/screen.bin`（重生成）、`crates/firered-data/src/{battle_gen.rs,battle_bg.rs}`、
`crates/firered-app/src/game.rs`（`PcMenu` 的箱子页）、`scripts/visual_oracle.py`
（新场景 + `SCENE_ANIM_FRAMES`）、`scripts/battery.sh` 与 `docs/TEST_REGRESSION.md`
的场景数、`docs/regression-m886/`（证据）。

## 1. 五件差件是怎么解掉的（M885 §3 那份清单）

M885 的残差（合成底图 vs 真机帧）是 **3152 px**，主块 2453 px 的奶油色被记成
「木框条 `item_info_frame.png`」。逐层重解之后，五件的真相是：

| M885 记的差件 | 真正是什么 | 依据 |
|---|---|---|
| 木框条（奶油色）（2453 px） | **不是** `item_info_frame` | `InitItemInfoWindow` 把它装在 **BG0** 的 tile 0x1A4 上、画在 tile y 11/20（MOVE ITEMS 模式的物品信息窗，pokemon_storage_system_misc.c:1150-1205）——不在这一屏 |
| 同上 | **壁纸的透明像素**（bank 内下标 0）露出 **BG3 的奶油图案** | 壁纸美术一张 32 色板服务两个 bank，下标 0 与 16 都是「该 bank 的透明」；M885 按全局下标取色时没跳过它们，被涂成白 (255,255,255)。`lay()` 的 `skip0` 判定改成 `pi % 16 == 0` 之后，这块残差整块消失 |
| 同上（另一层） | **BG3 本身在动**：`CB2_PokeStorage` 每帧跑 `ScrollBackground()` | `ChangeBgX(3, 128, 1)` / `ChangeBgY(3, 128, 2)`（pokemon_storage_system_tasks.c:2118-2122、:405；src/bg.c 里寄存器是 `累加值 >> 8`）＝每帧 +0.5 px x、-0.5 px y。所以底图里 BG3 的像素**改成 alpha 0**，由端口铺 `scroll_pattern.bin`（§2.1） |
| 箱子名位置（120+26 px） | `InitBoxTitle` 的 32x16 sprite 对（中心 `(x, 28)`、`x = DISPLAY_WIDTH - 64 - GetStringWidth/2`，pokemon_storage_system_graphics.c:1264-1303）＋文字印在窗口 `(0, 2)` | sprite 坐标是**中心**，所以文字左缘 = `176 - w/2 - 16`；`"BOX1"` 的 w = 24 ⇒ 左缘 148、cell 顶 22。真机帧的墨迹正是 148..170 / 24..33（`residual_m885.txt`） |
| 两个箱子箭头 | `box_scroll_arrow.png` 的 **8x16** 帧 ×2，中心 `(92, 28)` 与 `(228, 28)`，左 anim 0（tile 0）、右 anim 1（tile 2），`PALTAG_MISC_2` = `misc2.pal` | `CreateBoxScrollArrows`（:1405-1423）；模板匹配左 0/66、右 **0/66** 像素误差。只有光标在箱子标题上时才摆（`AnimateBoxScrollArrows`，:1468），这一屏是静的 ⇒ 烤进底图 |
| 白色光标 | `cursor.png` 是 **4 帧 32x32**（M885 记的「16 帧 16x16」不对），落位 = 格子中心 `(100, 32)` 减半格 = **(84, 16)** | `GetCursorCoordsByPos`（pokemon_storage_system_data.c:95-99，`(pos%6)*24+100` / `(pos/6)*24+32`）＋`CreateCursorSprites`（:1861-1973）：**帧 1（tile 16）0/214 像素误差**、帧 0 是 43 px ⇒ 真机那一帧停在弹跳的第二副姿态 |
| 同一件 | 影子 16x16 画在 `(x, y + 20)` = **(92, 44)** | `SpriteCB_CursorShadow`（:1855-1858）；**0/59 像素误差** |
| PKMN DATA 面板（28 px） | `pkmn_data.bin`（8x4）：行 0/1 是白字（bank 0）、行 2/3 是**同一批 tile 的 bank 2**（`interface_no_display_mon.pal`）＝「无显示怪」那半；`TilemapUtil_SetRect(TILEMAP_PKMN_DATA, 0, 2, 8, 2)` 把它写到 tile (1,0) | `TilemapUtil_SetTilemap(…, 1, sPkmnData_Tilemap, 8, 4)` + `SetPos(1, 0)`（:472-473）、`UpdateWaveformAnimation`（:2322-2333）。按行 2/3 + bank 2 重画：**896 个不透明像素里只剩 10 个不符** |
| （第 6 件，M885 没单列）波形 sprite | `waveform.png` 的 16x8「off」帧：左帧 0 在中心 (8, 9)、右帧 4 在 (71, 9)，`PALTAG_MISC_2` | `CreateWaveformSprites`（:2183）、`UpdateWaveformAnimation` 的「无显示怪」分支 `StartSpriteAnim(sprite, i * 2)`；剩下那 10 px 正是它们：左 **0/10**、右 **0/9** 像素误差。它们在有显示怪时才动 ⇒ 也烤进底图 |

修完之后：**底图（`screen.bin` + 按相位铺的 `scroll_pattern.bin`）对真机帧只差
407 px** = 箱子名 146 px + 手形光标 214 px + 影子 59 px —— 后三件是端口自己画的
（`residual_after.txt`）。整个屏幕（端口画完三件）在正确的相位/姿态上 **0 px**
（`port_seq_diffs.txt`：96 帧里 f72/f73 都是 0）。

## 2. 端口这边怎么实现（`PcMenu` 的箱子页）

### 2.1 漂移的底纹（新资产 `scroll_pattern.bin` + `screen.bin` 的 alpha）

`extract_pokemon_storage_screen` 现在把 BG3 从底图里拿掉（那些像素 alpha = 0，
RGB 仍写相位 0 的渲染，方便直接看图），另外导出一张 **32x32 的补片**
（`scrolling_bg.bin` 的 tilemap 前 32x32 像素）：这张 tilemap 的行每两行重复、
列每四列重复，且 16 px 的纵向步进带 16 px 的横向偏移，所以 32x32 补片正好铺满
（`compose4/compose5` 的验证：按相位铺 ⇒ 与 BG3 逐像素一致）。

端口每帧自己铺这张补片（`PcMenu` 的箱子页），相位取自新的 `storage_frame`
（页面起来时归零）：

```
k = frames / 2                       // 累加器 >> 8
偶数帧 (k, -k)；奇数帧 (k, -(k+1))     // x 的 ADD 与 y 的 SUB 取整方向不同
```

那条**奇偶差**是真机的行为：`bg_x += 128` 的寄存器是 `floor(n/2)`，而
`bg_y -= 128` 走的是 u32 的负数右移 = `-ceil(n/2)`；真机这一帧的相位是
`(31, 0)`（奇数帧）而 M885 探针那一帧是 `(30, 2)`（偶数帧），两者都落在
`(k, -k)` / `(k, -(k+1))` 这条线上。单测里两半都钉住了。

### 2.2 箱子名

`160 - 字宽/2`、cell 顶 22，白字 + (57,57,57) 影（`TEXT_DYNAMIC_COLOR_6/5`），
用端口自己的 LatinFont 量宽（宽度表与 decomp 的 `sFontNormalCopy1LatinGlyphWidths`
同值）——`"BOX1"` 量出来 24，落在 148 ✓。

### 2.3 手形光标与影子

落位用 `GetCursorCoordsByPos` 的格子中心（箱子格 `(100 + 24c, 32 + 24r)`，
队伍那一格沿用端口自己的 `slot_pos` 布局）；姿态 `(storage_frame / 30) % 2`
（`sAnim_Cursor_Bouncing` 的 30+30）；影子固定在 `(x, y + 20)`。
M346 那个黄色选择框删掉了（ROM 的选择标记就是这只手）。

### 2.4 烤进底图的静态件

波形 sprite 的「off」两帧、两只箱子箭头（它们只在别的光标区里才动）。

## 3. 场景注册：`pc_pokemon_storage`（52 → **53**），逐帧 0 px

* ROM 侧 `rom_pc_pokemon_storage_scene_lines`：M884 探针那条链（`viridian.ss1`
  → 柜台 → `(11, 2)` → 面朝上 → A×7、每次等 200 帧）走到箱子屏。
* 端口侧：`warp Route4_PokemonCenter_1F (11, 2)` → 面朝上 → A 到 `mode == "pc"`
  → 根页第 0 行 POKéMON STORAGE → 等 `pc_page == 1` → 20 帧 → **逐帧抓 96 帧**。
* **为什么要 96 帧**：这块屏有两处永不停的东西 —— BG3 每帧漂 0.5 px（16 个整像素
  相位 / 32 帧一轮）和手形光标 30+30 的弹跳；两者的组合 480 帧才循环一次。抓 96
  帧时每个相位会出现三次（`r, r+32, r+64` 对 60 取模 = `r, r+32, r+4`），三种起点
  下都必定同时出现两副姿态 ⇒ 不管两只时钟的相对偏移是多少，真机那一帧的
  「相位 × 姿态」组合都在窗口里。新加的 `SCENE_ANIM_FRAMES` 给这一场景换成 96，
  其余动画场景仍是 32。
* 收尾：这一块的驱动被塞在共享端口会话的中段（后面还有 `mail_read` 等场景），退出
  时必须把机器关掉 —— B 只是把箱子的「Continue BOX?」问句叫出来，**答 NO 要
  `DOWN + A`**（`leaving` 的 `leave = row == 1` 只在 A 上成立，B 是取消），所以
  循环里走的是 B → DOWN → A，等机器关机（`mode` 离开 `pc`）再交回野外。第一次
  按 B 的版本把 `mail_read` 卡死过（`menu_open` 600 帧没来），这一版修掉了。
* 实测（`oracle_4scenes_report.json`）：`pc_pokemon_storage`
  **0 px（0.0%）offset [0,0]**，docking 到的相位帧是 `f43`；同一次跑的
  `bedroom` / `pc_item_storage` / `pokecenter` 也都是 0 px。校准三项通过、
  `strict_ok` 为真、`needs_review` 为空。
* 探测阶段（M885 的帧）：端口 96 帧窗口里 f72/f73 = 0 px（`port_seq_diffs.txt`）。

## 4. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1350 passed / 0 failed / 10 ignored**（M886 新增一条单测；M346 的 `pc_box_grid_renders` 那条改成手形光标） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle `bedroom,pc_item_storage,pokecenter,pc_pokemon_storage` | **exit 0，四张全 0 px**（校准 3/3，`strict_ok`） |
| `python3 scripts/content_regression.py` | **37/37，exit 0** |
| `python3 scripts/playthrough_frlg.py` | **13/13，784.6 s，exit 0**（467 场战斗、6 次白屏，日志 `/tmp/m886/playthrough.log`） |
| `python3 scripts/visual_oracle.py --output /tmp/m886/oracle_full`（**全 53 场景**） | **exit 0，53 个全 pass**（`pc_pokemon_storage` 与另外 50 个 0 px；`save_prompt` 2 px、`naming_screen` 19 px 是既有的动画余量，都在门限内） |
| `bash scripts/battery.sh --out /tmp/m886/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，28 分 50 秒，exit 0**（oracle 311 s 全 53 场景、playthrough 842 s 13/13；日志 `docs/regression-m886/battery.log`） |

## 5. 还欠的 / 不确定

1. **箱内怪的图标布局**：ROM 的箱子怪是 32x32、落在 `(84 + 24c, 28 + 24r)`
   （`CreateBoxMonIconAtPos`，pokemon_storage_system_graphics.c:345-359），端口的
   箱子格仍是 M346 那套（16x16 半采样、`68 + 23c / 32 + 22r`）——空箱子看不出来
   （这一场景就是空箱），有怪时手会与图标错开。队伍的 2x3 块同理（ROM 在
   withdraw 模式下根本不画队伍图标）。
2. **箱子标题区 / 箱子选项菜单 / 换箱动画 / 队伍列**都没做：光标移到箱子标题上
   时两只箭头会摆动、`close_box_button` 会闪（`UpdateCloseBoxButtonFlash`），
   端口只画静的那一态。
3. **波形与 PKMN DATA 面板的另一态**：有显示怪时面板换成行 0/1（白字）＋波形
   动画，端口只画「无显示怪」这一态（它不画 display mon 立绘）。
4. 光标另两帧（`CURSOR_ANIM_OPEN` 张开手 / `CURSOR_ANIM_FIST` 拳头）没接：
   抓/放怪的过场不在这一屏。
5. 16 种壁纸仍只带 Box 1 的 Forest（其余 ≈22 KB），任何箱子都显示 Forest
   ——M885 的旧账。
