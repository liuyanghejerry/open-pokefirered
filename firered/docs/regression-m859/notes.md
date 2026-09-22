# M859 — 队伍页图标那 276 px 清掉 + 全量 oracle（43 场景）复跑

日期：2026-09-21。范围：`scripts/visual_oracle.py`、`crates/firered-app/src/{battle,game}.rs`、
`crates/firered-data/src/text_codes.rs`、`tools/mgba/party_probe.lua`（M859 的探针，本轮又加了
一次"行动窗那一下 A"的重放）、`assets/golden/smoke.jsonl`（st 多了 `party_age` 之后重录）。

## 0. 一句话

两件事：

1. **276 px**：不是端口的相位**模型**错。真机那颗图标的钟与端口的 `party_age` 起算点
   是同一件事（队伍页自己的第一帧），节拍也早就是对的（7/8、15 帧一格），错的是
   **两条驱动各自的抓帧落在周期的第几帧**——真机 `field_party` 那条从页面起来到抓帧
   走了 200 帧（第 5 帧，抬起姿），端口那条只走了 147 帧（第 12 帧，放下姿）。
   修法：抓帧锚在图标自己的钟上（`menu.party_age`，M859 起进 st 快照），两个场景都
   回到 **0 px**，模型一行没动。
2. **全量 oracle 一跑就露出来的三个驱动过期 + 两个端口缺口**：
   * `battle_intro` 的端口驱动还是 M719 之前的老写法（传到 (5,5) 跟对手说话按 A），
     而 M719 之后那张地图的对话行只在 `VAR_MAP_SCENE_…` 上分支、真正的战斗在 (6,8)
     的**踩线**——驱动进不了战斗，`wait battle 300` 直接断言失败。改成和其余战斗
     场景同一条注入（新的 `rust_walk_into_rival_battle`）后 **0 px**。
   * `starter_yesno` 的驱动两处太短（等 Oak 拦截只有 20 帧，而拦截的 `delay 30` +
     一步走完要 48 帧才转 dialog；演出那一大段只覆盖了 ~20 帧），换成
     `wait("dialogue_open")` 和"等它静下来"。
   * 驱动修好后那张对照又露出两个**端口的缺口**：脚本的 `textcolor` 一直没接
     （真机那句问句是蓝的，端口印深灰，784 px）；研究所里 Oak 被
     `removeobject` 之后再也不回来（真机每次镜头更新都会按旗子重生成对象，
     `TrySpawnObjectEvents`，端口只做了地图载入那一遍）。两处都补上，场景回到
     **20 px（0.0521%）→ pass**。

## 1. 两边锚点怎么量的（探针 `tools/mgba/party_probe.lua`）

真机（`battle_oaks_lab_rival.ss1` + `field_party` 场景自己那条驱动，逐帧 dump
`gSprites`：回调、x/y、x2/y2、animNum/animCmdIndex/animDelayCounter、data[0..3]、
模板 tileTag）：

| 事件 | 帧 | 说明 |
|---|---:|---|
| A 按下（菜单行 POKéMON） | 30746（按 4 帧） | 与驱动的 `hold A 4` 对齐 |
| 图标精灵建出 | 30774 | 回调还是建屏那一个（`0809718D`） |
| 弹跳回调接手（`081223FD`） | 30778 | 动画还冻着（页面还在装） |
| **第一次弹跳**（抬起） | **30790** | `y2 = -3` |
| 翻转（放下） | 30797 | `y2 = +1` |
| 下一次抬起 | 30805 | |
| 翻转序列 | 30797 / 30805 / 30812 / 30820 / 30827 / 30835 … | 一路到 31142 全是 **8-7**，一帧不丢 |
| `field_party` 场景抓帧 | **30990** | 30790 + 200 → 200 % 15 = **5**（抬起姿第 5 帧） |
| `field_party_menu` 抓帧 | **31084** | 见下面"行动窗那一下 A" |

于是：**周期 15 帧，抬起 7 帧（`y2 = -3`、图案第 0 帧）+ 放下 8 帧（`y2 = +1`、
第 1 帧）**，锚点 = "页面起来那一帧"（`CB2_UpdatePartyMenu` 接手 / 队首淡入开始，
也就是第一次弹跳那一帧）。

