# M501 — 浆果袋（BERRY POUCH）整屏

长期记档里的"浆果袋"缺口：KEY ITEMS 里用 BERRY_POUCH，
`FieldUseFunc_BerryPouch`（`src/item_use.c`）→ `ItemMenu_StartFadeToExitCallback` →
`InitBerryPouchFromBag` → `InitBerryPouch(BERRYPOUCH_FROMFIELD, CB2_BagMenuFromStartMenu, 0)`。
退出回调是**背包**（`CB2_BagMenuFromStartMenu`），所以袋子收起来时回到背包页，不是回到地面。

## 原作几何（`src/berry_pouch.c`）

| 用途 | 窗口表 `sWindowTemplates_Main` | 像素 |
|---|---|---|
| 列表（window 0，BG0） | (11,1) 18x14 | **(88,8) 144x112** |
| 说明（window 1，BG0） | (5,16) 25x4 | **(40,128) 200x32**，文字在窗口内 (0,2) |
| 标题（window 2，**BG2**） | (1,1) 9x2 | **(8,8) 72x16**，"BERRY POUCH" 居中、y=1 |

- BG 优先级 `sBgTemplates`：BG2 **0**、BG0 1、BG1 2 —— 标题窗在最前，列表/说明窗其次，
  背景画（BG1）在最后。三层都会盖住 BG1 里画好的窗框，只留下窗框**露在窗矩形之外**的部分。
- 三个窗口 `paletteNum = 15`（`gStandardMenuPalette`：entry 0 白、2 文字 636363、3 阴影 D5D5CD），
  且 `BerryPouchInitWindows` 对三个都 `FillWindowPixelBuffer(i, PIXEL_FILL(0))` —— 窗口内是**白色**，
  所以 BG1 画稿里那三个"框+底"的盒子只贡献边框（画稿的框正好落在窗矩形外 1-3px）。
- 列表（`SetUpListMenuTemplate`）：`item_X 9` / `cursor_X 1` / `lettersSpacing 0` /
  `itemVerticalPadding 2` / `upText_Y 2` → 行距 16，文字列 x 97，光标列 x 89；
  `maxShowed = min(numItems + 1, 7)`（`SortAndCountBerries`，numItems = 袋里浆果数，最后一行 CLOSE）。
- 行文案（`GetBerryNameAndIndexForMenu`）：
  `{FONT_SMALL}{NO}{CLEAR 0x01}<NN>{FONT_NORMAL} <名字>` ——
  `{NO}` = charmap 的 `F9 08`（小字体的 "No." 连字，宽 8px），`{CLEAR 0x01}` 只是 1px 的间隙，
  `<NN>` = `itemId - FIRST_BERRY_INDEX + 1` 两位前导零，名字用正体字。
- 数量（`BerryPouchItemPrintFunc`）：小字 `×{STR_VAR_1}`，数量 `STR_CONV_MODE_RIGHT_ALIGN` 补到 **3 位**，
  印在窗口 x 110 → 屏幕 x 198。
- 说明（`PrintSelectedBerryDescription`）：`BerryPouchPrint(1, FONT_NORMAL, str, 0, 2, 2, ...)` ——
  字距 **2**；CLOSE 行印 `gText_TheBerryPouchWillBePutAway` = "The BERRY POUCH will be\nput away."。
  文本超宽时不折行（打印机只按窗口裁像素），所以一条 34 字的描述行会在窗口右缘被截断。
- 箭头（`CreateScrollIndicatorArrows_BerryPouchList`）：
  `AddScrollIndicatorArrowPairParameterized(2, 160, 8, 120, numItems - maxShowed + 1, …)` →
  中心 (160,8)/(160,120) → 图案 **(152,0)/(152,112)**，阈值按 s32（装得下就是 0，两支都藏）。
- 精灵（`CreateBerryPouchSprite`）：`berry_pouch.png` 64×64，建在 **(40,76)**，OAM 层（盖住窗口）。
- A 菜单 `sContextMenuActions`（USE / TOSS / GIVE / EXIT）本端口未做（见缺口）；
  `Task_BerryPouch_Use` 走的是道具自己的 `ItemId_GetFieldFunc` —— 浆果是队伍菜单类，
  所以进了队伍页（`ITEM_TYPE_PARTY_MENU`，空队时印 `gText_ThereIsNoPokemon`）。
- `SortAndCountBerries` 先 `SortAndCompactBagPocket`：**按 itemId 排序**，袋子里的顺序与获得顺序无关。

## 本端口

- `tools/firered-asset-converter/convert.py` 新增 `extract_berry_pouch`：
  `graphics/berry_pouch/background.{png,bin}` + `background_female.pal` 编成 240×160 的
  `assets/berry_pouch/bg.bin`（checkout 没有男性 `.pal`，与背包屏同法用女性覆盖色），
  `berry_pouch.png` 编成 64×64 的 `pouch.bin`；`firered-data::berry_pouch` 提供两者；
