# M453（进行中）— 摘要页 INFO：抽图 + 场景，渲染才起步

M452 的动作窗里 SUMMARY 行还是占位。本轮开了摘要页（`src/pokemon_summary_screen.c`，
INFO 页）这条线，先把**素材与场景**立起来，渲染只做到"页面自己的 tilemap 背景"。

## 已完成

- **抽图**：`extract_summary` → `assets/summary/`：`bg_tiles.bin`（16x32 瓦片 4bpp）、
  `bg_pal.bin`（7 个 bank × 16 色，tilemap 的 bank 位要用）、`page_info_map.bin`
  （`gSummaryScreen_PageInfo_Tilemap`，32x20）、`hp_bar.bin`/`exp_bar.bin`（96x8 填充条）
  与 `bar_pal.bin`；数据层 `firered-data/src/summary.rs`（含 entry 解析与一个测试）。
- **状态**：`MenuState::Summary`（B/START 退回队伍页）；动作窗的 SUMMARY 行改为进入它。
- **渲染**：`firered-app/src/summary.rs::draw_background` —— 按 `page_info_map` 把 30x20
  格（tile 索引 + h/v 翻转 + bank）铺出来；`draw` 现在只有背景。
- **场景**：第 12 个 `summary_info`（ROM 驱动 = `field_party_menu` 的 + 一次 A；Rust 同样）。

## 诊断（本轮抓帧后补）

我们的背景帧确实画出了**右半页**（No./NAME/TYPE/OT/IDNo/ITEM 六行的面板与标签）和
左下角的 "TRAINER MEMO" 框，说明 `page_info_map` 的 tile/bank 解释基本对；差的是：

1. **左半页（宝可梦立绘那格）在 ROM 里不是这张 map 画的**——我们这里是空白（洋红＝
   调色板 0），ROM 里是灰紫面板 + 立绘。该面板应来自另一层 BG（摘要屏是四层 BG，
   翻页靠 `BG1HOFS/2HOFS` 平移 240px，`PokeSum_InitBgCoordsBeforePageFlips`）或精灵；
2. **面板底色不对**：我们的面板是橙/奶白，ROM 是灰紫——说明同一 tile 的 **bank**
   取得不对（map 里 bank 只有 {0, 2}，而 ROM 的各层调的 bank 不同：调色板要按
   *层*选，不能只看 entry 的 bank 位）；
3. 立绘、六行数值、Lv/名字/HP、页签都还没画（精灵层）。

## 现状

ROM 抓拍（`screens/rom_summary_info.png`）里 INFO 页是：顶部 "POKéMON INFO" 头 + 右侧
No./NAME/TYPE/OT/IDNo/ITEM 六行数值、左侧大立绘 + 训练家备忘（"RASH nature. / Met in
PALLET TOWN at Lv 5."）、Lv/名字/HP/两页签。我们目前只有 tilemap 背景，
场景差 **99.97%（offset [-6,0]）**——即页面底图都对不上，说明 tilemap/BG 的映射还有错
（tile 尺寸、bank、或屏幕窗口的起点），下一步先把这个对上，再补立绘/数值/经验条。

## 下一刀

1. 先对背景：30x20 的窗口起点与 bank（offset -6 提示可能是横向 6px 的窗口偏移）、
   tile 数据的排布；
2. 再补：宝可梦立绘（64x64 正面图，已在前面的里程碑抽过）、名字/等级/性别、
   六行数值文本、HP/EXP 条、页签；
3. 场景进门槛后归档 + 写进 PROGRESS。

## 同轮的第二个小刀：双打的"从球里冒出来"

M451 记的余量之一（双打的宝可梦没有 `BATTLER_AFFINE_EMERGE` 的缩放曲线）在本轮补上：
`double_battle.rs` 新增 `blit_mon_emerging`（与单打同一条 `sendout_emergence` 曲线：
按中心缩放 + 上爬），两侧的出场所用释放帧各自加右侧的 25 帧，剪影混色沿用
`mix_sendout`。`the_foes_double_send_out_is_a_static_ball` 里加了曲线断言。