**行动窗那一下 A 会让图标停 5 帧**（本轮量的，之前没注意到）：把探针加上
`M859_MENU_A=240`（复现行动窗驱动的那第二次 `hold A 4`），帧 31084 的格子是
`31080 + 15k`（抬起姿第 4 帧），而自由跑的格子是 `31075 + 15k`——同一天然帧本该是
第 9 帧、放下姿。也就是说真机在"窗口滑进来"的几帧里没让图标走。

端口侧（同一个场景的端口驱动，读 st 的 `menu.party_age`）：

| 事件 | 帧 | 说明 |
|---|---:|---|
| A 按下 | +0 | |
| 队伍页状态出现（淡入开始） | **+46** | `party_age = 0`，与真机的"第一次弹跳"是同一件事 |
| 原来的抓帧（`g.step(180)` 之后） | **+193** | `party_age = 147` → 147 % 15 = 12 → **放下姿**（就是那 276 px） |
| 现在抓帧（等 `party_age = 200`） | 200 | 200 % 15 = 5 → 抬起姿第 5 帧，与真机**同相位** |
| 行动窗那屏（再 A + 90 帧） | 303 | 303 % 15 = 3 → 还是抬起姿（3 对真机的 4） |

**差在哪**：两边的锚点只差 ~2 帧（真机 +44 vs 端口 +46，是各自进入序列的长短差，
页面静下来的像素完全一致），真正让相位差 6 格的是**两条驱动从页面起来到抓帧的
帧数**（200 vs 147；真机那条 `hold A 4; wait 240`，端口那条 `tap; step(180)`）。
M600 时代图标是静止的（端口那时用 `age`，队伍页里恒为 0），所以两条驱动怎么差都
看不出来；M848 给端口装上 `party_age` 之后，两个场景就一起红了。

## 2. 修法：抓帧锚在图标自己的钟上

`scripts/visual_oracle.py` 新增
```python
PARTY_ICON_CAPTURE_AGE = 200          # 真机抓帧时的 party_age（30790 → 30990）
def wait_party_icon_age(g, age=PARTY_ICON_CAPTURE_AGE, max_frames=400)
```
队伍页那段驱动把 `g.step(180)` 换成 `wait_party_icon_age(g)`：先按 A，然后**逐帧
读 `menu.party_age`**、等它到 200 再抓——和招式动画场景等 `anim["frame"]`、送球
场景等 `sendout` 是同一套锚法（不是把端口整体平移 N 帧，模型一行没动）。

顺带：`party_age` 进 st 快照（`menu.party_age`），场景/探针才能拿它对齐。

两个场景现在的位置：

| 场景 | 端口抓帧 | 真机抓帧 | 相位 | diff |
|---|---|---|---|---|
| `field_party` | `party_age` 200 | 30990（= 30790 + 200） | 5 / 5，**同相位** | 0 px |
| `field_party_menu` | `party_age` 303 | 31084（停 5 帧后的第 4 帧） | 3 / 4，同在抬起姿的 7 帧里 | 0 px |

行动窗那屏真机多停了 5 帧、端口没停（`party_age` 每帧都加），所以那一屏两边的钟
差 14 帧；**照不到**的原因是抬起姿那 7 帧是同一张图——两个抓帧都落在里面。

## 3. `battle_intro` 的红：驱动过期，不是渲染错

全量跑第一次就死在这里：

```
File "scripts/visual_oracle.py", line 1706, in rust_scenes
    g.wait("battle", 300)
AssertionError: condition 'battle' not reached in 300 frames
```

**根因**：`battle_intro` 的端口驱动一直是老的注入（`warp (5,5)` → `face up` →
按 A → 等战斗）。M719 之后这条进不了战斗：那张地图的对手脚本只在
`VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB` 上分支（var 0 是 "Gramps isn't
around"，3 是 "My POKéMON looks tougher"，两者都没有战斗），真正的战斗在那张地图
的**踩线**上——踩 (6,8) 跑 `…_RivalBattleTriggerMid` → `…_RivalBattle` →
`trainerbattle_earlyrival`（data/maps/PalletTown_ProfessorOaksLab/scripts.inc:270-333）。
复现（纯端口侧，不碰 mGBA）：按 A 之后脚本停在 `…_EventScript_Rival` 的第 5 条，
连按 24 次 A 也只在那条 var 分支里来回，永远不进战斗。

