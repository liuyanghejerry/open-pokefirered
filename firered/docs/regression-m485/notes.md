# M485 — `learn_move.c` 的整屏界面（MOVE MANIAC 的选招页）

M482 把 MOVE MANIAC 的**流程**做通了，但"教哪一招"用的是引擎自己的选招面板。
这轮把原作的 `src/learn_move.c` 整屏界面做出来，接进同一条流程。

## 原作

- **BG**：`graphics/interface/learn_move.png`（128×16，32 个 8×8 tile）+ `learn_move.bin`
  （32×32 tilemap），调色板 `gMoveRelearner_Pal` 加载在 BG_PLT_ID(0)。
- **窗口**（`sWindowTemplates`，像素坐标）：

| 窗 | tile 位置/尺寸 | 像素 | 内容 |
|---|---|---|---|
| 0 | (0,0) 6×7 | (0,0) 48×56 | 招式属性图标 `MENU_INFO_ICON_*` 的底板：类型图 (1,4)、PP 标 (1,19)、EFFECT 标 (1,34) |
| 1 | (10,0) 5×5 | (80,0) 40×40 | POWER 标 (80,4)、ACCURACY 标 (80,19) |
| 3 | (15,0) 3×5 | (120,0) 24×40 | 数值：威力 (121,4)、命中 (121,18) |
| 4 | (5,2) 3×3 | (40,16) 24×24 | PP 值 (42,18) |
| 5 | (2,6) 15×8 | (16,48) 120×64 | 招式说明（`gMoveDescriptionPointers`） |
| 6 | (19,1) 10×12 | (152,8) 80×96 | 可回忆招式列表（`ListMenu`，14px 行、▶ 在窗内 x0、文字 x8） |
| 7 | (2,15) 26×4 | (16,120) 208×32 | 脚本的消息（文本 (0,2)） |

- **图标素材**：`gMenuInfoElements_Gfx`（`graphics/interface/menu_info.png`）+
  `sMenuInfoIcons`（每块的 tile 偏移与像素尺寸：类型图 32×12、TYPE/POWER/ACCURACY/PP/EFFECT
  标 40×12、捕获球 12×12）；这套界面的窗口 0–2 用 `paletteNum = 13`，而
  `MoveRelearnerLoadBgGfx` 往 BG_PLT_ID(13) 加载的是 `ListMenuLoadStdPalAt(…, 1)` = **第二套
  调色板**（`pokemon_types.pal`，白字深底）；数值/说明窗口用标准的 15 号调色板。

## 本端口

1. **抽取**：`convert.py::extract_learn_move` → `assets/learn_move/`（上一轮已落），
   `convert.py::extract_menu_info` → `assets/menu_info/`（tiles + 两套调色板）；
   `firered-data::learn_move` 提供取用接口 + 资产自检用例。
2. **界面**：新模块 `firered-app/src/learn_move.rs`——BG tilemap 逐格绘制（含翻转位）、
   芯片按 `sMenuInfoIcons` 的偏移/尺寸贴（类型图用摘要页那套 `type_icon`，其余用 sheet），
   数值与说明用文本，列表与消息框按窗口几何。
3. **接线**：`MoveChoice` 状态里"有自己列表"（MOVE MANIAC 那条）时改画这个界面，
   Ether/PP-Up 的选招仍走引擎面板；输入/流程完全不变（M482 的链原样跑通）。

## 自测截图（`ours-maniac-*.png`）

沿用 M482 的驱动（Two Island MOVE MANIAC，CHARMANDER Lv20 会 SCRATCH/GROWL）：

- `ours-maniac-3-list`：整屏界面——左上 FIRE 类型图、PP 25、EFFECT；右上 POWER 40、
  ACCURACY 100；下方 EMBER 的三行说明；右侧列表 EMBER / METAL CLAW / SMOKESCREEN
  （▶ 在 EMBER）；底部消息 "Teach which move to CHARMANDER?"。
- 其余帧（队伍页 / 摘要页第 5 槽 / 学会文本 / 回到野外）与 M482 一致。

## 电池

- `cargo test` **752 全绿**（app 579 + data 173；新增 `the_screen_art_is_the_decomps_own`）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 列表行没有滚动箭头（原作 `SpawnListMenuScrollIndicatorSprites` 那对摆动的小三角）；
      本端口列表最多 6 行可见（原作的窗口是 7 行的量）。
- [ ] 该界面只在 MOVE MANIAC 这条入口用；原作还有别的入口（学习机失败后的重试等）没接。
- [ ] 没有 ROM 侧 oracle 帧（Two Island 不在 16 场景里）。
- [ ] PC 道具柜的图标/说明（M481 遗留）。