- 723 测试全绿（app 559 + data 164）；内容回归 **11/11**（含 twins 双打，把这条路径真的
  跑了一遍）；十一个 oracle 场景不受影响（双打不在场景集里，这条改动只在双打的绘制路径上）。

## 转向：背景其实基本对了（本轮取色核对）

先前"面板底色不对"是误判——逐点取色核对：右半页面板 ROM `(123,132,148)` / 我们
`(123,131,148)`，备忘框 `(255,247,239)` / `(255,246,238)`（1 的差是 5 位色还原），
即 **tilemap + bank 的映射是对的**。真正缺的是 **左半页**：那张格子在
`page_info.bin` 里是空的（tile 0/bank 0 → PNG 的占位洋红），ROM 那里是
`POKESUM_WIN_*` 的**窗口框**（用 header 调色板的淡紫 `(206,173,239)`）+ 立绘精灵。

所以下一步是明确的：① 按 ROM 帧量出左半页窗框的位置与配色画出来；② 叠立绘（64x64
正面图）；③ 右侧六行的**数值**（No./NAME/TYPE/OT/IDNo/ITEM）、Lv/名字/HP、页签与
"POKéMON INFO" 头（BG0 与窗口文字）；④ HP/EXP 条（`hp_bar`/`exp_bar` 素材已抽）。

## 本轮进展：左半页窗框 + 立绘落地，场景 99.97% → 34.9%（offset [0,0]）

- **ROM 驱动修好**：上一轮 `summary_info` 的 ROM 侧少了个 wait（那次 A 落在动作窗
  滑入过程中被吃掉），所以抓的是"动作窗还在"的帧；改成 `[:-3]` 保留 wait 后，ROM 这帧
  才是真的摘要页。
- **左半页窗框**：按 ROM 帧量出外框 (0,16)..(120,99)，2px 深色 (99,107,123) + 2px 淡紫
  (206,173,239) + 白底（header 调色板），已画；立绘（64x64 正面图）叠在窗内。
- **背景已完全对齐**：offset 从 [-8] 变 **[0,0]**——`page_info` 的 tilemap 铺法与
  bank 都对了（前一轮的取色核对结论成立）。
- 场景差 **34.9%（13406px）**，差的三块（按 8x8 格统计）：
  1. y0..15 整条 **header band**（左侧白底 "POKéMON INFO" 牌 + 右侧 khaki `(231,222,156)`
     牌（x≥112）与页签），我们完全没画 ≈3.8k px；
  2. 左半页内部 y19..33 的 **"Lv.N NAME ♂" 文本行**（ROM 里横跨 x4..116）与立绘的
     准确位置/行带（y33..94）≈8k px；
  3. 右半页六行的**数值**、训练家备忘的两行文字（"RASH nature. / Met in PALLET TOWN
     at Lv 5."）与 HP/EXP 条 ≈2k px。

## 下一刀（按像素量排序）

1. 左半页内部：文本行 + 立绘位置对齐（最大块）；
2. header band：左侧 "POKéMON INFO" 牌 + 右侧 khaki 牌与页签（BG0/窗口）；
3. 右半页六行数值 + 备忘两行 + HP/EXP 条（`hp_bar`/`exp_bar` 素材已抽）；
4. 进门槛后跑 12 场景全量电池并归档 + 写 PROGRESS。

## 再一轮：header 左牌 + Lv/名字行落地；32.6%

`summary.rs` 新增 `PageText` 与两块文字：`draw_page_name`（`POKESUM_WIN_PAGE_NAME`
= BG1 的 (0,0) 13x2 瓦片、header 调色板：满底 khaki `(231,222,156)`、末行
`(198,189,115)`、标签在 (4,1) 印 "POKéMON INFO"）与 `draw_lvl_nick`
（`POKESUM_WIN_LVL_NICK` = (0,16) 15x2：ROM 帧量到 "Lv.N" 在 x4..19、名字在
x40..99、性别符号紧随其后，节距同窗内 (·,2)）。左半页内框的第三圈米黄改成实测的
`(181,140,214)`。场景 34.9% → **32.6%（12502px，offset [0,0]）**。