M857 已经给 `rust_enter_rival_battle` 修过这条路（当时复测了 5 个战斗场景），
但 `battle_intro` 自己那条**漏了**——oracle 从 M683 起没整跑过，所以一直到这次
全量跑才露出来。

**修法**：把注入抽成 `rust_walk_into_rival_battle(g, moves=None)`
（`set_name` + `VAR_STARTER_MON=2` + `VAR_MAP_SCENE_…=3` + `warp (6,7)` +
`give_pokemon` + `starter_chosen` + 走一格踩线 + 按 A 翻页到战斗），
`rust_enter_rival_battle` 和 `battle_intro` 都走它——两条驱动从今以后同一条注入，
不会再各自漂。`battle_intro` 剩下的还是原来那套帧账（战斗起来后再走 338 帧 =
真机托盘的 age 218），一行没动。

**实测**：`python3 scripts/visual_oracle.py`（走真实代码路径，`rust_scenes` 单跑
`battle_intro`）→ 端口 `ours_battle_intro.png` 对真机 `rom_battle_intro.png`
**0 px（偏移 [0,0]，无 bbox）**。

顺带把全量跑第一次的退出码口径记一笔：battery 里那条 `echo "oracle exit: $?"`
拿到的是管道里 `tail` 的退出码（恒 0），**不作数**——重跑时改成重定向到日志文件、
单独取退出码（重跑确实拿到 `1`，正是下面这条）。

### 3.1 同一族第二个：`starter_yesno` 的等待太短

修完 `battle_intro` 再跑，死在 own_run 的第 8 个：

```
File "scripts/visual_oracle.py", line 2769, in rust_scenes
    require(g.mode() == "dialog", f"starter scene: Oak never fired ({g.pos()})")
AssertionError: starter scene: Oak never fired (('PalletTown', 12, 1))
```

**不是拦截没触发**，是**等得不够**：真机/端口这条拦截都是
`PalletTown_EventScript_OakTrigger`（(12,1) 的触发格）——`textcolor`、`delay 30`、
`playbgm`、`message`，也就是**触发之后还要 30 帧**对话框才起来，而触发本身是那一步
走完（16 帧）才发生。驱动原来是 `g.d.press("up"); g.step(20)` 然后要求已经是
dialog —— 实测第 16 帧脚本上手、第 48 帧 mode 才转 dialog，20 帧差 28 帧。

**修法**：把固定帧数换成 `g.wait("dialogue_open", 300)`（`debug_srv.rs` 的
`wait_until` 谓词，`mode == "dialog"`）。改完再跑，立刻撞上同一族的下一条：

```
AssertionError: starter scene: not on the ball row (('PalletTown', 12, 1))
```

**这条是"等得不够"的放大版**：那一下 A 之后整段演出很长——Oak 走进画面、两个人从
PalletTown (12,1) 一路走到南边研究所（光走路就 ~500 帧）、再跑研究所自己的入场
戏（`ChooseStarterScene`，M627；它分段重挂，M652）。驱动原来是
`interact(); step(30); interact(); settle_scene()`——`interact()` 在第一个框关掉就
返回、`settle_scene()` 连续三次"安静"（约 18 帧）就收手，**加起来只覆盖了那段演出
的 ~20 帧**。实测量到的路径：(12,1) → (12,3) → (11,3) → (11,5) → (11,13) →
(11,14) → …（研究所）。

**修法**：改成"等它静下来"——逐轮读状态，**框还挂着就按 A、否则走 12 帧**，直到
"地图 = PalletTown_ProfessorOaksLab、(6,4)、mode = overworld、没有脚本"
（实测 113 轮 ≈ 1400 帧）。这样它跟的是演出自己的进度，不再数帧。

驱动修好之后抓到第一张真机/端口对照，**984 px 红**（2.5625%，bbox
`(16,35)-(194,160)`）。这张红是两个**端口自己的缺口**，不是驱动的问题：

### 3.2 缺口的两个：`textcolor` 没接 + 研究所的 Oak 丢了