- `firered-app/src/berry_pouch.rs`：整屏绘制（背景画 → 三个白窗 → 标题/行/数量/箭头/说明 → 精灵）；
- `game.rs`：`PouchMenu { cursor, frame, notice }` + 输入（上/下、B、A 用、CLOSE 行、箭头相位）；
  用袋子时 `bag.sort_pocket(..., "BERRY_POUCH")` 复刻 `SortAndCompactBagPocket` 的排序；
  背包页仍然留在背后（`self.menu` 不清），因为 `CB2_BagMenuFromStartMenu` 会把玩家送回它；
  `ItemDb::sort_pocket` 是新的排序助手（只动该 pocket 的槽位）；
- **用果子这条链**（`Task_BerryPouch_Use` → `FieldUseFunc_Medicine` → `ItemUseCB_Medicine`）：
  袋子 → 队伍页（"Use on which POKéMON?" = `PARTY_MSG_USE_ON_WHICH_MON`）→ 选人 →
  用掉果子 → **回到袋子**（`CB2_ReturnToBerryPouchMenu` = `InitBerryPouch(BERRYPOUCH_NA, NULL, 0xFF)`，
  行号保留、`SanitizeListMenuSelectionParams` 收边），道具效果那句留在 `PouchMenu::notice` 上
  等一次按键；队伍页按 B 取消也回袋子；
- `font.rs` 新增 `NO_GLYPH = 0x108`（与既有的 `LV_GLYPH`/`PP_GLYPH` 同族的 charmap 转义），
  行文案照原作的转义序列拼：`{NO}` + 1px + 两位数字 + 空格 + 正体名字；
- 绘制顺序照 BG 优先级：白窗盖住画稿的盒子，精灵最后画（它会压到列表与说明窗上）。

## 顺带修：队伍页的"用途"曾经活不过一帧

M501 早期把 `PartyPick` 从 `Copy` 改掉时写成了 `if let Some(kind) = self.party_pick.take()`，
于是**开队伍页的下一帧**（没有输入的那一帧）`take()` 就把用途吃掉了，页面随即落回
"地上的队伍页"模式（A 会弹出 SUMMARY/ITEM/CANCEL）。现在改成 `.clone()`，
用途留到玩家真的按 A/B 才清 —— 这也是为什么袋子的回程只能靠 Oracle 帧以外的实机截图发现。

## 自测截图（`ours-pouch-*.png`，6 张）

ViridianCity 的野外，8 种浆果**乱序**塞进包（PERSIM/ORAN/LEPPA/ASPEAR/RAWST/PECHA/
CHESTO/CHERI），队伍里一只 Lv10 CHARMANDER：

| 帧 | 看到什么 |
|---|---|
| `pouch-0-key-items` | 背包的 KEY ITEMS 页，光标在 BERRY POUCH |
| `pouch-1-list` | 袋子列表：No.01 CHERI BERRY … No.07 ORAN BERRY + 底部 ×N 列 |
| `pouch-2-scrolled` | 下移之后：列表滚到 No.03..No.08 并出现顶部箭头 |
| `pouch-3-close-row` | 光标落到 CLOSE 行，说明窗变成 "The BERRY POUCH will be put away." |
| `pouch-4-party` | 光标回到 ASPEAR 行按 A：队伍页 + "Use on which POKéMON?" |
| `pouch-5-after-use` | 选 CHARMANDER：果子用掉（满血 → `gText_WontHaveEffect`），**袋子回来了**，行号仍在原处 |

乱序塞入仍然按编号列出，即 `SortAndCompactBagPocket` 的排序生效。

## 电池

- `cargo test` **767 全绿**（app 591 + data 176；`--features debug-server` 下 app 592）。
  新增四条：`berry_pouch::the_windows_fill_and_the_rows_advance_like_the_printer`、
  `game::berry_pouch_screen_lists_uses_and_closes`（开屏 → 排序 → 队伍页 → 吃果子 →
  回袋子 → B 取消回袋子 → CLOSE 回背包）、`items::sort_pocket_puts_a_pocket_in_item_order`、
  `berry_pouch::the_screens_own_art_is_extracted`。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景（十五 0px + `summary_flip` 26px），
  校准 3/3 —— 见 `report.json`。

## 简化与缺口

- 袋子的 TOSS / GIVE 动作（`sContextMenuActions` 的其余项）未做 —— 背包也没有 TOSS；
  A 菜单整块没实现，USE 直接照着道具的 `ItemId_GetFieldFunc` 走；
- 用果子之后的文案用本端口自己的句子（原作是 `GetMedicineItemEffectMessage` 系列），
  `gText_WontHaveEffect` 这类"没效果"的句子照原作；
- 精灵的摇摆 affine（`StartBerryPouchSpriteWobbleAnim`）没做；
- 说明窗里的文本按打印机"只裁不折"的行为画，因此长描述会在窗口右缘截断（与原作一致），
  但**没有 ROM 侧 oracle 帧**可比（袋子要真玩到才有，harness 现在到不了）；
- 窗口内部颜色取 `gStandardMenuPalette` 的 entry 0（白），是本端口照
  `FillWindowPixelBuffer(…, PIXEL_FILL(0))` 推的；BG1 画稿在这三处画的是奶白/深蓝盒子，
  被窗口盖住，只留下边框 —— 同样没有 ROM 帧可对照。
