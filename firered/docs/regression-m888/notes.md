# M888 — 光标停在有怪槽上那一屏（display mon）补齐，绕开的手法去掉

日期：2026-09-22。范围：`tools/firered-asset-converter/convert.py`（新资产）、
`assets/pokemon_storage/{pkmn_data_display.bin,waveform.bin,markings.bin}`（新）、
`crates/firered-data/src/{battle_gen.rs,battle_bg.rs}`、
`crates/firered-app/src/game.rs`（箱子页的 display-mon 那一态）、
`scripts/visual_oracle.py`（场景去掉 RIGHT、480 帧窗口、新场景 `pc_storage_empty`）、
`scripts/battery.sh` 与 `docs/TEST_REGRESSION.md` 的场景数、`docs/regression-m888/`。

## 1. 五件各自怎么落的（逐行核出来的）

| 件 | ROM 的做法 | 端口 |
|---|---|---|
| **立绘** | `CreateDisplayMonSprite`（pokemon_storage_system_tasks.c）建 **64x64** 精灵，`CreateSprite(&template, 40, 48, 0)` —— 精灵坐标是**中心** ⇒ 左上角 **(8, 16)**；图从 `LoadDisplayMonGfx` → `HandleLoadSpecialPokePic(gMonFrontPicTable[species], …)` 来，调色板 `GetMonSpritePalFromSpeciesAndPersonality` | `icons.front_for(species, personality)` 64x64 整块贴到 (8,16)（assets 里那条 front 本来就是这个来源；非闪光的 mon 与 ROM 逐像素同色，闪光态没接——见 §5） |
| **PKMN DATA 面板两半** | 同一批 8x2 文字 tile 写两遍：行 0/1 = bank 0（`interface.pal`，白字）、行 2/3 = bank 2（`interface_no_display_mon.pal`，橄榄字）；`UpdateWaveformAnimation` 里 `displayMonSpecies != SPECIES_NONE` → `TilemapUtil_SetRect(TILEMAP_PKMN_DATA, 0, 0, 8, 2)`，否则 `(0, 2, 8, 2)` | 底图（M886）里烤的是「无显示怪」那半；有怪时贴新资产 `pkmn_data_display.bin`（64x16，bank 0 那半）盖上去——两半的 tile 相同，所以透明像素对齐，条的其余部分不动 |
| **名字/等级** | 窗口 0 = BG1 tile (0,11) 9x7、**palette bank 3**（`sWindowTemplates`，tasks.c:190-217）；`PrintDisplayMonInfo` 打三行 FONT_NORMAL（打印机的 (6, 0/14/28)，等级行缩到 x 10）+ 第四行 FONT_SMALL 的持有物名（(6, 44)）⇒ 屏幕 (6,88)/(6,102)/(10,116)/(6,134)。文字 = `SetDisplayMonData`（data.c:1016-1180）里拼的：昵称、`/`+种类名、性别符号+空格+`{LV}`+等级 | 三条 FONT_NORMAL + FONT_SMALL 的持有物行，位置照抄；颜色取 bank 3 的条目（见下） |
| **波形** | 有怪时 `StartSpriteAnimIfDifferent(sprite, i * 2 + 1)` ⇒ 两个 sprite 走「on」动画：`sAnim_Waveform_LeftOn` = `FRAME(2,8)/FRAME(4,8)/FRAME(6,8)/JUMP`，`RightOn` = `FRAME(10,8)/FRAME(4,8)/FRAME(12,8)/JUMP`（tasks.c:356-380）——**8 帧一格、24 帧一轮** | 新资产 `waveform.bin`（7 帧 16x8，`misc2.pal`）；相位 = `storage_frame / 8 % 3`，**帧号要减半**：`ANIMCMD_FRAME` 的参数是 *tile* 号而一帧两 tile，所以 `FRAME(2/4/6)` = 表里的帧 **1/2/3**、`FRAME(10/4/12)` = **5/2/6**（第一版按 tile 号当帧号用过，比对差 63 px 才发现） |
| **标记** | `CreateMonMarkingComboSprite`（tasks.c:2185）用 `PALTAG_MARKING_COMBO` 建 32x8 精灵，落在中心 (40,150) ⇒ 左上 (24,146)；`UpdateMonMarkingTiles(markings, tiles)`（mon_markings.c:601-604）把 `mon_markings.4bpp` 的**第 markings 张**整幅拷进 sprite（16 张预合成图，一张一个 nibble 组合） | 新资产 `markings.bin`（16 × 32x8 RGBA，`mon_markings.png` + 它自己的色板）；贴图 0（见 §5 的说明） |

