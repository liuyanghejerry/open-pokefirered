# M887 — 箱子里的怪图标按 ROM 对齐，`pc_pokemon_storage` 换成"箱内有怪"那一屏

日期：2026-09-22。范围：`crates/firered-app/src/game.rs`（箱子格子上怪、`debug_box_mon`）、
`crates/firered-app/src/debug_srv.rs`（`box_mon` 命令）、
`crates/firered-data/src/icons.rs`（蛋图标）+ 新资产 `assets/egg_icon.bin`、
`tools/firered-asset-converter/convert.py`（`extract_icons` 顺手导出蛋图标）、
`tools/mgba/visual.lua`（`grab_box_mon` / `put_box_mon` 两个 setup 写手）、
`scripts/visual_oracle.py`（新 savestate + 6 次 A + 光标右移）、
`docs/TEST_REGRESSION.md`（单测数）、`docs/regression-m887/`（证据）。

## 1. ROM 是怎么画箱子里的怪的（逐行核过）

`InitBoxMonSprites` / `CreateBoxMonIconAtPos`（pokemon_storage_system_graphics.c:327-359）
与 `CreateMonIconSprite`（:987-1010）：

* **是 32x32，不是 16x16**：`sOamData_MonIcon` 是 `SPRITE_SHAPE(32x32)` /
  `SPRITE_SIZE(32x32)`（:48-61）；M346 那套"16x16 半采样"从根上就不是 ROM 的画法。
* **落位 = 格子中心减半格**：`x = 8 * (3 * (pos % 6)) + 100`、
  `y = 8 * (3 * (pos / 6)) + 44`，精灵坐标是**中心**，所以 32x32 图标的左上角是
  **(84 + 24c, 28 + 24r)**。格子间距 24 px、画宽 32 px ⇒ 相邻两格**重叠 8 px**，
  谁在前由子优先级定：`19 - column`（列号大的在前）。
* **蛋**：`GetBoxMonDataAt(..., MON_DATA_SPECIES_OR_EGG)` 给 `SPECIES_EGG`，于是
  `gMonIconTable[SPECIES_EGG] = gMonIcon_Egg`（:441）——画的是**蛋**图标，不是它
  孵出来的那只；`NUM_SPECIES` 就定义成 `SPECIES_EGG`（include/constants/species.h:423），
  所以 `GetIconSpecies` 原样放行。
* **空格**：`if (species != SPECIES_NONE)` 才建精灵 ⇒ 空槽什么都不画，那格的
  "记号"是壁纸美术自己的（M885 已经接好）。
* **调色板按物种选**：`template.paletteTag = PALTAG_MON_ICON_0 +
  gMonIconPaletteIndices[species]`，即三张共享色板
  (`graphics/pokemon/icon_palettes/icon_palette_{0,1,2}.pal`)。端口**不需要**运行时
  换色板：decomp 里每条 `graphics/pokemon/<sp>/icon.png` 自带的 PNG 调色板**就是**
  它那一张——逐项核过（pidgey/charmander → 0、bulbasaur → 1、rattata/pikachu → 2、
  egg → 1，与 `gMonIconPaletteIndices` 一致）。

### 端口改了哪几行

* 删掉 M346 的"16x16 半采样 + `68 + 23c / 32 + 22r`"箱子格：`PcMenu::slot_pos` 的
  盒子分支整段去掉，函数改名 `party_slot_pos`（只剩队伍那 2x3 块，它仍是端口自己的
  布局——ROM 在 withdraw 模式根本不画队伍图标）；
* 箱子里的怪：**32x32 整块**、`(84 + 24 * (i % 6), 28 + 24 * (i / 6))`、
  24-px 间距下后画的覆盖前画的（与 ROM 的 `19 - column` 同序）；蛋走
  `IconDb::egg_icon()`；
* 新资产 `assets/egg_icon.bin`（2 帧 32x32，来自 `graphics/pokemon/egg/icon.png`）：
  蛋没有全国图鉴号，不在 `pokemon_icons.bin`（387 条 = NONE + 386）里，
  `extract_icons` 顺手导出。

## 2. 固定装置：怎么造出"箱子里有怪"

两条路都试过，最后走的是**跨 savestate 搬运**：

* **端口侧**：debug 协议新增 `box_mon {box, pos, species, level}`（`game.rs` 的
  `debug_box_mon`）——用 `give_pokemon` 自己的铸造规则造一只再**移出队伍**放进箱子。
  队伍保持为空是有意的：端口第 1 页的 2x3 队伍块是它自己的布局，空队伍才画不出东西，
  才与 ROM 的 withdraw 屏（不画队伍）对得上。
* **ROM 侧**：`visual.lua` 新增一对 setup 写手 `grab_box_mon <partySlot>` /
  `put_box_mon <boxId> <pos>`，把 `battle_oaks_lab_rival.ss1` 里那只 **Lv5
  CHARMANDER** 的 BoxPokemon（队伍结构的前 0x50 字节，加密子结构与校验和都在）
  搬进 `viridian.ss1` 的箱子 0 槽 0，落成新 savestate **`viridian_box.ss1`**。
  * 为什么不是"就地复制"：`viridian.ss1` 是房子那条链出来的，**队伍本来是空的**
    （探针实测 `playerPartyCount = 0`、`playerParty[0].personality = 0`），
    没有可复制的怪；只有实验室那场对手战的 state 有。
  * 两个写手都不吃帧（发生在两次 `load` 之间，`save` 本身也不推进帧）⇒
    `viridian_box.ss1` 与 `viridian.ss1` 除箱子内容外逐字节一致，驱动的时序不变。
