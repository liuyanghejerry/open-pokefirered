# M848 — 场地技 fixture + 队伍页逐帧对照（真机把三处缺口照出来）

## 缺口

M847 的 notes 结尾挂着两条：

1. **场地技 fixture 没建** —— ROM 侧要看到 FLY / SURF / WATERFALL 这几行，队伍里就得
   有一只**会这些招**的宝可梦；oracle 的全部 savestate 都停在开局（一只 Lv6 的御三家，
   招式只有 SCRATCH/GROWL），所以那三行**从来没在真机上出现过**，M847 也就只能按源码
   对照、没法逐帧量。
2. **没有 mGBA 帧级对照**（M847 的三行只有单测 + 内容回归）。

这一轮把两件都做掉：先写 `tools/mgba/field_move_probe.lua`（fixture），再用
`scripts/field_move_compare.py` 把页面对到帧上。**对照本身立刻照出三个 M847 漏掉的
东西**（下面第三节），都已按原作补上。

## 一、ROM 侧 fixture：往 live party 里写招式

`tools/mgba/field_move_probe.lua`（新，setup 驱动，从不单独当场景跑）：

* 状态用 oracle 的 `mail_text.ss1`（研究所里、邮件的读取画面、队伍一只 Lv6）；
  五下 B 回到地面 —— 与 M846 的 drive 同一条路。
* **写招式**（这是这套 fixture 的核心）：`gPlayerParty`（EWRAM 静态
  `0x02024284`，`tools/mgba/heal_probe.lua` 当年就是往这里搬队伍的）槽 0。
  一个槽是 `struct Pokemon`（include/pokemon.h）：`struct BoxPokemon` 0x50 字节
  （personality@0、otId@4、checksum@0x1C）+ status/level/hp/maxHP 明文
  （0x50..0x64）。招式在 box 的 `secure` 联合里（槽 + 0x20 起 48 字节），游戏把它
  **加密**存着：每个 u32 与 `personality ^ otId` 异或（`EncryptBoxMon`/
  `DecryptBoxMon`，src/pokemon.c），checksum 是解密后 24 个 u16 的和
  （`CalculateBoxMonChecksum`）。
  48 字节是四个 12 字节子结构，顺序由 `personality % 24` 决定
  （`GetSubstruct`，src/pokemon.c:2863-2895；宏的 `case 0: &substructs[v1]` …
  所以 **type t 落在槽 v[t+1]**）：attacks（moves u16[4] + pp u8[4]）在 `v2`，
  growth（species/exp）在 `v1`。
  写进去的四个槽是 **SURF / FLY / WATERFALL / TACKLE**（57/19/127/33，pp 15/15/15/35），
  写完重算 checksum 再整体异或回去。
* **自检**：探针把解密后的四个槽全部打印出来。oracle 那只的 `personality % 24 == 17`，
  改写前 slot 2（type 1）读出来正是 `10/35 45/40`（SCRATCH/GROWL 与它们的 pp），
  slot 3（type 0）是 `species 4`（CHARMANDER）与 `exp 205` —— 与视觉 oracle 自己的
  fixture（docs/regression-m453：Lv6、22/22、RASH、OT 11291、exp 205）逐项吻合，
  写错子结构会立刻在日志里露馅。
* **徽章旗标**：save block 的 flags 数组（`gSaveBlock1Ptr + 0xEE0 + id/8`，
  `GetFlagAddr`，src/event_data.c:257-284：`SPECIAL_FLAGS_START = 0x4000` 之前都在
  存盘块里）写 `FLAG_BADGE03/05/07_GET`（0x822/0x824/0x826）。
* **页面自己就是验证**：写完直接 START → POKéMON → A，动作窗里多出
  SUMMARY / SURF / FLY / WATERFALL / **MAIL**（那只身上带着 oracle 的 ORANGE MAIL
  fixture，所以最后一行是 MAIL 不是 ITEM）/ CANCEL —— 行出现了，写入就成立。
* 驱动还一路走到三行的**说明条**、三行的**拒绝**，再走出研究所（`sWarpDestination`
  逐帧改写的老办法，M536/M846：门的垫子 (5..7,12) 改写为 Pallet Town group 3 /
  num 0 / (16,14)）到**允许 FLY 的城镇**里做交接那一拍。

## 二、`scripts/field_move_compare.py`：逐帧对照

ROM 侧跑探针抓 PNG（每拍 30~41 帧），端口侧跑
`cargo test -p firered-app --lib -- --ignored field_move_frame_dump`
（新，`/tmp/m848/port_*.rgba`，夹具与上面**同一个状态**：研究所、CHARMANDER Lv6
22/22、四个招式槽、ORANGE MAIL、三枚徽章），两侧的日志给同一批拍名，脚本逐拍：

* **相位对齐**：光标那格的图标在弹（7 帧一个姿势、8 帧另一个），所以每拍在 ±15 帧里
  找总差最小的相位（并且要求每个相位比较的帧数相同，否则偏移会靠"少比几帧"取胜）；
