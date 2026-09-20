# M849 — `FLDEFF_USE_SURF` 的画面（冲浪精灵 / 水花 / 放宠 / 上水那一下）

## 缺口

M848 的"还欠的"第三条：**`FLDEFF_USE_SURF` 的画面没建**——M847 的 `surf_from_party` 只是把玩家
瞬移到眼前那格水、抬旗标、交歌（注释里写明是替身）；ROM 那边是一整条五步的场地效果
（投掷 → 放宠 → 换冲浪精灵 → 跳上水面 → 水花骑浪）。这一轮把它按原作量出来再做。

## 一、ROM 的形状（本次照抄的对象）

`FldEff_UseSurf`（src/field_effect.c:2982-2992）先做两件事：`Overworld_ClearSavedMusic` +
`overworld_MusicCanOverrideMapMusic(MUS_SURF)` → `Overworld_ChangeMusicTo(MUS_SURF)`
（端口 M847 已经做了），然后 `Task_FldEffUseSurf` 按 `sUseSurfEffectFuncs` 一帧一步：

| 步 | 做什么 | 关键细节 |
|---|---|---|
| `UseSurfEffect_1` | `LockPlayerFieldControls` + `FreezeObjectEvents` + `preventStep`，`SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_SURFING)`，`PlayerGetDestCoords` + `MoveCoords(朝向)` 记下**眼前那格** | 这格就是水花的落点、跳的落点 |
| `UseSurfEffect_2` | 等移动停 → `StartPlayerAvatarSummonMonForFieldMoveAnim` + `MOVEMENT_ACTION_START_ANIM_IN_DIRECTION` | **24 帧投掷姿势**（`sAnim_FieldMove` 4+4+4+4+8，M814 那套图） |
| `UseSurfEffect_3` | 等姿势结束 → `gFieldEffectArguments[0] = task->data[15] \| 0x80000000` → `FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT)` | 端口既有的"放出宝可梦"那一拍（`Task_ShowMon_*`，M814/M815）。**原作这里不再演投掷**（`Task_ShowMon_Outdoors` 直接开窗），是端口 M814 的模型给这一拍留了 24 帧的投掷重演 —— 量下来它的位置正好落在原作 `UseSurfEffect_2` 那 24 帧的投掷上（端口 +54 起图 0，原作 +53），所以画面对得上（见第二节末） |
| `UseSurfEffect_4` | 等放宠那一拍**从活动表消失** → `ObjectEventSetGraphicsId(GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_GFX_RIDE))`（换成冲浪精灵）→ `MOVEMENT_ACTION_JUMP_SPECIAL_*` → `FLDEFF_SURF_BLOB` 落在 `task->data[1..3]` 那格 | 跳用 `InitJumpSpecial`：`JUMP_DISTANCE_NORMAL`（一格、16 帧）+ **`JUMP_TYPE_HIGH` 弧线**，而且第一帧就用 `ANIM_GET_ON_OFF_POKEMON_*`（上/下水的姿势） |
| `UseSurfEffect_5` | 等跳停 → `preventStep = FALSE`、清 `PLAYER_AVATAR_FLAG_CONTROLLABLE`、`GetFaceDirectionMovementAction`、`SetSurfBlob_BobState(..., BOB_PLAYER_AND_MON)`、解冻、解锁、`SetHelpContext(HELPCONTEXT_SURFING)` | 之后就是正常骑浪 |

**水花**（`FLDEFF_SURF_BLOB` = `FldEff_SurfBlob`，src/field_effect_helpers.c:944-1060）：
`gFieldEffectObjectTemplate_SurfBlob` 是 32×32 的精灵，六张图（`gObjectEventPic_SurfBlob`）；
`SetSpritePosToOffsetMapCoords(&x, &y, 8, 8)` 把它的中心放在那格水 + (8,8)；动画按玩家的
**移动方向**挑（南 0/1、北 2/3、西 4/5、东 = 西翻转，`sSurfBlobAnim_*` 每张 **48 帧**）；
`SynchroniseSurfPosition` 每帧把它钉回玩家的格子，并数四邻里 elevation 3 的个数进
`data[5]`（= 波浪的间隔索引）；`CreateBobbingEffect` 里"水花自己永远不 bob"
（`sBobDirection` 从 0 开始、取负还是 0——原作自己的 quirk），但**玩家**的 `y2` 跟着水花的
`y2`，并且水花动画的 `animCmdIndex != 0` 时 **+1**。

