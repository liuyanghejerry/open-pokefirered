# M438 — 换人屏（一）：宝可梦列表屏的资产与布局

双打的换人（`bench_picking`）仍是黑底文字；原作里那是**战斗中的宝可梦列表屏**
（`src/party_menu.c`，party_menu 美术）。本轮把它拆成两半，先做**资产 + 布局 + 屏幕
渲染**，下一轮接进双打换人与单打 `SwitchMenu`。

## 做了什么

- **资产抽取**（`convert.py::extract_party_menu` → `assets/party_menu/`，已接进主流程）：
  - `bg_tiles.bin`：`graphics/party_menu/bg.png` 的 62(+2 pad) 张 8x8 4bpp 图块（存的是
    块内 4bit 索引；可见色 = `pal[bank * 16 + nibble]`，bank 由该层自己的 tilemap 条目给）；
  - `bg_pal.bin`：同一张 PNG 里的 176 色（11 个 bank）调色板 —— 原作
    `LoadCompressedPalette(gPartyMenuBg_Pal, 0, 11 * 32)` 就是这 11 个 bank；
  - `bg_map.bin`：32x32 的 u16 tilemap（`bg.bin`，实际只用到左上 30x20）；
  - `slot_main/main_no_hp(10x7)`、`slot_wide/wide_no_hp/wide_empty(18x3)`：五种槽位
    tilemap（u8，索引同一套图块）。
- **数据层**（`firered-data/src/party_menu.rs`）：资产访问器 + 屏幕布局表，
  全部照 `src/data/party_menu.h` 抄：
  - `WINDOWS`（`sSinglePartyMenuWindowTemplate`）：左列大框 (1,3,10,7)、右列五行
    (12,1…13,18x3)、底部消息窗 (1,15,28,4)；
  - `INFO_LEFT/INFO_RIGHT`（`sPartyBoxInfoRects`）：昵称/等级/性别/HP/最大HP/48px 血条；
  - `SPRITE_COORDS`（`sPartyMenuSpriteCoords[SINGLE]`）：每槽的图标/持有物/状态/球位置；
  - 调色板：默认盒用 **bank 3**（`PartyPaletteBufferCopy` 把它复制进各盒窗口调色板），
    血条填充色 `pal[57]/[58]`（绿）`pal[73]/[74]`（黄）`pal[89]/[90]`（红），
    空条 `pal[61]/[50]`；盒内文字 = bank3 槽 3 白字 + 槽 2 灰影
    （`sFontColorTable[0]` 的 LIGHT_GRAY=3 / DARK_GRAY=2）。
- **渲染**（`firered-app/src/party_menu.rs`）：背景（tilemap+图块+bank）、六个盒
  （空槽 blit `slot_wide_empty`）、每盒的图标/昵称/等级/HP 数字/48px 血条；
  图标是**精灵层**（最后画，压在窗口之上），窗口内的文字/血条**裁剪到窗口矩形**
  （原作窗口会裁）；图标坐标是**中心**（`sCenterToCornerVecTable` 32x32 → 左上 = 中心−16）。
  HP 数字照原作的两次打印：`"{hp:>3}/"` 打在 HP 字段、`"/{max:>3}"` 打在最大 HP 字段。

## 验证

- `firered-data` 三条：资产尺寸/索引范围（map 最大 tile 61、槽位 tilemap 长度与索引）、
  调色板取色（白字/灰影/三档血条色/空条色）、布局与模板一致（窗口原点、info 矩形、精灵坐标）；
- `firered-app` 两条：`the_screen_draws_the_background_and_the_boxes`（背景首格取色、
  左框与首行的框色像素计数、空槽不画框）、`the_boxes_carry_their_mons`（两处图标、
  昵称/等级墨色、血条填充与空条取色、第二只 1/4 血走红色档）；
- `#[ignore]` 的 `capture_party_screen` 渲染成 `screens/party_screen.png`（已肉眼核对：
  左框当前宝可梦 + 右侧五行列表 + 底部文案，图标在名字左侧、血条与数字就位）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 703 全绿（app 545 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 屏幕**还没接进任何流程**：双打 `bench_picking` 与单打 `SwitchMenu` 仍画黑底文字
  （下一刀就是接这两处，并把"当前选中槽"的调色板动画/光标做出来）；
- 未做：性别符号、状态徽章、持有物图标、球标记（`pokeball.png`/`hold_icons.png` 还没抽）、
  CANCEL 按钮窗、选中槽的 `AnimatePartySlot`（原作是靠盒子调色板动画示意光标）；
- 左框的图标按硬件规则以坐标为中心（span 0..32，会压到框左边 8px）——原作此处未对帧
  验证过（没有 party 屏的双打 savestate），记档待核。

## 下一刀

把 `party_menu::draw` 接进双打的换人选择（`bench_picking` 时整屏替换 + 光标在活着的
槽间走 + A 确认/B 取消），随后接单打 `BattlePhase::SwitchMenu`；两处都要换成
PARTY_LAYOUT_SINGLE 的六格列表。