* **闸门**：对齐后**图标框以外**必须 0 像素差；
* **图标框**（(2,26)-(50,74)）单独报告、不设闸门 —— 见第四节；
* **交接那一拍**按亮度量：页面淡黑的帧数两侧各是多少。

跑法：`python3 scripts/field_move_compare.py [--state …] [--output /tmp/m848] [--no-rom]`。

## 三、对照照出来的三处缺口（都补了）

### 1. 场地技**说明条**（`ToggleFieldMoveDescriptionWindow`）

光标停在秘传技那一行时，ROM 在页面左边弹一条 144×24 的"帮助条"，印该招式在
`sFieldMoveDescriptionTable`（src/data/party_menu.h:648-661）里的那一句：

```
sFieldMoveDescriptionWindowTemplate = { bg 2, (0, 13), 18 x 3, palette 12 }   // :541-550
ToggleFieldMoveDescriptionWindow(action)                                     // :2620-2646
    action < CURSOR_OPTION_FIELD_MOVES → 收掉；否则 AddWindow + DrawHelpMessageWindow
    TilesById + AddTextPrinterParameterized4(…, 3, 6, …, sFontColorTable[5], …, sFieldMoveDescriptionTable[action - CURSOR_OPTION_FIELD_MOVES])
调用点：Task_HandleSelectionMenuInput 每次光标移动（:3070-3077）
```

十二句文案（strings.c）：FLASH"Light up darkness."、CUT"Cut a tree or grass."、
FLY"Fly to a known town."、STRENGTH"Move heavy boulders."、SURF"Travel on water."、
ROCK SMASH"Shatter a cracked rock."、WATERFALL"Climb a waterfall."、
TELEPORT"Return to a healing spot."、DIG"Escape from here."、
MILK DRINK / SOFT BOILED"Share HP."、SWEET SCENT"Lure wild POKéMON."。

端口：`firered-data::party_menu` 的 `FIELD_MOVE_DESCRIPTIONS` + `DESC_WINDOW`/`DESC_TEXT`，
`party_menu.rs` 的 `draw_field_move_desc`（条的两行深色/一行亮色/底色/阴影/两行深色
是照 ROM 的帧量的：y 104..127、x 0..143），`PartyScreen` 多一个
`field_move_desc`，动作窗的光标落在场地技那行时由 `battle.rs` 填进去。
**它的颜色**：条的正文用 `sFontColorTable[5]`（白字 + 深灰影），与端口原来的
`ROOT_INK`(99,99,99) + `MENU_INK_SHADOW` 正好对上。

### 2. 场地技那一行的**字是蓝的**

`DisplaySelectionWindow` 印每一行时挑字体色表：

```c
u8 fontColorsId = (sPartyMenuInternal->actions[i] >= CURSOR_OPTION_FIELD_MOVES) ? 4 : 3;   // :2558
sFontColorTable[3] = {WHITE, DARK_GRAY,  LIGHT_GRAY}   // 普通行
sFontColorTable[4] = {WHITE, BLUE,       LIGHT_BLUE}   // 场地技行（src/data/party_menu.h:114-122）
```

端口的动作窗一直把所有行印成灰的；现在按行判（`field_move_index(label).is_some()` →
`WINDOW_PALETTE[BLUE]`/`[LIGHT_BLUE]` = (49,82,206)/(165,198,247)），与 ROM 的帧
（量化后 (48,80,200)/(160,192,240)）逐像素一致。

### 3. 光标图标的**钟**：实机从来不弹，且节拍是 15 帧不是 12

* **钟没走**：`StartMenu::age` 只在 `MenuState::Root` 前进（`battle.rs:18968-18975`：
  非 Root 一律 `age = 0`），而队伍页用的是 `age` —— 所以**实机里那格的图标一直是静止
  的第一帧**。M448 的 `the_selected_icon_bounces` 是纯绘制测试（直接把 `age` 传进去），
  照不到这条。现在加 `party_age`（只在队伍页的四种状态里走，页面每次打开清零），
  队伍页的绘制都用它。
* **节拍是 7/8 而不是 6/6**：`SpriteCB_BouncePartyMonIcon` 读的是
  `UpdateMonIconFrame` 的返回值（`animCmdIndex` 自增后的值），而计数器在
  "读到 0 → 发姿势 → 记 6" 之后还要烧一帧跑到 0，循环末尾那条
  `ANIMCMD_JUMP` 又是**不换姿势的一帧** —— 于是实测（ROM 自己的帧：
  `34176/34183/34190/34198…` 的翻转）是 **7 帧一个姿势、8 帧另一个，周期 15**。
  M448 当年按 `sMonIconAnim_Fast` 的两个 6 帧记成 12，本轮按真机改成 15
  （`BOUNCE_CYCLE = 15` / `BOUNCE_HOLD = 7`），`the_selected_icon_bounces` 也跟着改成
  量 15 帧周期与"第 7 帧才翻面"。

