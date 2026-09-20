# M847 — 队伍页最后三行：FLY / SURF / WATERFALL（十二行齐了）

## 缺口

M809 / M811 / M812 把队伍页的动作窗接了九行（CUT / ROCK SMASH / STRENGTH /
FLASH / TELEPORT / DIG / SWEET SCENT / SOFT BOILED / MILK DRINK），
`field_move_from_party` 的兜底还写着：

```rust
            _ => return None, // still to build: the row does nothing
```

**FLY / SURF / WATERFALL 三行按下 A 仍然什么也不发生**——三份 notes（M811、
M812、M814）的"还欠的"里都记着这一条。这一轮把它们按原作补上，十二行全齐。

## ROM 的做法

### 一、这是同一张队伍页的**一种动作集**，不是另开一页

页面本身只有一种入口（START → POKéMON）：

```
CB2_PartyMenuFromStartMenu                                   src/party_menu.c:5426-5432
  InitPartyMenu(PARTY_MENU_TYPE_FIELD, PARTY_LAYOUT_SINGLE,
                PARTY_ACTION_CHOOSE_MON, FALSE, PARTY_MSG_CHOOSE_MON, …)
```

`GetPartyMenuActionsType`（:2990-3005）对 `PARTY_MENU_TYPE_FIELD` 的非蛋成员返回
`ACTIONS_NONE` → `SetPartyMonFieldSelectionActions`（:2963-2988）现排动作窗：

```
SUMMARY + 每个招式槽里第一个命中 sFieldMoves 的那一行（下标 + CURSOR_OPTION_FIELD_MOVES）
        + SWITCH（队伍第二只不是空位时）+ MAIL / ITEM + CANCEL
```

**所以"哪些宝可梦能用"这条规则就是"它会不会那一招"**：会，那一行才在它的动作窗里。
FRLG 的队伍页**没有**为场地技做任何"合格/不合格"的高亮或置灰（`LoadPartyBoxPalette`
只看受伤/选中/上阵状态），也没有"用这只吗？"这种专属提示——那条提示是 SOFTBOILED /
MILK DRINK 的**第二步**（`ChooseMonForSoftboiled` 把同一页转成
`PARTY_MSG_USE_ON_WHICH_MON`，M812 已做）。

`sFieldMoves`（src/data/party_menu.h:1156）与 `FIELD_MOVE_*`
（include/constants/party_menu.h:38-49）都是十二个、同一个顺序。

### 二、`CursorCB_FieldMove` 的三道关（顺序不能换，:3905-3990）

1. `fieldMove = actions[cursor] - CURSOR_OPTION_FIELD_MOVES`；`PlaySE(SE_SELECT)`；
   表里那格 `fieldMoveFunc == NULL` 就直接 `return`（什么也不做）。
2. **两扇窗先收掉**：`PartyMenuRemoveWindow(&windowId[0])`（动作窗）+
   `[1]`（消息窗）——所以拒绝的样子是"页面 + 页面自己那条句子"，动作窗已经没了。
3. 徽章门：`fieldMove <= FIELD_MOVE_WATERFALL` 的七个是秘传技，要
   `FlagGet(FLAG_BADGE01_GET + fieldMove)`；没有就印 `gText_CantUseUntilNewBadge`
   （`Task_ReturnToChooseMonAfterText`，读完自动回页面）。
   徽章对位：FLASH→1、CUT→2、FLY→3、STRENGTH→4、SURF→5、ROCK SMASH→6、WATERFALL→7。
4. 该招式的 `sFieldMoveCursorCallbacks[fieldMove].fieldMoveFunc()`（:1168-1182）：
   * **成** → SOFTBOILED/MILK DRINK 走 `ChooseMonForSoftboiled`；TELEPORT/DIG 开问句；
     **FLY → `gPartyMenu.exitCallback = CB2_OpenFlyMap` 后关页**；其余 →
     `exitCallback = CB2_ReturnToField` 后关页，当场跑场地效果。
   * **不成** → SURF 走 `DisplayCantUseSurfMessage`、FLASH 走
     `DisplayCantUseFlashMessage`、其余印表里那格 `msgId`；然后
     `Task_CancelAfterAorBPress`（:3985-3989）——**A 或 B** 才 `CursorCB_Cancel1`
     →`Task_DisplayChooseMonMessageAndReturnToCursor`，页面带着
     `PARTY_MSG_CHOOSE_MON` 回到光标处理。