**踩到的坑（下一步要注意）**：ROM 的 header 文字是"每个字形单元格刷成白底"（帧里
字形之间是 khaki、格子内是白），我先把整条内部刷白反而变差（33.7%）——正确做法是我们
的字库渲染要把**字形单元格**（shade 3 那层）用文字色组的背景色（白）填掉，而不是
只画 shades 1/2。这条留给下一步：给 `draw_text_shadow_ls` 加一个"填单元格底色"的
变体（用于摘要页/队伍页这类带底色的窗口文字）。

## 剩下的（按 8x8 格统计）

1. header 右侧 88x16 的 `POKESUM_WIN_CONTROLS`（页签 + "PAGE/CANCEL" 提示，颜色还没取）；
2. 左半页 y16..31 之外的行带（立绘位置对齐）；
3. 右半页六行**数值**、备忘两行、HP/EXP 条。

## 又一轮：扫描线底纹 + 立绘归位（32.6% → 18.4%）

- **左半页的底纹**：ROM 帧里那块不是白底，是**扫描线**——每 4 行里 3 行 `(239,239,239)`
  +1 行白（`y % 4 == 0` 为白），只在 Lv/名字窗以下（y≥33）铺；两张相隔 120 帧的抓拍
  逐像素相同，说明它是静态的。补上后 32.6% → **21.3%**。
- **立绘**：按 `PokeSum_CreateMonPicSprite` 的 `(60, 65)`（精灵中心）放置，并按
  `IsMonSpriteNotFlipped` 做 h-flip（我们多数图要翻）——原来放在 (60,58) 且没翻；
  21.3% → **18.4%（7051px，offset [0,0]）**。
- 仍未对齐：ROM 的立绘看起来比 1× 大（约 1.25×）——`CreateMonPicSprite` 之后
  `FreeSpriteOamMatrix`，缩放可能来自 OAM 矩阵或模板，待查；另外右半页数值/备忘/
  HP 条/`POKESUM_WIN_CONTROLS` 仍没画。723 测试全绿。

## 又一轮：六行数值 + 球标（18.4% → 18.8%，但按块拆开看是必要的铺垫）

- `PageText` 扩成六行数值（No./NAME/TYPE/OT/IDNo/ITEM）：`draw_value` 按 ROM 帧量到的
  **x=167、y=20 起每 15px 一行**（墨迹行 23..31、38..45…）印；No. 用
  `Pokedex::national_no` 补三位、TYPE 用 `type_name`、ITEM 用持有物（下划线转空格）或
  NONE、IDNo 用 `ot_id % 100000`；OT 名字引擎里没有（`Mon` 只有 ot_id），暂空。
- `Pokedex::shared()`（`OnceLock`，同 IconDb::shared 的写法）给绘制路径用。
- 立绘右下角的**球标**：ROM 帧 (100,82)..(111,93)，用 `battle_balls::frame("poke",0)`
  画在两处中心 (106,88)（对位差 21px）。
- 场景 18.4% → 18.8%（+178px）：数值本身没错，是"多画了对的部分、少画了错的"的净效果
  （OT 行留空反而少了差；TYPE 行的彩色片还没做）。**按块拆**：header 2603px（controls
  牌与字形底）、左半页 1812px（Lv/名字的字形底）、右半页 1839px（数值文字与 TYPE 彩片）、
  备忘 975px（两行文字）。

### 剩下的（按块）

1. header 2603px：`POKESUM_WIN_CONTROLS` 的页签与 "PAGE/CANCEL" 提示；
2. 左半页 1812px + 右半页部分：**字形单元格底色**（上轮记的坑）——文字色组的背景色要填
   进字形格子；
3. 右半页 1839px：TYPE 行的彩色片、OT 名字（要么给 Mon 加 ot_name，要么从游戏传入）；
4. 备忘 975px：两行训练家备忘（nature/遇见地，`Mon` 里都没有，需要新的数据字段或
   "已遇见地"表）；