**冲浪精灵**（`gObjectEventGraphicsInfo_RedSurf`）：画它的图表是 `sPicTable_RedSurf`
（src/data/object_events/object_event_pic_tables.h:71-84），十二项全部落在
**`red_surf_run.png`**（224×32 = 14 张 16×32）的图 0/1/2 上；`sAnimTable_RedGreenSurf`
里骑浪按朝向用图 0/1/2（东 = 2 翻转），上/下水那一下用 9/10/11（东 = 11 翻转）——
而这两组在表里指向**同三张图**，所以 `MOVEMENT_ACTION_JUMP_SPECIAL_*` 那一跳用的就是
骑浪图，端口不需要另备一套。旁边那份 `red_surf.png` 的 `gObjectEventPic_RedSurf`
在源码里**没有任何引用**（本轮一开始照它的名字抽了错素材，见第三节）。

**交接前那一拍**（队伍页）：`FieldCallback_Surf` 之前还有
`FieldCallback_PrepareFadeInFromMenu`（src/party_menu.c:4003-4013）：
`FadeInFromBlack()`（`BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`，16 帧）
→ `Task_FieldMoveWaitForFade` 等它落地 → 才 `gPostMenuFieldCallback()` 起效果。
也就是：页面淡黑（8 帧）→ 场地回来、从黑里淡入（16 帧）→ 才轮到投掷。

## 二、量出来的时间线（真机，`tools/mgba/field_move_probe.lua` 的 surf 段）

探针从 Pallet Town 岸边（`(7,16)` 正对 `(7,17)` 的水，用 M848 的 stamp_warp 走进研究所
门垫的那套办法到岸上）、队伍页光标停在 SURF 行、按 A（**一帧**的 A，然后连着拍 244 帧）：

| 事件 | 绝对帧 | 距按键 |
|---|---|---|
| 按键 | 37011 | 0 |
| 全黑（`Task_ClosePartyMenu` 的淡出） | 37020 | +9 |
| 场地回来、开始从黑淡入（`FadeInFromBlack`） | 37041 | +30 |
| 放宠窗口开始擦开（`ShowMonEffect_*`） | 37102 | +91 |
| 窗口收起、换成冲浪精灵 + 跳 + 水花 | ~37167 | +156 |
| 骑在水上（水花在，玩家在格上） | ~37188 | +177 |

端口的同一条链（自己 dump 出来量的）：按键 478 → 全黑 487（+9）→ 淡入 492（+14）→
**窗口 568（+90）** → 窗口收 634（+156）→ 骑浪 ~665。**放宠那一拍的位置两侧差 1 帧**
（+90 / +91 ✓），尾段也对得上——差的只是"页面淡出到场地淡入之间"：ROM 那段黑屏多停
~16 帧（场地装载/等待），端口只有它自己的淡入 16 帧。

投掷那一拍的落点（按图逐帧搜画面）：原作站着等到 +52、**+53 起**演 `sAnim_FieldMove`
的图 0（图 1 在 +57）；端口 +53 之前都站着、**+54 起**同样的图 0（图 1 在 +58）—— 画出来的
是**放宠那一拍自己那 24 帧**（M814 的模型，`UseSurfEffect_2` 那 24 帧端口不画），位置落在
原作的投掷上，两侧差 1-3 帧。

后半段又按帧量了两条（水花那张图的相位与 bob）：以按键为零点，ROM 在 **+209** 换水花图
（`ANIMCMD_FRAME(0,48)` → `(1,48)`）、下一帧起把玩家 y 抬 1（`CreateBobbingEffect` 的
`animCmdIndex != 0`）；端口在 **+207** 换图、同样下一帧起 bob —— 两侧在 2-4 帧内
（**bob 端口原来漏了**，见第三节第 4 条）。