* **箱子在 EWRAM 哪儿**（这轮踩的坑，记下来）：
  * `save_block1() + 0x3D68`（`tools/mgba/save_layout.lua` 的公式）在这个 ROM 上
    **不对**：写入后那一屏没有任何变化，而真机那两份 "BOX1..BOX14" 名字数组分别在
    0x0200CFD0 与 0x020316C0（把 `CCC1` 写进候选、看屏上标题变成 `CCC1` 才认下来）。
  * 可靠的关系是**箱名数组 - 0x8340 = 第 0 号箱槽**（`struct PokemonStorage` 里
    `boxes` 与 `boxNames` 的间距固定 = 14 箱 x 30 只 x 80 B）。
  * EWRAM 里有两份名字数组（真存区 + flash 暂存副本），`boxes_base()` 用
    "箱槽为空"挑出真存区那一份，挑不到就报错（不会静默写错地方）。

## 3. 场景门控：`pc_pokemon_storage` 打"箱内有怪"那一屏

* ROM 驱动（`rom_pc_pokemon_storage_scene_lines`）：`viridian_box.ss1` 走 M884
  那条链，但 **6 次 A**（第 7 次在槽里有怪时会打开该槽自己的菜单
  WITHDRAW/SUMMARY/MARK/RELEASE/CANCEL），然后按一次 **RIGHT**。
* 端口驱动：`box_mon 0 0 CHARMANDER 5` → 开终端 → 存储页 → 同样一次 RIGHT。
* **为什么要按 RIGHT**：光标停在**有怪的槽**上时，PKMN DATA 面板会换成那只怪的
  状态（立绘 + 名字/等级三行 + 波形动画 + 标记组合）——那是这一切片没有建模的邻居；
  把手移到**空槽**上，面板就回到 M886 已经接好的「无显示怪」那一态，于是这一屏比
  的正好是"箱子里多了一只怪的图标"。两端的怪在**同一个槽**（box 0 slot 0）、
  **同一种**（CHARMANDER，就是 ROM 从队伍里搬的那只）。
* 逐帧数字（`oracle_4scenes_report.json`）：`pc_pokemon_storage` **0 px（0.0%）
  offset [0,0]**，docking 到相位帧 `f43`；同一次跑的 `bedroom` / `pc_item_storage` /
  `pokecenter` 也都是 0 px，校准 3/3，`strict_ok` 为真。
* 为什么量化后能 0：端口那份 `icon.png` 抽出来的 RGBA 与真机色板只差
  **5 位量化以下**的 ±1（真机 247 vs 端口 246、214 vs 213 之类），oracle 两侧本来
  都要量化到 GBA 5 位再比 ⇒ 逐像素 0；未量化的原始差是 207 px，全部来自这一条
  （`docs/regression-m887/` 的帧可复算）。

## 4. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1351 passed / 0 failed / 10 ignored**（M887 新增 `the_storage_box_icons_take_the_roms_cells`；`pc_slot_positions` / `pc_box_grid_renders` 按新几何改写） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle `bedroom,pc_pokemon_storage,pc_item_storage,pokecenter` | **exit 0，四张全 0 px**（校准 3/3，`strict_ok`） |
| `python3 scripts/visual_oracle.py --output /tmp/m887/oracle_full`（**全 53 场景**） | **exit 0，53 个全 pass**（`save_prompt` 2 px、`naming_screen` 19 px 是既有动画余量，其余含本场景全 0 px；日志 `docs/regression-m887/oracle_53scenes.log`） |
| `python3 scripts/content_regression.py` | **37/37，exit 0** |
| `python3 scripts/playthrough_frlg.py` | **13/13，842.8 s，exit 0**（467 场战斗、6 次白屏，日志 `docs/regression-m887/playthrough.log`） |
| `bash scripts/battery.sh --out /tmp/m887/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，29 分 6 秒，exit 0**（oracle 305 s 全 53 场景、playthrough 843 s 13/13；日志 `docs/regression-m887/battery.log`） |

## 5. 还欠的 / 不确定

1. **光标停在有怪的槽上**那一屏没建模：display mon 的立绘（64x64，中心 (40,48)）、
   PKMN DATA 面板的另一半（行 0/1 白字）、名字/等级三行文本、波形 sprite 的「on」
   动画（8 帧一格的 24 帧循环）、标记组合 sprite。这一切片用手移到空槽绕开，没有
   排除区、也没有放宽比例。
2. 队伍列（deposit 模式的 12 宽面板 + 队伍图标）与端口自己的 2x3 队伍块仍是各自的
   布局；本场景靠"端口队伍为空、ROM withdraw 不画队伍"让两边都不出现。
3. 箱子选项菜单、换箱动画、箱子标题区的光标（两只箭头摆、CLOSE BOX 闪）仍未建模。
4. `tools/mgba/save_layout.lua` 的 storage 偏移（`sb2 + 0x4C8C` / `sb1 + 0x3D68`）
   在这个 ROM 上不对（§2 的实测）；trace bridge 的 `pc`/`boxed` 键用的是它，空箱子
   时看不出来。本切片没动它（改它要重生成 golden traces），记在这里。
5. 16 种壁纸仍只带 Box 1 的 Forest（M885 的旧账）。