十二行的表（`sFieldMoveCursorCallbacks`）：

| 下标 | 招式 | `SetUpFieldMove_*` | 拒绝语 |
|---|---|---|---|
| 0 | FLASH | Flash | `PARTY_MSG_ALREADY_IN_USE`(12) / `PARTY_MSG_CANT_USE_HERE`(13) |
| 1 | CUT | Cut | `PARTY_MSG_NOTHING_TO_CUT`(7) |
| 2 | **FLY** | Fly | `PARTY_MSG_CANT_USE_HERE`(13) |
| 3 | STRENGTH | Strength | `PARTY_MSG_CANT_USE_HERE`(13) |
| 4 | **SURF** | Surf | 四档（见下，8/9/10/11） |
| 5 | ROCK_SMASH | RockSmash | `PARTY_MSG_CANT_USE_HERE`(13) |
| 6 | **WATERFALL** | Waterfall | `PARTY_MSG_CANT_USE_HERE`(13) |
| 7 | TELEPORT | Teleport | `PARTY_MSG_CANT_USE_HERE`(13) |
| 8 | DIG | Dig | `PARTY_MSG_CANT_USE_HERE`(13) |
| 9 | MILK_DRINK | SoftBoiled | `PARTY_MSG_NOT_ENOUGH_HP`(16) |
| 10 | SOFT_BOILED | SoftBoiled | `PARTY_MSG_NOT_ENOUGH_HP`(16) |
| 11 | SWEET_SCENT | SweetScent | `PARTY_MSG_CANT_USE_HERE`(13) |

### 三、三行各自的门与交接

| 招式 | 门 | 成了怎么做 |
|---|---|---|
| FLY | `SetUpFieldMove_Fly`（:4099-4107）= `Overworld_MapTypeAllowsTeleportAndFly`（ROUTE / TOWN / OCEAN_ROUTE / CITY 四种，src/overworld.c:1240-1249）——**只看地图类型** | `exitCallback = CB2_OpenFlyMap`（:3969-3972）→ `InitRegionMap(REGIONMAP_TYPE_FLY)`（src/region_map.c:3873-3875）。光标起手落在玩家自己那一格（`CreateMapCursor` → `GetPlayerPositionOnRegionMap`，:2689-2699）；A 选一个已访地区域 → `SetFlyWarpDestination`（:4018-4036）→ `ReturnToFieldFromFlyMapSelect` → `FieldCallback_UseFly` 的飞鸟一拍 → 换图。**B 回队伍页**：`CB2_ReturnToPartyMenuFromFlyMap`（:4109-4112）重开 `InitPartyMenu(…, keepCursorPos = TRUE, PARTY_MSG_CHOOSE_MON, …)` |
| SURF | `SetUpFieldMove_Surf`（:4061-4076）= 眼前不是 `MB_FAST_WATER` **且** `PartyHasMonWithSurf()` **且** `IsPlayerFacingSurfableFishableWater()` | `FieldCallback_Surf`（:4056-4059）→ `FieldEffectStart(FLDEFF_USE_SURF)`（`FldEff_UseSurf`，src/field_effect.c:2982-3068）：玩家换冲浪精灵、跳到眼前那格水、水花 blob 起来，音乐交 `MUS_SURF` |
| WATERFALL | `SetUpFieldMove_Waterfall`（:4118-4129）= 眼前是 `MB_WATERFALL` **且** `IsPlayerSurfingNorth()`（冲浪中、朝向正北） | `FieldCallback_Waterfall`（:4111-4115）→ `FLDEFF_USE_WATERFALL`（`Task_UseWaterfall`，src/field_effect.c:1636-1682）：先是"放出宝可梦"那一拍，接着**一格一格**往北走（`GetWalkSlowerMovementAction(DIR_NORTH)`），直到脚下那格不再是瀑布 |