**（a）脚本的 `textcolor` 被丢掉了。** 真机那句 "So, AAAAAAA, you're claiming the
FIRE POKéMON CHARMANDER?" 是**蓝色**的（`NPC_TEXT_COLOR_MALE`），端口印的是默认
深灰——784 px 就是这两行字的颜色差。来源是球里的脚本链：
`…_EventScript_ConfirmStarterChoice`（data/maps/PalletTown_ProfessorOaksLab/
scripts.inc:1086）在 `showmonpic` 后、`goto` 三个 Confirm 之前写了
`textcolor NPC_TEXT_COLOR_MALE`；而端口的解释器里这条是空的
（`"textcolor" => {}`，M859 之前一直如此）。

真机的规则是 `ContextNpcGetTextColor`（src/field_specials.c:1548-1570）：
**脚本写的颜色（`gSpecialVar_TextColor`，`textcolor` 写进去）优先**，没写才看
被对话对象的精灵色（`sTextColorTable`），都没有才中性
（`AddTextPrinterDiffStyle`，src/new_menu_helpers.c:422-437：MALE → `TEXT_COLOR_BLUE`
+ `FONT_MALE`，FEMALE → 红，其余 → 深灰；英文版字型是同一个，只有颜色不同）。

**修法**：`firered_data::SpeakerColor::from_script_name` 加名字→色映射
（MALE/FEMALE/NEUTRAL/MON，`NPC_TEXT_COLOR_DEFAULT` = `None`），解释器里
`"textcolor"` 变成真的写入；`speaker_color` 的解析改成
"脚本色优先，否则精灵色"（两处：面对 NPC 的交互、NPC 的分支台词），
每次交互开始时的 `ResetFacingNpcOrSignpostVars` 再把它清掉
（= 真机 `ResetContextNpcTextColor`）。语料里 `textcolor` 一共 53 处
（MALE 32 / FEMALE 18 / NEUTRAL 3），没有 DEFAULT。

**（b）研究所里的 Oak 在端口这边消失了。** 颜色修完还剩 194 px（0.5052%，
bbox `(48,32)-(64,60)`）：真机那张图上 (6,3) 站着 Oak（白大褂 + 棕灰头发），
端口那边空着。根因是**真机的对象重生成规则端口只做了一半**：

* `ChooseStarterScene`（scripts.inc:199-227）先 `removeobject LOCALID_OAKS_LAB_
  PROF_OAK`（`RemoveObjectEventByLocalIdAndMap` 把这对象**自己的 flag** 也立起来，
  src/event_object_movement.c:1518-1526），紧接着
  `setobjectxyperm …, 6, 3` 和 `clearflag FLAG_HIDE_OAK_IN_HIS_LAB`；
* 真机的对象生成除了地图载入时那一遍（`InitObjectEventsLocal`），还有**每次镜头
  更新**那一遍：`UpdateObjectEventsForCameraUpdate` → `TrySpawnObjectEvents`
  （src/event_object_movement.c:2351-2352、1792-1813）——旗子清掉之后、玩家一旦
  走动它就会把对象放回场（`GetAvailableObjectEventId` 保证不会重复生成，
  :1340-1341）。所以驱动走到球前按 A 的时候，真机图上 Oak 已经站回 (6,3) 了。
* 端口原来只有地图载入时那一遍，`removeobject` 之后 Oak 就再也不回来。

**修法**：加 `FireRedGame::respawn_objects()`——按 `spawn_npcs` 重算一遍，
把"场上没有、旗子已清"的对象补回来（已有的对象一律不动：场景的朝向、
在飞的移动序列都保留；匹配用 script + 精灵名，游走的 NPC 不会因此多出来一个）。
调用点放在**玩家落地那一步**（`on_arrive` = 真机的镜头更新），**并且只在
`script_run` 还在跑的时候**（= 场景自己带的移动），不在 `clearflag` 上：

* 放 `clearflag` 上会让"演出里清旗子但玩家没再动"的场景提前把对象放回来，
  量出来正好撞坏 `museum_guide_and_the_old_amber` 与
  `pewter_guide_then_aide_arm_each_other` 两条既有测试；
