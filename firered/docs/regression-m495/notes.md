# M495 — 学招界面的列表窗（7 行 + CANCEL 行 + 滚动指示）

长期记档里挂着"`learn_move` 列表的滚动小三角（`SpawnListMenuScrollIndicatorSprites`）未做"。
这轮把它做掉，顺带把列表本身按 `sMoveRelearnerListMenuTemplate` 重新核了一遍。

## 1. 列表几何：7 行、14px（原来 6 行）

`sMoveRelearnerListMenuTemplate`（`src/learn_move.c:339`）自己写着：

```
.maxShowed = 7, .item_X = 8, .cursor_X = 0, .upText_Y = 0,
.lettersSpacing = 1, .itemVerticalPadding = 0, .fontId = FONT_NORMAL
```

行距 = `FONT_NORMAL` 的 `maxLetterHeight`(14) + `itemVerticalPadding`(0) = **14**（本端口原就对），
但行数是 **7**（本端口原写 6）。窗口 6 是 (19,1) 10x12 = (152,8) 80x96，7 行正好铺到 106。

## 2. 列表末尾的 CANCEL 行

`MoveRelearnerInitListMenuBuffersEtc` 在 `numLearnableMoves` 那一格写
`gFameCheckerText_Cancel`、index `0xFE`，并把 `numLearnableMoves++`（所以那个计数是"招 + CANCEL"）。
`MoveRelearnerMenuHandleInput`：A 在 CANCEL 上（或按 B）→ 印
`gText_GiveUpTryingToTeachNewMove`（"Give up trying to teach a new\nmove to {MON}?"）→ 回
"which POKéMON?" 那一步。本端口补上：列表多一行 CANCEL、光标能走到它、A 走放弃流程
（`maniac_choose` 里 `row >= maniac_list.len()` 的分支）。

## 3. 滚动指示（`SpawnListMenuScrollIndicatorSprites`）

- 图来自**这一屏自己的**精灵表 `graphics/learn_move/interface_sprites.png`
  （`sLearnMoveInterfaceSpritesTiles`，12 个 8x8 tile）：**下箭头 = tile 4-5、上箭头 = tile 6-7**
  （`sAnimCmd_ScrollIndicatorDown` 的 `ANIMCMD_FRAME(4, 5)` 与 `…Up` 的 `(6, 5)`，OAM 16x8）；
  新增 `convert.py::extract_learn_move` 的精灵表/调色板导出
  （`assets/learn_move/sprite_tiles.bin` + `sprite_pal.bin`）与
  `firered_data::learn_move::scroll_indicator(up)`；
- 位置：`CreateSprite(…, 200, 4)` 与 `(200, 108)`，16x8 的 centre-to-corner 是 (-8,-4)
  → 图案落在 **(192,0)** 与 **(192,104)**；
- 摆动：`y2 = Sin((data[1] * 10) & 0xFF, 1) * data[2]`，上箭头 `data[2] = -1`、下 `+1`，每帧
  sine 前进 10 → ±1px；
- 可见性：`if (numLearnableMoves > 6)`（即"招 + CANCEL" > 6）才出现；**上箭头永远不出现**——
  ROM 在 `InitMoveRelearnerStateVariables` 里把 `scrollPositionMaybe` 置 0 之后再没写过，
  于是它那条 `== 0` 的判断恒真。本端口照抄这个行为（并在测试里钉住）。

## 自测截图（`ours-learn-*.png`，5 张）

`TwoIsland_House` 的 MOVE MANIAC，队伍里一只 Lv40、只会 SCRATCH 的 CHARMANDER
（它的可复学招式 7 个，列表因此超过 6 行）：

| 帧 | 看到什么 |
|---|---|
| `learn-1-ask` | "Do you want me to teach a move…?" 的 YES/NO 那一页 |
| `learn-2-party` | "Which POKéMON needs tutoring?" 的队伍页 |
| `learn-3-list` | 学招界面：**7 行**（GROWL/EMBER/METALCLAW/SMOKESCREEN/SCARYFACE/FLAMETHROWER/SLASH）+ 右下 (192,104) 的**下指示** |
| `learn-4-list-scrolled` | 光标下行后的列表 |
| `learn-5-cancel-row` | 走到底：末行 **CANCEL**（ROM 的 index 0xFE），左侧信息板空着 |

## 电池

- `cargo test` **759 全绿**（app 585 + data 174；新增两条：
  `learn_move::tests::scroll_indicator_rides_the_decomps_slot`（两个相位差 10 sine 单位的
  帧相比，只有下指示那一格有墨，短列表两格都没有；改坏可见性即失败）与
  `move_maniacs_cancel_row_gives_up`）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- CANCEL 行左侧的信息板在本端口是空的（ROM 的 `MoveRelearnerMenu_MoveCursorFunc` 对
  0xFE 会清掉/不动那几块，未逐像素核）；
- 学招界面的换招确认流程（state 8/18/20 的 yes/no 与招式替换动画）本端口走的是总结界面的
  选择页（M482 的简化，未变）；
- 音效整类缺失；学招界面没有 ROM 侧 oracle 帧。