## 三、落地

1. **素材**（`tools/firered-asset-converter/convert.py::extract_player_field_move`，顺带把这个
   抽取器接进 `main()`——它此前是死代码，asset 是 M814 手工生成的）：
   `assets/sprites/player_surf.bin`（3 张 16×32）、`assets/sprites/surf_blob.bin`
   （`surf_blob.png`，6 张 32×32）。两张 PNG 的调色板逐项相同（都是玩家那套 OBJ 调色板），
   所以直接转 RGBA 即可。
   **这一节的两处素材错都是量出来的**（先按名字抽，再用像素比对钉）：

   * **抽错了精灵表**：一开始照 `gObjectEventGraphicsInfo_RedSurf` 的名字抽了
     `red_surf.png`（18 张 16×32），而原作画的是 `red_surf_run.png` 的图 0/1/2
     （`sPicTable_RedSurf`，见第一节）。对照里表现为"骑浪图位置对得上、但这是另一张图"：
     把 ROM 的画面按 18 张图逐张搜，`red_surf_run` 的图 0 在 **(112,56) 差 0 像素**，
     而端口画的那张（`red_surf.png` 图 0）在 ROM 画面上**每一张都对不上**（最近的一张还差
     44/99 像素）。改抽 `red_surf_run.png` 的前三张后，端口的 `surf_d` 每一帧都能在图 0/1/2
     里找到 **0 像素**的匹配（见第四节）。
   * **M814 的 `player_field_move.bin` 一直是坏的**：抽取器写的是
     `indexed_png_to_rgba(red_item.png)[: 5*16*32*4]`，而 RGBA buffer 是**行主序**
     的（144×32），取头 10240 字节不是"前 5 张图"，而是前 17 行被打散重排——端口一直
     在画一个**被裁掉下半截**的投掷姿势（每张不透明像素 109-117，正确应是 190-220）。
     现在改成先 `crop((0,0,80,32))` 再转 RGBA；对照里 ROM 的投掷那一帧
     （rom 37065）对 `red_item` 图 0 是 **0 像素**，端口投掷的三张图（533/537/541 起）
     也各自 **0 像素** ✓。这个 asset 同时是 CUT / ROCK SMASH / STRENGTH 的投掷，
     所以那三拍也一起被修好了。
2. **数据层**：`SpriteSheet::player_surf()` / `SpriteSheet::surf_blob()`（`maps.rs`）；
   `JumpDistance::arc_y_high()`（`movement.rs`）——`InitJumpSpecial` 是一格的
   `JUMP_TYPE_HIGH`，原来只有"按距离挑弧线"的 `arc_y`，会把这一跳读成低弧。
3. **执行**（`game.rs`）：`SurfFieldEffect { step, toss, mon, dest, jump, fade }` +
   `SurfBlob { tile, t }`，`ScriptOverlay::Surf` 拥有整条链（场地在整段里锁住，对应
   `LockPlayerFieldControls`+`FreezeObjectEvents`）；放宠那一拍**在它内部跑**
   （`tick_show_mon` 由 Surf 这一支驱动，overlay 不变，所以链能接着走到跳与水花）。
   `surf_from_party` = 先交歌 + 从黑淡入（`fade_level` 直接由效果的 `fade` 计数驱动，
   16 帧、每两帧两格，与 `FadeInFromBlack` 同步），然后第 0 步等淡入落地
   （`Task_FieldMoveWaitForFade`）。
