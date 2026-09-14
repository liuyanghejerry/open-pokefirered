# M477 — 孵化演出（蛋裂 → 碎片 → 白闪 → 孵出消息）

M476 让 harness 能造蛋之后，这一轮把原作 `src/daycare.c` 的孵化演出做出来：蛋自己抖裂、撒蛋壳、
白闪、孵出的怪淡入，最后是「X hatched from the EGG!」消息框。

## 原作时间线

`EggHatch()` → `CB2_EggHatch_0`（`DISPCNT=0`、背景用轨迹线桌面 `gTradeGba_Gfx` +
`gTradeOrHatchMonShadowTilemap`、文字框用 `gBattleInterface_Textbox_*`、装 `sEggHatch_Sheet` /
`sEggShards_Sheet` / 蛋调色板 tag 54321）→ `CB2_EggHatch_1`：

| state | 做什么 |
|---|---|
| 0 | 从黑淡入 16 帧；`CreateSprite(&sSpriteTemplate_EggHatch, 120, 75, 5)`；BGM 任务（MUS_EVOLUTION_INTRO → 第 60 帧切 MUS_EVOLUTION） |
| 1 | 清窗格；`CB2_PalCounter > 30` 后把蛋的 callback 设成 `SpriteCB_Egg_0` |
| 2 | 等蛋的 callback 走到 `SpriteCallbackDummy` |
| 3/4 | `PlayCry_Normal(species)` → `IsCryFinished` |
| 5 | 昵称进 `gStringVar1`；`gText_HatchedFromEgg`（speed 0xFF = 立刻）+ `MUS_EVOLVED` |
| 6/7 | 等 fanfare 任务（`IsFanfareTaskInactive`） |
| 8/9 | `gText_NickHatchPrompt` + YES/NO 菜单 |
| 10 | 选 YES → `DoNamingScreen(…, EggHatchSetMonNickname)`；NO/-1 → 跳过 |
| 11/12 | 淡出、清窗、`CB2_ReturnToField` |

蛋自己的回调链（`SpriteCB_Egg_0..5`，`data[]` 是各链自己的计数器；`Sin` = `battle::sin_scaled`）：

- `Egg_0`：`++data[0] > 20` 交棒；否则每帧 `data[1] += 20`、`x2 = Sin(data[1],1)`，
  第 15 帧 `StartSpriteAnim(1)` + **1 块**碎片；
- `Egg_1`：先 `++data[2] > 30` 静置，再 20 帧 `Sin(…,2)`（第 15 帧换 anim 2，无碎片）；
- `Egg_2`：静置 30 帧 + 39 帧 `Sin(…,2)`；第 15 帧换 anim 2 + **2 块**碎片；交棒时
  `pokeSprite.y2 = gMonFrontPicCoords[species].y_offset`；
- `Egg_3`：51 帧不动；
- `Egg_4`：渐白（`PALETTES_ALL, -1, 0, 0x10, 0xFFFF`），`data[0] < 4` 时每帧 **4 块**碎片；
  白满后 `SE_EGG_HATCH`、蛋 `invisible = TRUE` → `Egg_5`；
- `Egg_5`：第 0 帧 `mon.invisible = FALSE` + `StartSpriteAffineAnim(mon, 1)`，第 8 帧起淡回白，
  `data[0] <= 9` 时 mon `y -= 1`（共抬高 10 px），`data[0] > 40` 交棒 dummy。

碎片（`SpriteCB_EggShard`）：`data[4] += data[1]; data[5] += data[2]; x2 = data[4]/256;
y2 = data[5]/256; data[2] += data[3]`；`y2 > 20 && data[2] > 0` 时销毁。速度表
`sEggShardVelocities` 19 行 Q8.8，`CreateRandomEggShardSprite` 按序取行、`(120,60)` 生成、
`data3 = 100`（重力）—— 全场正好 19 块（1 + 2 + 4×4），表刚好用完。

三条容易看错的地方，都按字节级含义实现：

1. `AddTextPrinterParameterized4` 的 `color[]` 是 **{bg, fg, shadow}**（`src/menu2.c:469-471`：
   `fgColor = color[1]; bgColor = color[0]`）。`EggHatchPrintMessage` 传 `{0, 5, 6}` → fg=5（白）、
   bg=0（黑）、shadow=6；窗格先 `FillWindowPixelBuffer(0xFF)`（index 15 = 帧图底色）。
2. `sAffineAnim_Battler_Emerge` 的第一帧 duration 0 → `ApplyAffineAnimFrameAbsolute`，
   **绝对**置 scale 0x28（40/256），再 12 帧 × +0x12 → 1.0（13 帧长成）。
3. 碎片加减法是 `s16 data[]`（`include/sprite.h:217`）上的有符号运算，`/256` 向零截断。

`egg_hatch.png`（32×128 = 4 帧 32×32）在 4bpp sheet 里是**逐 tile 行主序**（每帧 4×4 个 8×8 tile），
所以取像素要 `art[((y/8)*4 + x/8)*64 + (y%8)*8 + x%8]`，不能按 `art[y*32+x]`（第一版就是在这里读错，
截图里蛋成了一团横扫的色带）。

## 素材与数据

`tools/firered-asset-converter/convert.py::extract_hatch` → `assets/hatch/`：

| 文件 | 内容 |
|---|---|
| `egg.bin` 4096 B | 4 帧蛋，每帧 16 个 8×8 tile（每像素一字节调色板索引） |
| `egg_pal.bin` 64 B | `graphics/pokemon/egg/normal.pal` 16 色 RGBA |
| `shard.bin` 256 B | `egg_shard.png` 4 个 8×8 碎片 |
| `trade_tiles.bin` 10240 B | `graphics/trade/gba.png` 160 tile |
| `trade_pal.bin` 192 B | `graphics/trade/gba_pal2.pal` 48 色（3 bank） |
| `trade_map.bin` 4096 B | `graphics/trade/shadow_map.bin` 原样（64×32 tile 图，见下） |