**颜色**（bank 3 = `sScrollingBg_Pal`，`InitPalettesAndSprites` 把它装在 `BG_PLTT_ID(3)`）：
条目 1 = (148,148,173) 是窗口底（也是那块的底色），2/3 = 白/黑 = 正文的 fg/shadow
（`gFonts[FONT_NORMAL]` 的默认 = `TEXT_COLOR_DARK_GRAY`(2)/`LIGHT_GRAY`(3)，
在这个 bank 里就是白与黑），4/5 = (123,189,255)/(0,123,255) 是**男**性符号的
`TEXT_COLOR_RED`/`LIGHT_RED`（6/7 = (255,131,131)/(172,24,24) 是女性的
`GREEN`/`LIGHT_GREEN`）。真机帧实测：昵称/种类行白字黑影、`♂` 蓝 (123,189,255)、
等级行白字黑影 ✓。

## 2. 场景改了什么

* **M887 那次 RIGHT 去掉了**（ROM 与端口两侧）：现在光标就停在**有怪的那一格**上，
  比的就是 display-mon 那一屏 ✓。
* A 按**六次**（第七次在槽里有怪时会打开该槽自己的菜单 WITHDRAW/SUMMARY/…）。
* 抓帧窗口 96 → **480 帧**：这一屏有三只时钟（BG3 漂移 32 帧一轮、手形弹跳 60、
  波形 8×3 = 24），三者互质周期的最小公倍数 = 480 ⇒ 480 帧窗口里三种相位的一切组合
  都出现过，docking 必定能挑到 0 px 的那一帧（M886 的 96 帧只覆盖前两只时钟）。
* **新场景 `pc_storage_empty`（53 → 54）**：M886 那一态（空箱子、面板留在
  「无显示怪」半）原来是被 `pc_pokemon_storage` 盖住的，现在那一屏搬到有怪的格子上，
  就把它单独立一个场景（`viridian.ss1` + 七次 A），窗口仍是 96 帧（只有两只时钟）。
  端口侧它排在 storage 场景**之前**跑（同一个会话），这样盒子还是空的。

## 3. 逐帧数字

* `python3 scripts/visual_oracle.py --scenes bedroom,pc_pokemon_storage,pc_storage_empty`：
  三张 **0 px**（`pc_pokemon_storage` docking 到 f31 或 f319，两者相距一个整周期）。
* 父亲要的那四个：`bedroom,pc_pokemon_storage,pc_item_storage,pokecenter` **全 0 px**。
* 全量 54 场景：见 §4。

## 4. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1352 passed / 0 failed / 10 ignored**（M888 新增 `the_storage_display_mon_screen_carries_the_roms_pieces`） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo build -p firered-app --release` | 通过 |
| oracle `bedroom,pc_pokemon_storage,pc_item_storage,pokecenter` | **exit 0，四张全 0 px**（校准 3/3） |
| `python3 scripts/visual_oracle.py --output /tmp/m888/oracle_full`（**全 54 场景**） | **exit 0，54 个全 pass**（本切片两个存储场景 0 px；`summary_flip` 26 px、`save_prompt` 2 px、`naming_screen` 19 px 是既有动画余量；日志 `docs/regression-m888/oracle_54scenes.log`） |
| `python3 scripts/content_regression.py` | **37/37，exit 0** |
| `python3 scripts/playthrough_frlg.py` | **13/13，718.1 s，exit 0**（467 场战斗、6 次白屏，日志 `docs/regression-m888/playthrough.log`） |
| `bash scripts/battery.sh --out /tmp/m888/battery`（全量） | **20 个闸门阶段全 PASS + 1 报表，29 分 47 秒，exit 0**（oracle 462 s 全 54 场景、playthrough 13/13；日志 `docs/regression-m888/battery.log`） |

## 5. 还欠的 / 不确定

1. **蛋的立绘**：ROM 对蛋画的是蛋的 front（`gMonFrontPicTable[SPECIES_EGG]`），端口
   的 front 表没有 EGG 条目 ⇒ 蛋只会画不出立绘（名字行/下面的行按 ROM 会是 "EGG" +
   空行，这一轮也没写）。没有固定装置会走到那条路（场景里那只 CHARMANDER 不是蛋）。
2. **闪光**：ROM 的立绘调色板按 `GetMonSpritePalFromSpeciesAndPersonality` 选
   （闪光用另一张），端口的 front 资产只有普通色。固定装置造的是非闪光个体。
3. **`markings` 不在端口的 mon 模型里**（`Mon` 没有这个字段），所以这一屏的标记
   行只会画第 0 张（全关）——场景里那只（从队伍搬来的）本来就是 0。要接的话得先给
   存档格式加字段（会牵动 golden traces，没在本切片做）。
4. **光标移动时的 mosaic**（`StartDisplayMonMosaic`：立绘进场的 10 帧马赛克淡入）
   没建模——本场景抓的是屏幕打开后的静置态。
5. 队伍列（deposit 模式）与端口自己的 2x3 队伍块仍是各自布局；箱子选项菜单、
   换箱动画、箱子标题区光标仍未建模（M887 §5 的其余几条不变）。
6. 16 种壁纸仍只带 Box 1 的 Forest。