4. **画面**：骑浪时 `draw_player` 走 `player_surf` 的朝向图（东翻转；跳在空中同一套图，
   见第一节）；水花先画在玩家下面（`Level` 与玩家一致，原作 `oam.priority` 也是抄玩家的），
   位置 = 那格中心，`48` 帧一张图。**bob 一开始漏了**：原作的 `CreateBobbingEffect`
   让玩家在水花显示"一对图里的第二张"期间下移 1 像素（`animCmdIndex != 0`），端口原来
   一直不动 —— 量出来是 ROM 在 rom 37220 换图、37221 起玩家 y 从 56 变 57，端口停在 56。
   现在 `surf_blob_bob()` 按 `(t/48)%2` 给出这 1 像素 ✓（水花自己永远不动，
   `sBobDirection` 从 0 开始——原作自己的 quirk，也照抄）。
   走进水里（M370 那条老路）也会带上同样的骑浪状态与水花（原作没有"走进水"这条路，
   端口的入水就是它的替身）。
5. **交接**：队伍页 SURF 行按下后先走 `Task_ClosePartyMenu` 的淡出（M848 已给 FLY 做的
   那套 `begin_exit_fade`），落地后交给场地效果；WATERFALL 行同样（`FieldCallback_
   Waterfall`，也是先淡出再爬）。
6. **顺手修掉 M814 的一处画面 bug**：放宠窗口里"被窗口遮住的地方"端口原来直接透出场地，
   原作那里是**黑底**（WIN0 只留 BG0 与 backdrop，`Task_ShowMon_*` 期间 backdrop 是黑）。
   对照里一眼看出来（端口那条带子是白/绿底 + 黑条纹，原作是黑底 + 白条纹），现在先铺黑
   再画条纹 ✓ —— 这条对 CUT / ROCK SMASH / STRENGTH 那三拍同样有效。

## 四、对照结果

`scripts/field_move_compare.py`（M848 那个脚本）加了岸边与效果的拍，并顺手修了两处口径：

* **排除带改成"并集"**：原来对 `surf_*` 是把 `ICON_BOX` 与两个排除盒分别数再相加，
  同一个像素会被数三遍、数字能超过一整帧的 38400 —— 这不是像素数。现在 `diff_kept()`
  数的是**排除带之外**的像素，一次。
* **`surf_refusal` 回到闸门内**：`tag.startswith("surf_")` 会把这个室内那一拍也吞进
  "不设闸门"的分支（M848 时它本来是受闸门的），现在只有 `surf_a..d` 走那一支。

| 拍 | 结果 |
|---|---|
| `shore_page` / `shore_cursor_surf`（岸边的队伍页与光标） | **图标框外 0 像素**、最坏一帧也是 0（与 M848 的六个队伍页拍同一条闸门；框内是图标自己的姿势，5784 / 4517） |
| `surf_a..d`（效果本体，244 帧） | **报告、不设闸门**——见下 |

效果本体那四拍的口径：数**排除带之外**不同的像素（`SHORE_EXCLUDE` = 水塘 (80,0)-(176,160)
与它右边那个 NPC (176,32)-(240,120)），相位在 ±20 帧里挑总和最小的那一个：

| 拍 | 相位 | 总 | 最坏一帧 | 差在哪 |
|---|---|---|---|---|
| `surf_a`（页面淡出 → 场地淡入 → 投掷起手） | -18 | 466943 | **17408** | 见下 1 |
| `surf_b`（放宠窗口开着） | -2 | 43516 | 2039 | 见下 3 |
| `surf_c`（窗口收起 → 换冲浪精灵 → 跳 → 水花） | -2 | 222819 | 8767 | 见下 1、3 |
| `surf_d`（骑浪） | -9 | 56230 | 8083 | 见下 1 |

1. **页面淡出到场地淡入之间那一段**（`surf_a` 的大头）：两侧的**间隔长度**不同
   （ROM 的场地装载/等待让它在黑里多停 ~16 帧，端口只有自己的 16 帧淡入）。相位只能
   对齐一个常量偏移，拉不平一个被拉长的间隔 —— 那十几帧是"一边全黑、一边还是页面"，
   两条带之外**整块 17408 像素全不同**（`surf_a` 的最坏一帧就是这个数，占可见面积的
   100%）。这是第六节第 2 条，不是缺画面。