两处只有原作才有的细节：

* `PartyHasMonWithSurf`（src/field_player_avatar.c:1184-1198）在**玩家已经在水上时返回
  FALSE** —— 所以冲浪中再用 SURF，门一定不成，落到 `DisplayCantUseSurfMessage` 的
  第一档。
* `DisplayCantUseSurfMessage`（:4079-4096）四档顺序：**already SURFING**（9）→
  **current too fast**（`MB_FAST_WATER` 在前，10）→ **`Let's enjoy cycling!`**
  （当前图是 Route17/18——`MAP_GROUP(MAP_ROUTE17)` 与两个编号，两张图同组，所以就是
  这两张，11）→ **`No SURFING here!`**（8）。文案在 src/strings.c:316 / :317 / :328 / :333。

## 落地

- **文案**（`crates/firered-data/src/party_menu.rs`）：`CANT_SURF_HERE` /
  `ALREADY_SURFING` / `CURRENT_TOO_FAST` / `ENJOY_CYCLING` 四条，注释里带
  strings.c 的行号；`MUS_SURF`（=305，include/constants/songs.h:313）进
  `firered-data::sfx`（资产早就有 `assets/bgm/mus_surf.wav`）。
- **玩家的冲浪状态**（`game.rs`）：新增 `surfing` 字段，就是
  `PLAYER_AVATAR_FLAG_SURFING`。原作在 `FldEff_UseSurf` 里抬、在
  `CreateStopSurfingTask`（src/field_player_avatar.c:1573-1590）踩上岸时落；端口的
  入水方式本来就是"走进去"（M370），所以它跟着**落脚的那格**走：`on_arrive` 里
  `update_surfing`，换图时按 `GetAdjustedInitialTransitionFlags`
  （src/overworld.c:877-898，读的正是玩家脚下那格）重算，两张海流地板
  （`SeafoamIslands_B3F/B4F`）按 `MetatileBehavior_IsSurfableInSeafoamIslands`
  算"步行"。它同时把音乐带上：入水 `Overworld_ClearSavedMusic` +
  `Overworld_ChangeMusicTo(MUS_SURF)`，上岸 `Overworld_ChangeMusicToDefault`
  （`play_special_map_music` 的 `GetCurrLocationDefaultMusic` 那一档也补了，
  src/overworld.c:1041-1042），`music_can_override` 现在同时认 `MUS_CYCLING`
  与 `MUS_SURF`（:1193-1200）。
- **三行**（`game.rs::field_move_from_party`）：
  - `"FLY"`：地图类型门 → `StartMenu::open_fly_map_from_party`（`battle.rs`）——
    端口的飞行页就是它自己的 TOWN MAP 页（同一份菜单句柄换个 state），光标按
    `CreateMapCursor` 的规矩**落在玩家所在的分区上**；`fly_map_from_party` 记着
    "这一页是队伍页叫出来的"，于是 B 回队伍页（`MenuState::Party`、光标不动、
    句子回到 `Choose a POKéMON.`），A 仍是原来那条 `MenuAction::FlyTo` 的换图。
  - `"SURF"`：`party_has_mon_with_surf`（冲浪中为假）+ `facing_surfable_fishable_water`
    （`IsPlayerFacingSurfableFishableWater`：脚下 elevation 3、眼前是水、两边
    elevation 不一致）→ 不成按 `cant_use_surf_message` 的四档印；成 `surf_from_party`。
  - `"WATERFALL"`：`MB_WATERFALL` 在前 + `surfing_north` → `climb_waterfall`。
- **拒绝的形状**：`StartMenu::show_party_refusal` —— 收到拒绝就把 state 拉回
  `Party`、句子进页面自己的条、`party_msg_ack` 抬起；`MenuState::Party` 里这一位
  在时只认 A / B（两句都收走那句话，页面回到光标处理）。这就是
  `CursorCB_FieldMove` 收窗 + `Task_CancelAfterAorBPress` 的形状（动作窗在拒绝期间
  **不在**了——M809 那条老用例原来按"窗还在"写，本轮改过来）。