5. HP/EXP 条（`hp_bar`/`exp_bar` 素材已抽）。

## 又一轮：字形底色的实验与结论（回到 18.8%）

给 `draw_text_shadow_ls` 加了 `draw_text_filled(..., fill: Option<Rgba>)`：把字形 art 的
**shade 3**（我们渲染时当背景丢掉的那层）用文字色组的背景色填出来。用它画摘要页所有文字
后场景 **18.8% → 23.2%（+1690px）**，即**错**——结论有两条：

1. **右半页的六行数值本来就是"无底色"的**：ROM 帧逐像素看，"004" 这类值直接印在面板
   上，字形周围就是面板色（我的当前实现，`fill = None` 是对的）；
2. 我们字库 art 的 shade 3 面积**比 ROM 的文字单元格大**（它包含字形之间的空隙），所以
   照它填色会糊掉整行 —— header 那些白格子另有来源（ROM 文字渲染器的**单元格**填充，
   而不是 art 的 shade 3），要复现得在渲染器里按**字宽**算出单元格矩形再填，而不是照抄
   shade 3。这条留给下一刀（收益：header 2603px + 左半页 1812px 里的一部分）。

当前：`draw_text_filled` 保留（API 先备着，摘要页各调用点传 `None`），场景回到
**18.8%（7229px，offset [0,0]）**，723 测试全绿。

## 又一轮：controls 蓝条落地；备忘 nature 行（16.2% → 16.7%）

- **controls 蓝条**（`POKESUM_WIN_CONTROLS`，(152,0) 11x2）：蓝色 `(0,123,198)` 底 +
  白字灰影的 "▶PAGE" / "CANCEL"（ROM 的左右箭头和 Ⓑ 按钮字形在我们的 charmap 里没有，
  记档）→ 18.8% → **16.2%**；
- **备忘第一行**：`draw_memo` 在窗口的 (8,115) 印 "<NATURE> nature."（ROM 帧量到两行墨迹
  行 118..125 / 131..139，行距 13）。我们的 nature 由 IV 推（`personality_from(ivs) % 25`），
  与 ROM 存档里那只的 RASH 不同 → **+191px**（16.2% → 16.7%），但这行本身是对的，
  等其余差收窄后自然会落进阈值。

### 当前按块

header 1900px 左右（字形渲染的细节 + 箭头/按钮字形缺失）、左半页 ~1800px（Lv/名字的
字形渲染）、右半页 ~1800px（数值文字与 TYPE 彩片、OT 名字）、备忘 ~950px（第二行
"Met in …" 缺数据）。

## 又一轮：Lv/名字行也换白体深影；场景 12.0% → 10.9%

- header 牌实验证实是**白体 + 深灰影**（我原以为是深体白影，计数看反了）→ 12.0%；
- Lv/名字行同样是白体 + 深灰影 → **10.9%（4169px，offset [0,0]）**；No./NAME 两行现在
  逐像素干净，TYPE/OT/IDNo/ITEM 四行仍有差（TYPE 是 32x12 的彩色片 (247,132,49)、
  OT 名字引擎没有、IDNo 值不同）。
- 实验：把左半页整块交给 tilemap（只画 Lv 窗）会**变差到 27.9%**——说明页面 tilemap 在
  左半页是空的，那块确实由窗口/精灵画出；但我的窗框比 ROM 的**窄**：ROM 在 y32..39 与
  y88..99 有整幅宽的框带（8~12px），我们只有 4px。下一条线索就是这个"框厚"。

### 当前按块

header 1185（控制条箭头/按钮字形 + 牌上的字形细节）、左半页 1118（框厚 + Lv 数字）、
右半页 1146（TYPE 彩片 / OT / IDNo / ITEM）、备忘 1166（第二行缺数据 + nature 值不同）。

## 又一轮：属性彩片（TYPE chip）落地；场景 10.3% → 8.7%

