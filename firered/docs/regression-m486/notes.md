# M486 — PC 道具柜（`item_pc.c`）页面按原作重画

M481/M484 把 bag 与商店的道具图标/说明接上了，PC 的道具柜（Pokémon Center 终端里的
ITEM STORAGE 页）还是引擎的简陋列表。这轮照 `src/item_pc.c` 重画。

## 原作

- **窗口**（`sWindowTemplates`，像素坐标）：

| 窗 | tile 位置/尺寸 | 像素 | 内容 |
|---|---|---|---|
| 0 | (7,1) 19×12 | (56,8) 152×96 | 道具列表（`item_X = 9` / `cursor_X = 1` / `upText_Y = 2`，行距 = 14 + `itemVerticalPadding 2` = 16px） |
| 1 | (5,14) 25×6 | (40,112) 200×48 | 说明窗（paletteNum 13）：文本在窗口 (0,3) = (40,115)，letterSpacing 2 / lineSpacing 1 → 15px 行 |
| 5 | (2,15) 26×4 | (16,120) 208×32 | 消息框（paletteNum 11） |

- **数量**：`ItemPc_ItemPrintFunc` 在窗口 x 110 用 FONT_SMALL 印 `gText_TimesStrVar1`（"xN"）→ 屏幕 x 166。
- **说明**（`ItemPc_MoveCursorFunc`）：光标一动就重印；**TM/HM 印的是它教的招式名**
  （`ItemIdToBattleMoveId` → `gMoveNames`），其余印 `ItemId_GetDescription`；列表末行（返回）
  印 `gText_ReturnToPC`；图标用 `CreateItemMenuIcon` 的 item_pc 变体（`y2 = 147` → 中心
  (24,147)、左上 **(8,131)**，比 bag 的 (8,124) 低 7px）。

## 本端口

1. `firered-data::ItemDb::shared()`（OnceLock 缓存，屏幕不再每帧重解析 375 条）；
   `ItemDb::get` 的兜底匹配扩到 `display` 字段（ROM 显示拼法也能查到）。
2. `PcMenu` 的 ITEM STORAGE 页（`page == 2`）按上表重画：窗口 (56,8) 的列表（行距 16、
   ▶ 在窗内 x1、名字在 x9、数量小字在 x166）、说明窗 (40,112)（文本 (40,115)、15px 行）、
   TM/HM 印招式名、图标 (8,131)；光标移动清掉引擎自己的提示行（原作行为）。
3. 保留引擎的"背包行 + PC 行"混合列表（原作的 DEPOSIT 是另一个子菜单流程），背包行加 `B ` 前缀，
   说明：这是本端口的功能扩展，不是原作布局。

## 自测截图（`ours-pc-*.png`）

debug server：`warp ViridianCity_PokemonCenter_1F 12,8` → 面对柜台 PC 按 A →
根菜单下移一格进 ITEM STORAGE → `give_item POTION×3 / TM01×1 / PARALYZE_HEAL×2`：

| 帧 | 光标 | 说明窗 |
|---|---|---|
| `ours-pc-1-items` | POTION | 引擎提示 "Welcome to the POKéMON PC!" |
| `ours-pc-2-second` | TM01 | **"FOCUS PUNCH"**（TM 印招式名）+ 光盘图标 |
| `ours-pc-3-third` | PARLYZ HEAL | 三行说明 + 喷雾图标 |

## 电池

- `cargo test` **752 全绿**（app 579 + data 173）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 原作的 DEPOSIT/TOSS/移动子菜单（`sSubwindowTemplates`）与"移动道具"模式没做，
      本端口仍是"背包行 A 存入 / PC 行 A 取出"的简化交互。
- [ ] 该页面没有 ROM 侧 oracle 帧。
- [ ] bag 列表行首是否也带图标（M481 记的）仍未核。