- **A 键那条瀑布路**（`GetInteractedWaterScript`，src/field_control_avatar.c:606-613）
  也按原作的闸重排：`FLAG_BADGE07_GET` + `IsPlayerSurfingNorth` + 队里会 WATERFALL
  才爬，其余印 `EventScript_CantUseWaterfall` 自己的那句
  （`Text_WallOfWaterCrashingDown`，"A wall of water is crashing down with a mighty
  roar."，从语料 `text_lines` 取；端口原来那句是自造的省略版）。

### 明确没做的（stub）

- **`FLDEFF_USE_SURF` 本身没建**：端口没有冲浪精灵（`OBJ_EVENT_GFX_RED_SURF`）、
  没有水花精灵（`FLDEFF_SURF_BLOB`）、没有这一拍里的"放出宝可梦"演出
  （`Task_ShowMon_Outdoors` 只在 CUT/ROCK SMASH/STRENGTH 那条路上接了），也没有
  `SetHelpContext(HELPCONTEXT_SURFING)`。`surf_from_party` 的替身是：把玩家放到
  **眼前那格水**上（`UseSurfEffect_1` 算出来、`_4` 跳过去的就是这格）+ 抬起冲浪旗标
  + 交歌——也就是端口本来就有的入水方式，注释里写明了。
- **`FLDEFF_USE_WATERFALL` 仍是 M303 的替身**：原作一格一格走（`MOVE_SPEED_SLOWER`），
  端口一次把人放到柱子顶（`climb_waterfall`），并印一句自造的
  "Crashing down the wall of water..."（原作这一拍没有文字，只有画面）。
- **飞行图是端口的示意图**（`MenuState::TownMap`：色块 + 落点列表），不是原作的
  `REGIONMAP_TYPE_FLY` 图形页：没有 `MAPSECTYPE_VISITED` 的"去没去过"门、没有
  顶栏的 `{D-PAD}Move` / `{A}OK` 文案、也没有 `FLDEFF_FLY_OUT` / `FLY_IN` 的飞鸟。
  `MenuAction::FlyTo` 那句 "{mon} flew to X!" 是端口早先为 TOWN MAP 道具加的自造
  提示（本轮沿用，没有再添新的）。

## 测试

- `game.rs::the_party_page_flies_surfs_and_climbs`（新，一条走完三行）：
  - SURF：朝内陆 → `No SURFING here!`，且**动作窗收掉了**（state 回到 `Party`）、
    A 收走句子；双子岛 B4F 对着 `MB_FAST_WATER` → `The current is much too fast!`；
    17 号路 → `Let's enjoy cycling!`；走进海里 → `You're already SURFING.`；
    在岸上朝着海按 SURF → 页面关掉、人到了 (7,17)、`surfing` 抬起、
    `current_bgm() == MUS_SURF`、`party_has_mon_with_surf()` 转假；再往北走一格 →
    旗标落、歌回到地图自己的、`party_has_mon_with_surf()` 又是真。
  - FLY：月亮山洞（`MAP_TYPE_UNDERGROUND`）→ `Can't use that here.`；华蓝市 → 页面
    换成飞行图、光标在 `CERULEAN_CITY` 那一格；B 回队伍页（光标还在 0 号、
    句子空了）；再选一次 → 走到 PEWTER CITY 的落点、A 之后真的落在
    PewterCity (17,26)。
  - WATERFALL：站在地上（没冲浪）→ `Can't use that here.`；抬起 `surfing` + 第七枚
    徽章 + 会 WATERFALL → 页面关掉、人到了柱子顶 (17,13)。
- `game.rs::waterfall_climbs_with_move`（改写）：按原作的梯子逐级量——步行、有冲浪
  没徽章、有徽章没人会招，三种都印 `Text_WallOfWaterCrashingDown`，全齐才爬。
- `game.rs::the_party_page_uses_the_roms_field_moves`（改）：拒绝之后先断言"页面留在
  原地、动作窗不在"，A 收走句子再重开动作窗。