* 放**自由走动**那一步（真机两半都做）会让 `playthrough_frlg.py` 的行走器卡住：
  A/B 实测（`/tmp/m859-pt3` vs `/tmp/m859-pt4`）——开着的时候 `m07_boulder`
  在 `nav_to(17,26)` 失败（在 PewterCity (42,21)，40 次重规划过不去），关掉就
  13/13 milestone 通过；第一次的全量电池（`battery.log`）里那次也可能是同一件事
  （当时那条 drive 还没修，先死在了 oracle 上，没跑到）。

所以端口现在收的是"场景内的镜头更新"这一半——正是研究所这场需要的（`clearflag`
在第 207 条，玩家的 `applymovement` 在第 208 条之后），自由走动那一半记在 §7。

改完（`--scenes bedroom,starter_yesno`，空目录）：**20 px（0.0521%）→ pass**，
剩下的 20 px 在屏幕最下沿 `(131,157)-(141,160)`（消息框底边那一小条），
在阈值内。

### 3.3 这一族的总账

`own_run` 那 11 个场景各自一条独立驱动，oracle 从 M683 起没整跑过，M857 只修了
`rust_enter_rival_battle` 一条；驱动里的固定帧数/老的进入方式在这段时间里慢慢过期。
本轮一共收掉四条：`battle_intro`（M719 之后的进入方式）、`starter_yesno`
（拦截的等待 + 长演出 + `textcolor` + Oak 的重生成）。别的场景本轮实测都是绿的
（§4 全量）。

## 4. 全量 oracle（43 场景，空目录，严格模式）

命令（空目录、严格模式，退出码单独取；第一次那轮因为驱动过期中止，见 §3）：

```
python3 scripts/visual_oracle.py --output /tmp/m859-full4 > /tmp/m859-full4.log 2>&1
echo "oracle exit: $?" >> /tmp/m859-full4.log      # -> 0
```

**43 个场景全部 pass，`needs_review` 空，退出码 0，校准 3/3**（ROM 自比 0、端口自比 0、注入补丁检出 64 px）；整轮 238 s。完整日志 `docs/regression-m859/oracle_full.log`、逐场景数据 `docs/regression-m859/visual_report.json`（都是最终二进制这一轮）。§3.2b 那条"只在场景内重生成"落地后又整跑了一遍，43 行数字与上一轮（`/tmp/m859-full3`，自由走动那一半也开着）**逐行相同**——那一半在场景里照不到。