2. **水面的动画帧相位**：Pallet Town 的水是 tileset 动画，两侧相位不同 —— 它其实是
   第 1 条的下游（两边都是 16 帧一个循环，时钟差几帧就整条相位不同），
   `visual_oracle` 的 `pallet_outdoor` 也是这么 dock 的；
3. **放宠窗口里条纹的滚动相位**（每帧 16px，两侧差几帧就整条不同）：`surf_b`/`surf_c`
   的窗口那一段（最坏 2039 / 8767 像素）；
4. **冲浪精灵/水花**：修掉那两处素材错、补上 bob 之后，位置与图都是**逐像素**对上的
   （见下面那条"主体"线）；只是水花换图的那一拍在 dock 后还差 ~6 帧 —— 按按键算只有
   2-4 帧，仍然是第 1 条的下游。

**排除带把主角也挡住了**：水花与冲浪精灵都站在水塘那块排除带里，所以上面四拍的
数字**看不到精灵本身**。脚本为此另有一条**正面**的检查（`SURF_SUBJECTS`）：把
`player_surf.bin` 的三张图按像素在画面里找，逐帧比对。`surf_d` 的结果是
**ROM 60/60 帧、端口 60/60 帧都是 0 像素**（各自在自己的位置上完全吻合）；
水花那条同样的检查在两侧都剩 46 像素 —— 那是**玩家压在它身上**的重叠量，不是图错
（两侧一样，正好说明水花的位置与图都对）。

## 五、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1266 passed / 0 failed / 8 ignored**（+1：`the_surf_effect_plays_the_roms_beats`，并在其中钉住 bob 与朝向图） |
| `cargo test -p firered-data --lib` | **311 passed**（+1：`field_move_sheets_load`，钉住两张表的几何与不透明像素量） |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m849d` | verdict: pass（54 帧全 0） |
| `python3 scripts/content_regression.py` | **37/37** |
| `python3 scripts/field_move_compare.py --output /tmp/m849-rev` | 各拍**逐像素**、`surf_a..d` 报告（见上）、`surf_d` 的主体检查两侧 **60/60 帧 0 像素** |
| `python3 scripts/playthrough_frlg.py` | **13/13** |

`content_regression.py` 的 SURF 那一例（`party-menu-surf-carries-the-player-onto-the-water`）
本轮也改了：M847 时它按下 A 就查落点，而现在是整条效果在演，所以改成**等效果把玩家送到
那一格**（最多 200×2 帧，再走两帧让 `UseSurfEffect_5` 放开场地），断言本身没松。

## 六、还欠的

- **`SetHelpContext(HELPCONTEXT_SURFING)`**：端口没有"场地帮助条"这一层（START 菜单与
  队伍页那两条是各自的窗口），这一条只是记录。
- **页面淡出到场地淡入之间那 ~16 帧**：原作那段黑屏比端口长（场地装载/`IsWeatherNot
  FadingIn` 的等待），端口只有自己的 16 帧淡入。链子的**后半段是对齐的**：以按键为
  零点，放宠窗口开在 +90 / +91、收在 +156 / +156，水花换图（每张 48 帧）在 +207 / +209
  —— 都在 2 帧内。差只差在淡出那一段，**水面的动画相位差是它的下游**（两边都是 16 帧
  一个循环，时钟差几帧整条相位就不同），所以第四节第 1、2 条其实是同一件事。
- **上水/下水那一拍与骑浪图之间的切换时机**、以及水花第一/二张图的相位：位置与图都对
  上了（第四节那两处素材错修掉之后），剩下的是上面那条时钟差的下游。
- **`red_surf_run.png` 的图 3..13 在 FRLG 里没有被引用**（`sPicTable_RedSurf` 只用
  0/1/2），所以"骑浪时的跑图没做"这条不成立 —— 原作也没有单独一套跑图。
- 冲浪 → 下水的反向（`CreateStopSurfingTask` 的岸上那一拍：玩家从水里上岸时原作会演
  "跳上岸"的一下）没有单独量，端口只是落了旗标与精灵。