`crates/firered-data/src/hatch.rs` 提供 `egg_frame` / `egg_colour` / `shard_tile` / `trade_tile` /
`trade_colour` / `trade_map_entry`（4 个单测：字节数、PNG 逐像素抽查、图块条目小端）。

**`shadow_map.bin` 不是 32×32 而是 64×32**：它是 512×256 BG（`screenSize = 1`）的原始 screen-block
内存，右半屏（字节 2048 起）接着放。按 64 宽算，bank 3 的 tile 刚好拼出一个 14×4 tile 的影子椭圆
（画面 px 64..176 × 72..104，右半带 H-flip）；按 32×32 逐行读会把椭圆撕成两条错位的弧。
`trade_map_entry(tx, ty)` 因此按 `k = (tx/32)*1024 + ty*32 + tx%32` 取。

## 本端口

- `crates/firered-app/src/game.rs`：新增 `EggHatchScene` / `EggSprite` / `EggShard` +
  `EGG_SHARD_VELOCITIES`，方法 `start_egg_hatch` / `tick_egg_hatch` / `step_egg_sprite` /
  `draw_egg_hatch`，自由函数 `spawn_egg_shard` / `step_egg_shards` / `hatch_put` /
  `blit_hatch_mon` / `hatch_fade`。
- 触发：`daycare_step_tick` 里 `hatch_tick` 返回 true 时 `start_egg_hatch(idx)`（原作是
  `EventScript_EggHatch` → `special EggHatch`，本端口直接在步进里起场景）；`update`/`draw`
  在进化演出之前接管画面；debug 状态加 `mode = "hatch"` 与 `hatch{phase,species,egg_cb,shards,mon,fade}`。
- 调试端口新增 `daycare_step {count}`（harness 专用：蛋要 255 步才走完周期，靠走格子在脚本里不现实）。
- 分层照原作：BG1 桌面（tilemap 条目 bank 0 → 文字框调色板、bank 3 → `gba_pal2` 第三 bank）→
  BG0 消息框（复用 `textbox_frame()`）→ 碎片/蛋/怪（OBJ）→ 消息文本 → 整屏淡入淡出
  （`hatch_fade` 按 fade/16 向黑或白插值，对应 `BeginNormalPaletteFade`）。

## 自测截图（`ours-hatch-*.png`）

debug server 驱动：`give_pokemon {species:TOGEPI, level:5, egg:true, egg_cycles_left:1}` →
`daycare_step {count:255}` → 逐帧抓：

| 帧 | 状态 | 看到什么 |
|---|---|---|
| `ours-hatch-1-egg` | phase 1, fade 0 | 蛋（anim 0）落在影子平台上，未裂 |
| `ours-hatch-2-crack` | egg_cb 0, shards 1 | 第一道裂纹（anim 1）+ 1 块碎片 |
| `ours-hatch-3-cracks` | egg_cb 2, shards 2 | 第二道裂纹 + 2 块碎片飞起 |
| `ours-hatch-4-flash` | egg_cb 4, fade 2, shards 8 | 白闪起头 + 满天碎片 |
| `ours-hatch-5-reveal` | egg_cb 5, fade 16, mon=true | 全白（怪在白闪后面，正是原作观感） |
| `ours-hatch-6-message` | phase 5, fade 0 | 孵出的 TOGEPI 站在影子上 + 「TOGEPI hatched from the EGG!」 |

消息行是白字黑底（fg=5 / bg=0），与 decomp 的 `{0,5,6}` 一致；框体是战斗文字框。
（位置订正：`EggHatchPrintMessage` 的 x/y 是**像素**偏移，不是 tile——(0,3) 是 (16,123) 而非
(16,144)，M478 修掉并把这里的截图重抓了一次。）

## 电池

- `cargo test` **741 全绿**（app 573 + data 168，4 ignored）；`--features debug-server` 的
  `wire_json` 加了 `daycare_step` 用例。
- visual oracle **十六场景全部 pass**（15×0px + `summary_flip` 26px / 0.0677%）、校准 3/3。
- 内容回归 11/11；playthrough m01–m05 通过。

## 已知缺口（下一刀）

- [ ] **孵出后的取名提示**：原作 state 8/9 打 `gText_NickHatchPrompt`（"Would you like to
  nickname the newly hatched X?"）+ YES/NO，选 YES 进 `DoNamingScreen`。本端口没有昵称数据模型
  （`Mon` 无 nickname 字段），所以这里 A 直接进淡出——要做就得连摘要页/队伍/战斗的名字显示与存档一起改。
- [ ] **ROM 侧 oracle 帧**：`CB2_EggHatch_1` 没有 ROM savestate（存档里没有蛋），这一整场都只有
  decomp 参数 + 本端口截图，不是逐像素对照。
- [ ] 叫声/号角（`PlayCry_Normal` / `MUS_EVOLVED`）本端口无音频，用 60 / 150 帧代替等待；
  淡入淡出按 16 帧线性插值近似 `BeginNormalPaletteFade` 的调色板淡变。
- [ ] `Egg_5` 的 `sAffineAnim_Battler_Emerge` 用最近邻缩放近似，不是 GBA 的仿射采样。
- [ ] `sEggOriginTexts` 其余六档来源；蛋页/三块新界面的 ROM 帧；前进翻页第 9 帧 26px。