| 场景 | diff | offset | bbox | 判定 |
|---|---:|---|---|---|
| bedroom | 0px（0.0%） | [0, 0] | 无 | pass |
| house_1f | 0px（0.0%） | [0, 0] | 无 | pass |
| pallet_outdoor | 0px（0.0%） | [0, 0] | 无 | pass |
| field_sign | 0px（0.0%） | [0, 0] | 无 | pass |
| field_furniture | 0px（0.0%） | [0, 0] | 无 | pass |
| intro_oak | 0px（0.0%） | [0, 0] | 无 | pass |
| intro_pikachu | 0px（0.0%） | [0, 0] | 无 | pass |
| intro_gender | 6px（0.0156%） | [0, 0] | [145, 75, 151, 85] | pass |
| battle_intro | 0px（0.0%） | [0, 0] | 无 | pass |
| battle_oaks_lab_rival | 0px（0.0%） | [0, 0] | 无 | pass |
| battle_moves | 0px（0.0%） | [0, 0] | 无 | pass |
| battle_sendout | 0px（0.0%） | [0, 0] | 无 | pass |
| battle_move_anim | 191px（0.4974%） | [0, 0] | [161, 39, 191, 64] | pass |
| battle_move_anim_growl | 9px（0.0234%） | [0, 0] | [97, 33, 100, 36] | pass |
| battle_move_anim_sting | 0px（0.0%） | [0, 0] | 无 | pass |
| menu_start | 0px（0.0%） | [0, 0] | 无 | pass |
| option_menu | 0px（0.0%） | [0, 0] | 无 | pass |
| option_menu_fade | 0px（0.0%） | [0, 0] | 无 | pass |
| bag_open | 0px（0.0%） | [0, 0] | 无 | pass |
| mail_read | 0px（0.0%） | [0, 0] | 无 | pass |
| mail_read_text | 0px（0.0%） | [0, 0] | 无 | pass |
| field_party | 0px（0.0%） | [0, 0] | 无 | pass |
| field_party_menu | 0px（0.0%） | [0, 0] | 无 | pass |
| summary_info | 0px（0.0%） | [0, 0] | 无 | pass |
| summary_skills | 0px（0.0%） | [0, 0] | 无 | pass |
| summary_moves | 0px（0.0%） | [0, 0] | 无 | pass |
| summary_moves_info | 0px（0.0%） | [0, 0] | 无 | pass |
| summary_moves_twoword | 0px（0.0%） | [0, 0] | 无 | pass |
| summary_flip | 26px（0.0677%） | [0, 0] | [60, 32, 184, 160] | pass |
| double_battle | 0px（0.0%） | [0, 0] | 无 | pass |
| field_dialogue | 0px（0.0%） | [0, 0] | 无 | pass |
| starter_yesno | 20px（0.0521%） | [0, 0] | [131, 157, 141, 160] | pass |
| map_banner | 0px（0.0%） | [0, 0] | 无 | pass |
| pokecenter | 0px（0.0%） | [0, 0] | [17, 52, 63, 71] | pass |
| trainer_card | 0px（0.0%） | [0, 0] | 无 | pass |
| pokedex_toc | 0px（0.0%） | [0, 0] | 无 | pass |
| pokedex_list | 0px（0.0%） | [0, 0] | 无 | pass |
| pokedex_mon | 0px（0.0%） | [0, 0] | 无 | pass |
| pokedex_area | 0px（0.0%） | [0, 0] | 无 | pass |
| pokedex_atoz | 0px（0.0%） | [0, 0] | 无 | pass |
| pokedex_habitat | 0px（0.0%） | [0, 0] | 无 | pass |
| save_prompt | 2px（0.0052%） | [0, 0] | [126, 74, 127, 77] | pass |
| naming_screen | 19px（0.0495%） | [0, 0] | [88, 52, 95, 60] | pass |

重点三行：**`field_party` / `field_party_menu` / `battle_intro` 各 0 px**（本轮的三处），`starter_yesno` 20 px（0.0521%，屏幕最下沿那条，§3.2）。最红的一行是 `battle_move_anim` 191 px（0.4974%）——与 M683/M857 记的**同一档**，不是本轮引入；它离 0.5% 的门线只有 2 px，值得记一笔。

## 5. 单测

`crates/firered-app/src/game.rs` 新增两条：

* `the_party_icons_clock_starts_with_the_page`：钉住 `party_age` 的零点就是队伍页
  自己的第一帧（取行的那一下 A 不算）、之后一帧加一、离页再进会重新从 0 起算。
  图标那侧的节拍（7/8、周期 15）由 M848 的
  `party_menu::tests::the_selected_icon_bounces` 继续看着。
* `a_script_names_the_colour_its_boxes_print_in`：跑真机的
  `PalletTown_EventScript_OakTriggerLeft`，钉住 `textcolor NPC_TEXT_COLOR_MALE`
  之后那框是 `SpeakerColor::Male`、像素里出现 `TEXT_COLOR_BLUE`(49,82,206) 而不是
  中性灰；再钉住"下一次交互会重新决定颜色"（`ResetContextNpcTextColor`）。

`crates/firered-data/src/text_codes.rs` 新增一条
`a_script_names_the_colour_it_wants`：`textcolor` 的四个名字
（MALE/FEMALE/MON/NEUTRAL）与 `NPC_TEXT_COLOR_DEFAULT`（= "没指定"）的映射。

改了一条既有测试：`lab_entry_scene_runs_the_onframe_choose_starter` 原来断言
"`removeobject` 把 Oak 拿下场了"，那是端口的老模型；真机的规则是
`clearflag` 之后下一次镜头更新就把他放回来（§3.2b），所以现在钉的是
**场景结束时 Oak 在场上、站在 `setobjectxyperm` 给的 (6,3)**。

`assets/golden/smoke.jsonl` 因为 st 多了一个字段而重录（脚本里写了做法：
`cargo test --ignored regenerate_golden_traces`），`golden_traces_hold` 恢复绿。