### 4. FLY 交接那一拍：先淡黑再上飞行图

原作 `CursorCB_FieldMove` 的 FLY 支：`exitCallback = CB2_OpenFlyMap` +
`Task_ClosePartyMenu`（:3969-3972）→ `Task_ClosePartyMenu` 就是
`BeginNormalPaletteFade(PALETTES_ALL, -2, 0, 16, RGB_BLACK)`（:1088-1092），
落地才 `CB2_OpenFlyMap`（`Task_FlyMap` 第一件事又是 `BeginNormalPaletteFade(
PALETTES_ALL, 0, 16, 0, RGB_BLACK)` 从黑里淡入，src/region_map.c:3879-3905）。
端口原来在那行按下 A 就**直接换页**；现在按原作：先收起动作窗、用
`begin_exit_fade`（与"B 退页"同一条 fade）淡到黑，落地才
`open_fly_map_from_party`，飞行图自己也从黑里淡入（`fade = begin(16, 0)`）。

## 四、对照结果

| 拍 | 帧数 | 相位 | 图标框外差 | 图标框内（报告） |
|---|---|---|---|---|
| page / menu / cursor_surf / surf_refusal / cleared | 各 29 | 0 | **0** | 1517–7256 |
| cursor_fly / fly_refusal / cursor_waterfall / waterfall_refusal | 各 29 | 0 | **0** | 1551–7278 |
| town_page / town_cursor_fly / fly_back | 各 29 | 0 | **0** | 3767–4290 |
| fly_handover（淡黑） | — | — | ROM 第 9 帧到黑 / 端口第 7 帧（容差 ±2） | — |
| fly_map | — | — | **不设闸门**：端口的飞行页是自己的示意 TOWN MAP | — |

也就是：**三行的行序、光标、说明条、三句拒绝、城镇里那页、以及 B 从飞行图退回的队伍页，
每一帧都与真 ROM 逐像素相同**（图标框除外）。

## 五、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1265 passed / 0 failed / 8 ignored**（M847 后 +1 新用例、+1 个 ignored 的 dump） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m848` | verdict: pass |
| `python3 scripts/field_move_compare.py` | 每题对齐后**图标框外 0 像素**（见上表） |
| `python3 scripts/verify_field_moves_table.py [--calibrate]` | `0 diffs` / 注错 2/2（M847 的源码级对照，本轮未动） |
| `python3 scripts/content_regression.py` | **37/37** |
| `python3 scripts/level_up_compare.py` | pass |
| `python3 scripts/dex_registration_compare.py` | pass |
| `python3 scripts/playthrough_frlg.py` | **13/13**（422.4s，467 场战斗 / 6 次白屏） |

## 六、还欠的（都是"量到但没动"的）

* **图标姿势那一小片像素没定论**：图标框内每拍累计 1517–7278 像素（七/八拍对齐后
  仍是 7–29 像素一帧），差在 Charmander 图标靠近 (17,47) 的一小片：ROM 那里是框的
  底色，端口是身体的橙色。位置与姿势相位已经对上（两边的条带序列一致），所以要么是
  两帧素材本身在这只身上差这一点，要么是那个姿势在 32×32 格里的 1 像素落点 ——
  没有继续钉下去，留给 M448 那条图标动画的题（本轮只把"钟不走"与 7/8 节拍改正）。
* **淡黑的相位差 2 帧**：ROM 的 `UpdateNormalPaletteFade`（src/palette.c:393-470）在
  `BeginNormalPaletteFade` 里先跑一次 update（那一帧 y=0 不暗），之后再在 OBJ 半拍
  上每两帧走 `deltaY = 4`，到顶后还要 `softwareFadeFinishing` 一帧；端口的共享
  `PaletteFade`（M642 的模型）第一步早一帧、收尾少一帧 —— 于是 ROM 第 9 帧全黑、
  端口第 7 帧。改动它会影响**所有**菜单淡变（bag/party/option…许多已钉住的用例），
  所以本轮只量、只记录（脚本里容差 ±2 并打印两条曲线）。
* **`FLDEFF_USE_SURF` 的画面**（冲浪精灵 / 水花 blob / 那一拍的投掷与放宠）仍未建；
  本轮量到的是"页面的入口"这一侧，交接之后的效果仍是 M847 的替身。
* **端口的飞行页**：示意图（色块 + 落点列表 + 自己的 "A:FLY B:back" 提示），不是原作的
  `REGIONMAP_TYPE_FLY` 图形页 —— 所以 `fly_map` 那一拍只报告不设闸门。
* 探针里 `sWarpDestination = 0x02031DBC`、`gPlayerParty = 0x02024284` 这些地址仍是
  硬编码（与 M536/M846 同一批），ROM 一换代就得重对。