- 内容回归新增两条：`party-menu-surf-carries-the-player-onto-the-water`（真按键
  START → POKéMON → SURF：上了水、再选被留、走回岸上）、
  `party-menu-fly-opens-the-map`（洞窟里拒绝；城里交给飞行图、B 回队伍页、A 真的
  换图到别的城镇）。
- `scripts/verify_field_moves_table.py`（新）：**ROM 侧真源对照**（不开模拟器）——
  重新解析 `src/data/party_menu.h` 的 `sFieldMoves` / `sFieldMoveCursorCallbacks`、
  `include/constants/party_menu.h` 的 `FIELD_MOVE_*` / `PARTY_MSG_*` 编号、
  `src/party_menu.c` 的徽章门与 `CursorCB_FieldMove`、`src/strings.c` 的九条
  `gText_*`，逐行对端口的 `firered-data/party_menu.rs`（十二行的顺序、每条文案的
  字符）与 `game.rs` 里各行的 arm（那一行必须印表里点名的那句）；`--calibrate`
  故意改坏 ROM 的一条文案与端口的一条 arm，要求两条都报出来。
  运行：`0 diffs`、`--calibrate` 两个注错都抓到。

  九条文案的两种**写法**差异在这里被规范化（不是差异）：端口把 charmap 的 `‥`
  写成 `\u{2025}`，把 `{PAUSE_UNTIL_PRESS}` 换成"等一次按键"的行为。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1264 passed / 0 failed / 7 ignored**（+1 新用例，两处旧用例按原作形状改写） |
| `cargo test -p firered-data --lib` | **310 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m847` | verdict: pass |
| `python3 scripts/content_regression.py` | **37/37**（新增两条） |
| `python3 scripts/level_up_compare.py` | pass（flash 与两页 box 都 0 px） |
| `python3 scripts/dex_registration_compare.py` | pass（page frames 39 compared / 0 differ） |
| `python3 scripts/playthrough_frlg.py` | **13/13**（504.9s，467 场战斗 / 6 次白屏） |
| `python3 scripts/verify_field_moves_table.py [--calibrate]` | `0 diffs` / 注错 2/2 |

## 还欠的

- **真机对齐**：这一轮的三行**没有**做 mGBA 帧级对照。理由：ROM 侧要看到这三行，
  队伍里就得有一只**会秘术技**的宝可梦，而 oracle 的全部 savestate 都停在开局的
  研究所/首战（队伍只有 Lv5/6 的御三家），要么驱动几十小时拿到 HM，要么往
  `gPlayerParty`（0x02024284）里按 `GetSubstruct` 的 24 种顺序表解密/重写
  attacks 子结构并补 checksum——这是下一轮值得单独做的一个"场地技 fixture"
  （`tools/mgba/heal_probe.lua` 挪队伍的写法是它的地基）。页面本身的像素对照
  已经有过（visual_oracle 的 `field_party` / `field_party_menu` 两景：0 像素差），
  所以缺的只是"多一行 + 那句话"的那两帧。
- `field_move_from_party` 里 `mon`（`gFieldEffectArguments[0]`）在 SURF / WATERFALL
  这两条上仍然没人读——原作把它们交给 `FLDEFF_FIELD_MOVE_SHOW_MON_INIT`
  （`task->data[15] | 0x80000000`），端口那两拍没建。
- 队伍页上 SOFTBOILED 之外仍没有"选人"式的秘术技（原作的 FLY 是先选城市，端口的
  飞行图是另一次选择；两处都不用 `party_page` 的第二段）。
- 顺带记一笔**不是本轮**的：`GetPartyBoxPaletteFlags`（src/party_menu.c:1040-1058）
  里 `PARTY_ACTION_SOFTBOILED` 会给**用者**的框换一套 `PARTY_PAL_TO_SOFTBOIL`
  调色板，`PARTY_ACTION_SWITCH/SWITCHING` 也有各自的两套；端口的 `BoxState`
  只认 普通/空/倒下/上阵/选中 五种（`firered-data::party_menu`），这三个动作态
  的框色还没做。M847 把拒绝之后的**动作窗**形状改对了，但框色这一层依旧。