## 6. 电池（本轮的数字）

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1293 passed / 0 failed / 8 ignored**（基线 1291 + 相位测试 + textcolor 测试；`lab_entry` 那条改断言不算新增） |
| `cargo test -p firered-data --lib` | **313 passed**（基线 312 + `a_script_names_the_colour_it_wants`） |
| 全量 oracle（43 场景） | **43/43 pass**，`needs_review` 空，**退出码 0**，校准 3/3（§4） |
| `scripts/move_animation_differential.py --selftest` | 三层 **ALL PASS**（356 招逐帧/逐 SE 一致） |
| `scripts/boot_compare.py` | verdict **pass**（54 帧全 0） |
| `scripts/title_compare.py` | verdict **pass** |
| `scripts/main_menu_compare.py --rom-sav …` | verdict **pass**（handover 偏移 −2，worst_frame_diff 0） |
| `scripts/content_regression.py` | **pass** |
| `scripts/playthrough_frlg.py` | **pass**：13 milestone、467 场战斗、6 次白屏、505.7 s（最终二进制；把重生成也放在自由走动那一步时会卡在 `m07_boulder`，见 §3.2b） |
| `cargo build -p firered-app --release` | 通过（收尾那条；它会把 debug-server 版覆盖掉，`scripts/.debug-binary-sha` 下次会自愈） |

## 7. 还欠的 / 不确定

* 真机的进入序列比端口快 ~2 帧（+44 vs +46）：页面静下来的像素一样，两个场景都
  照不到它，本轮没动；要收它得单独量一次"菜单 A → 页面第一帧"的两边账。
* **行动窗那一下 A 让真机图标停 5 帧，端口没建模**（§2 表）。两个场景都照不到
  （抓帧都落在抬起姿的 7 帧里），所以本轮只量下来、写进注释，没有动模型；
  哪天有场景要在窗口那屏抓"图标正在放下的那一帧"，这就是起点。
* `PARTY_ICON_CAPTURE_AGE = 200` 来自真机那一条驱动，换驱动要重量。
* `battle_intro` 的驱动修法保证了它以后和其余战斗场景同源，但**驱动里那条
  "战斗起来后再走 338 帧"的账还是 M419 时代的**：这次实测 0 px，说明它现在仍然
  落在真机的托盘 age 218 上；要是以后战斗开场序列改了，第一个红会是它。
* **新装的"镜头更新重生成对象"只按 script + 精灵名去重**：同一张地图上两个
  script 与精灵都相同的 template（例如两个同脚本的隐藏道具球），其中一个被
  `removeobject` 之后不会自己回来。真机按 localId 认，端口没有那个键可用；
  真出问题的话，起手处是 `respawn_objects`。
* `starter_yesno` 还剩 20 px（0.0521%，屏幕最下沿 `(131,157)-(141,160)`）：是消息框
  底边那一小条（大概是文本框的下边线/光标那一格），在阈值内，本轮没深挖。
* **`respawn_objects` 只做了一半**（§3.2b）：真机的 `TrySpawnObjectEvents` 在**自由走动**
  的镜头更新上也会跑，端口现在只在 `script_run` 里跑。这一半没做的原因是它会卡住
  `playthrough_frlg.py` 的行走器（A/B 实测 m07）；要收它得先让行走器的重规划能应付
  "刚被放回来的 NPC"，那是另一件事。
  *（**M882 核实**：这一步的判断**没错**——真机自由走动时确实会重跑那条规则，调用链
  `OverworldBasic`（src/overworld.c:1465，每帧）→ `CameraUpdate`
  （src/field_camera.c:357）→ 镜头跨过 16 px 格时 `UpdateObjectEventsForCameraUpdate`
  （:409-413）→ `TrySpawnObjectEvents`（src/event_object_movement.c:2352）+
  `RemoveObjectEventsOutsideView`（:2353）。口径要说准的是**每走一格一次，不是每帧**。
  端口的偏离是**有意保留**的，现状由 `game.rs::free_steps_do_not_respawn_removed_objects`
  钉住；完整的调用点清单见 `docs/regression-m882/notes.md` §1。）*
* 之前那个"B 退回后重开页面不重置 `party_age`"的困惑，查明是 **B 之后页面淡出/
  进入淡入期间输入被 `MenuEntry::FadeIn` 吞掉**，不是模型 bug。