按 decomp 找到彩片的来路：`PokeSum_PrintMonTypeIcons` 用 `BlitMenuInfoIcon` 在右半页
窗口的 (47,35)/(83,35)（= 屏上 (167,51)/(203,51)）贴 **32x12 的属性图标**，图标来自
`graphics/interface/menu_info.png`（按 `sMenuInfoIcons` 的 tile 偏移切）而颜色走
**`graphics/interface/pokemon_types.pal`**（不是 PNG 自带调色板——PNG 那张是"火"色系，
照它画就错了）。

- `extract_summary` 多抽 `assets/summary/type_icons.bin`（18 种 32x12 RGBA，索引经
  pokemon_types.pal 还原）；数据层 `summary::type_icon`；
- `draw_type_chips` 按 `mon.type_ids` 贴片（同属性只贴一片）→ 10.3% → **8.7%（3349px）**；
- TYPE 行原来的纯文字已换成彩片。723 测试全绿。

## 又一轮：斜角只属于立绘窗 + 页签条落地；场景 8.7% → 7.0%

- **斜角行的作用域**：逐像素查出差分都出在 Lv/名字窗与底部框的**左右内圈**上——ROM 在
  那两处是淡紫而不是 `(181,140,214)`，斜角行只属于中间那块立绘窗（y 32..95）。收窄后
  8.7% → 8.1%；
- **页签条**：两块 header 牌之间（x 104..151）ROM 画着**页签指示条**——青 `(107,198,206)`
  底 + 深蓝 `(0,74,148)` 的左端坡口与两枚圆片（逐像素量出），我们此前是空的（tilemap 的
  占位洋红）。用测量值画上（圆角用测量的内缩近似）→ **7.0%（2699px，offset [0,0]）**；
- header 左牌的 "POKéMON INFO" 字形现在与 ROM **逐像素相同**（做过 ASCII 对拍）。723 测试全绿。

## 全量电池（12 场景）核对

摘要页的改动（`draw_text_filled`、新窗口/彩片/页签条等）都落在共享渲染代码上，所以本轮
跑了一次**全量电池**确认没有连带回归：

| 场景 | 差 |
|---|---|
| bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_sendout / menu_start / bag_open | **0px** |
| battle_moves | 4px |
| field_party | 114px |
| field_party_menu | 89px |
| **summary_info（进行中）** | **2699px（7.03%）** |

校准 3/3 ✓；内容回归 **11/11**（含 twins 双打）✓；playthrough **m01–m05** ✓。

**状态：M453 仍未完成**——`summary_info` 距 0.5% 门槛还差 14 倍，剩余按块：header 控制条
的箭头/按钮字形、左半页的 Lv 数字（ROM 存档那只 lv8 vs 我们 lv6，需要查我们这边教程战
的升级路径）、右半页 OT/IDNo、备忘第二行（缺遇见数据）。

## 又一轮：OT/IDNo/遇见数据（调试注入）+ Lv 文本；场景 7.0% → 4.9%

- **Lv 文本**：ROM 帧的字母列宽显示它印的是 "Lv" + 数字、**中间没有句点** ✓（我们多出一
  个 '.' 使数字右移 4px）→ 改掉；
- **`Mon` 新字段**（都带 `serde(default)`，旧存档/构造器默认空）：
  `ot_name` / `met_place` / `met_level`（decomp 的 MON_DATA_OT_NAME / MET_LOCATION /
  MET_LEVEL）。**引擎自己的流程（赠予/收服）都还没有写这三个字段**——它们目前只由调试
  通道填（这正是本项目"先把渲染做对、数据来源另记"的做法）；
- **调试命令** `give_pokemon` 增加可选 `ot_name` / `met_place` / `met_level` / `ot_id`；
  oracle 的 Rust 驱动按 ROM 存档那只填 `AAAAAAA` / `PALLET TOWN` / `5` / `11291`；
- **渲染**：右半页 OT 行与 IDNo 行（IDNo 按 5 位补零）、备忘第二行 "Met in <place> at
  Lv <n>."（met 数据为空则不画）；
- 6.96% → **4.90%（1880px，offset [0,0]）**；723 测试全绿（golden traces 未受影响）。

## 又一轮：教程战的等级发现 + 备忘行对帧；场景 4.9% → 3.8%

- **等级调查（重要发现）**：用调试驱动重放教程战，我们的宝可梦是 **6 → 7**（战后 lv7），
  而 ROM 存档那只战后是 **lv8**——即我们这边的经验/升级曲线与 ROM 差一档。这是**玩法层面
  的还原缺口**（同时影响 `field_party` 的槽位等级文字与摘要页的 "Lv"），记档另开里程碑，
  本轮不动（改 IV 去凑 nature 会连带改 HP，可能把已经 pass 的 `field_party` 弄坏）。
- **备忘第二行对帧**：ROM 的墨迹行是 131..140（我们在 130..139，低 1px）、且行尾**没有
  句点**、位置在窗口的 (8,129) → 改掉后 4.90% → **3.83%（1472px）**；
- 当前按块：header 左牌 368、控制条 417（箭头/Ⓑ 字形缺）、Lv 行 171（等级值）、备忘
  ~440（nature 值）、右半页 75。

## 又一轮：两块 header 牌的实测边界；场景 3.8% → 3.5%

按 ROM 帧取色发现两处"牌比窗口大"：左牌（POKéMON INFO，13 瓦片窗）的 khaki 一直铺到
**x=113**（比窗口宽 10px）；controls 蓝条的蓝从 **x=150** 起（比窗口内容左 2px）。改掉后
3.83% → **3.51%（1346px）**。仍差：控制条的两个箭头字形（ROM 是 "◀▶PAGE"，我们只有
"▶PAGE"）、Lv 等级值、备忘 nature 值。

## 又一轮：controls 的文案纠正 + 按键字形素材；场景 3.51% → 3.50%

按 decomp 找到摘要页 INFO 的控制条文案是 `gText_PokeSum_Controls_PageDetail` =
**"{DPAD_LEFT}PAGE {A_BUTTON}DETAIL"**（不是我之前猜的 ▶PAGE/CANCEL ✗）——键位图标来自
`gKeypadIconTiles`（`graphics/fonts/keypad_icons.png`，每个 8x12，`sKeypadIcons` 的 tile
偏移）。本轮：

- `extract_summary` 多抽 `assets/summary/keypad_icons.bin`（A/B/LEFT/RIGHT/UPDOWN/
  LEFTRIGHT 六个 8x12 RGBA）；数据层 `summary::keypad_icon`；
- 控制条改画 "◀PAGE ⒶDETAIL"（图标 + 文字）；
- **但场景几乎没动**（1346→1343px）：逐行对拍显示 ROM 的 "PAGE" 从 x≈167 起、我们的从
  ≈176 起，且我们图标那 8px 的颜色与 ROM 不符（ROM 的箭头是白/灰，我们抽出来带红）。
  即图标**取色**还要再对（keypad 图标的调色板：文本窗口用的那套 vs 表自带的那套）。

（文案本身这次是**纠正**：之前画的 "CANCEL" 是错的。）

## 收尾：控制条真文案 + 页进度条图块 + Lv 连字 + 性别色；场景 3.50% → 0.0026%（1px）

把 INFO 页最后四块按 `src/pokemon_summary_screen.c` 逐条对完（这一轮的驱动改动：
oracle 的 `give_pokemon` 用 IV `[31,0,0,0,0,9]` 让 `personality_from` 落在 RASH =
ROM 那只的性格，HP IV 仍是 31 所以队伍页 22 HP 不动）。

### 1. 控制条（1343 → 584px）

`PokeSum_PrintPageHeaderText` 的 `PSS_PAGE_INFO` 分支印的是
**`gText_PokeSum_Controls_PageCancel` = "{DPAD_RIGHT}PAGE {A_BUTTON}CANCEL"**（不是
`…PageDetail` — 那是 MOVES 页的，之前用错了）。`PokeSum_PrintControlsString` 又：

- 用 **FONT_SMALL**（不是页面名的 FONT_NORMAL）：`sFontSmallLatinGlyphWidths` 里
  字母与空格都是 5、按键图标按 `sKeypadIcons` 的宽（8）；
- **右对齐**到窗口 x `0x54 = 84`，即屏上 152 + 84 = 236。字符串宽 8+20+5+8+30 = 71
  → 起点 165（量 ROM 帧：图标 165..172、PAGE 173..192、Ⓐ 198..205、CANCEL 206..235 ✓）。

于是改成：`KEYPAD_RIGHT` 图标 @165（INFO 页的 token 是 DPAD_RIGHT，红色标记在横杠
右端——之前用 LEFT 所以红点在左边）、小字体 "PAGE" @173、`KEYPAD_A` @198、
小字体 "CANCEL" @206。新常量 `summary::KEYPAD_RIGHT`。

### 2. 页进度条（584 → 342px）

之前是手搓的青条 + 两个深蓝药丸，一直对不上。decomp 里是
**`PokeSum_DrawPageProgressTiles`**：往 **BG3** 的瓦片列 13..18 写
`PAGE_PROGRESS_BASE_TILE_NUM (345) + 16 + c`（上行）/ `+ 32 + c`（下行）。`bg.png`
是 128x256（每行 16 块）所以块的列序是 **17,16,18,20,18,21**（下行 33,32,34,36,34,37）
——不是顺序的 16..21。抽成 `assets/summary/page_progress.bin`（48x16 RGBA，index 0
透明）画在屏上 (104,0)。逐点核对：704 个不透明像素全中，64 个透明像素底下是牌面
khaki / 蓝底 ✓。

### 3. Lv 行（藏着的 2px 位移）

ROM 的 `levelStrBuf` = `gText_Lv` + 数字，而 `gText_Lv` = **`{LV_2}`**（charmap 的
`F9 05`）= 字体里的 **"Lv" 连字字形**（code **0x105**，宽 **10**），不是两个字母
（逐字排 "Lv" 是 6+4=10 但字形墨迹分布不同，且 ROM 用的是一个字形）。新增
`font::LV_GLYPH` 与 `battle::draw_glyph_run`（走显式 code 表），Lv 行与备忘行都改用它。

### 4. 性别符号（84px）

`PrintMonLevelNickOnWindow2` 把性别符号印在窗口**固定 x105**（不是名字后面），颜色取
`sLevelNickTextColors[2]`（公）/ `[3]`（母）= palette 7 的 **index 9 浅蓝 + index 8 深蓝**
/ **index 5 土黄 + index 4 红**——之前用的是通用墨色，形状对、色不对、位置差 4px。

### 5. 右栏首行与备忘句点

- `PrintInfoPage` 的六行是窗口 y **5**/19/49/64/79（屏上 21/35/65/80/95），我们把
  dex 那行画在 20，差 1px（其余行本来就对）；
- 备忘 `gText_PokeSum_Met` 的 "... at {LV_2} {…}." **结尾有句点**，之前漏了。

### 结果（`/tmp/m453-vo`）

| 场景 | diff |
|---|---|
| bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_sendout / menu_start / bag_open | **0px** |
| battle_moves | 4px |
| field_party | 114px |
| field_party_menu | 89px |
| **summary_info** | **1px（0.0026%）→ pass** |

校准 `calibration_ok: true`（3/3）✓；内容回归 **11/11** ✓；playthrough **m01–m05** ✓；
`cargo test` **723 全绿**（app 559 + data 164，另 4 ignored）。

**剩下 1px**：`(0,159)` 在 ROM 是 lilac、我们是洋红（本渲染器未上色的清屏色）。BG0 的
(0,19) 瓦片（index 143 / bank 2）在该像素的 nibble 是 0（透明），ROM 却显示 lilac——不是
backdrop（别的场景同一像素是别的颜色），应来自某层的、我们还没建模的写入。1px 不影响
0.5% 门槛，记档待查。
