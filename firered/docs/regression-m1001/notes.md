# M1001 — 高草晃动的 NPC 侧两条遗留

日期：2026-09-28。收掉 M997 §5 与 M995 §4 各留的一条：

1. 原作 `UpdateGrassFieldEffectSubpriority`（src/field_effect_helpers.c:1390-1421）的遍历
   覆盖**所有活动对象事件**，端口此前只回答了玩家（玩家是 0 号、命中即 `break`，所以
   场景里"总是玩家先命中"）；NPC 的晃动要被 NPC 的精灵压住时，端口的两层
   （`Under`/`Over`）都画在 NPC 块之后 ⇒ NPC 永远在晃动之前。
2. "出生在草上"的 spawn 支只接了玩家的**换图**那一处，NPC 在换图/`addobject` 落在草上
   没有短晃。

顺带更正 M995 的一处口径（有实测）：出生版晃动的 `data[7]` **不是** 1。

## 1. 原作依据与实测

### 1.1 遍历那一半

```c
static void UpdateGrassFieldEffectSubpriority(struct Sprite *sprite, u8 z, u8 offset)
{
    SetObjectSubpriorityByElevation(z, sprite, offset);           // 第一段：M995 已移植
    for (i = 0; i < OBJECT_EVENTS_COUNT; i++)
    {
        struct ObjectEvent * objectEvent = &gObjectEvents[i];     // 0 号 = 玩家
        if (objectEvent->active)
        {
            linkedSprite = &gSprites[objectEvent->spriteId];
            xhi = sprite->x + sprite->centerToCornerVecX;
            var = sprite->x - sprite->centerToCornerVecX;
            if (xhi < linkedSprite->x && var > linkedSprite->x)
            {
                lyhi = linkedSprite->y + linkedSprite->centerToCornerVecY;
                var  = linkedSprite->y;
                ylo  = sprite->y - sprite->centerToCornerVecY;
                yhi  = ylo + linkedSprite->centerToCornerVecY;
                if ((lyhi < yhi || lyhi < ylo) && var > yhi
                    && sprite->subpriority <= linkedSprite->subpriority)
                {
                    sprite->subpriority = linkedSprite->subpriority + 2;   // 命中即 break
                    break;
                }
            }
        }
    }
}
```

`break` 在赋值**里面**，所以一趟至多顶一次，`<=` 闸门读到的永远是"第一段算出来的那个
名次"（不会被前一个走路人改过）。玩家是对象事件 0 号，先被比；NPC 只在玩家不命中
（`walker_hands_rustle_to` 的 x 跨度/`var > yhi` 不成立，或闸门不过）时才轮到。

**端口怎么表达**：端口的 NPC 是一整块按模板顺序画的层（`draw_npcs`），给不回"单只精灵
的名次"，所以这一片把答案落成**画哪一层**（`RustleLayer` 三个值）：

* `BehindNpcs`：有新层——画在 NPC 块**之前**，那只 NPC（以及块后面的所有东西）盖住它；
* `Under`：画在 NPC 块之后、玩家之前（M995/M997 的老层）；
* `Over`：画在玩家之后（M997 的老层）。

判据顺序是 **先 NPC、后玩家**，而且只问"精灵框真的和晃动那一格有像素重叠"的 NPC
（见 §2 的 `walker_overlaps_rustle`）。这个顺序不是随手定的，有实测撑：真机上
玩家 `sub=136` 而男孩迈步那十帧的晃动 `sub=131` —— 晃动在**玩家身前**，可它必须在
**男孩身后**（§1.3 第 5 行）。若先问玩家，这一支会被判成 `Over`，男孩又被草叶盖住，
本片要修的正是它。反过来，两端关系的几何冲突（玩家与 NPC 都压在晃动上）本片没有独立
证据，按工单的口径只做"晃动 ↔ NPC"这一条、把现状写进 §5。

### 1.2 出生在草上的那一半

`DoGroundEffects_OnSpawn`（src/event_object_movement.c:8721-8735）挂在
`UpdateObjectEventCurrentMovement` 的**最前面**，对每一个对象事件跑一次，只在
`triggerGroundEffectsOnMove` 为真时有动作——这个标志在对象事件创建时置起
（`TrySpawnObjectEventTemplate` :1359 与 `ResetObjectEventFldEffData` :1938），第一次
更新时被消费掉。所以规则与"谁"无关：

* 换图（`LoadObjEventTemplatesFromHeader` → 对象事件创建）——玩家、NPC 一样；
* 脚本 `addobject`/`addobjectat`（`ScrCmd_addobject`，src/scrcmd.c:1056-1062 →
  `TrySpawnObjectEvent` → `TrySpawnObjectEventTemplate`，**不看 flag**）——也算一次
  创建；
* `set_visible`（`applymovement` 的 `set_visible`）**不算**：那只对象事件早就存在、
  它的地面效果早就跑过了。

落在草上走的是短的那一支（`GetGroundEffectFlags_OnSpawn` → `GroundEffect_SpawnOnTallGrass`
:8443-8455，`gFieldEffectArguments[7] = 1` ⇒ `SeekSpriteAnim(sprite, 4)`）。

### 1.3 实测表

探针与日志都在 `/tmp/m1001/`（ROM 侧无头 mGBA，只读；`route1_grass.ss1` 与
`viridian.ss1` 是既有的 savestate）。名次那一列用的是端口自己的两条公式反推
（`rustle_subpriority`/`walker_subpriority`，docs/regression-m997 §1 的模型），与 ROM
自己给出的 `subpriority` **逐帧零分歧**：

| # | 项目 | 实测 | 证据 |
|---|---|---|---|
| 1 | 名次模型校准（走路人） | `npc_ranks2.log` 全 1500 帧 × 2 个走路人 = **3000 个采样**，`sub - 端口名次` 全 = **115**（0 分歧）；`npc_ranks.log` 的有效窗口 f001-f070 同样 140/140 | `probe/npc_ranks2.log`、`probe/npc_ranks.log`、`/tmp/m1001/analyze_ranks.py` |
| 2 | 名次模型校准（晃动） | `npc_ranks2.log`：1555 个采样差 115、**121 个差 119 = 115 + 4**（正好是第一条命令 `animCmdIndex == 0` 的 `+4`） | 同上 |
| 3 | 玩家站在自己那格晃动上 | 玩家 `sub=136`、晃动 `sub=135`（= 走路人 − 1）⇒ 草叶盖在腿前 | `probe/npc_ranks.log` f001 |
| 4 | NPC 站在自己那格晃动上 | 男孩 `sub=128`、晃动 `sub=127`（= − 1）⇒ 草叶在他腿前 | `probe/npc_ranks2.log` f0001 |
| 5 | **NPC 迈步踩进草丛的头十帧** | 男孩从 (19,16) 迈到 (18,16) 的那一帧起，新晃动 `sub=131` 对男孩 `sub=128`（= 基准 −1 再吃 `+4`）⇒ **晃动在人身前**；f0038 起晃动落到 `127`（= −1）⇒ 草叶回到人前 | `probe/npc_ranks2.log` f0027-f0037 / f0038 起 |
| 6 | `+4` 窗口的长度 | 真机 11 个采样帧（f0027..f0037；f0037 时 `animCmdIndex` 已是 1 而 `sub` 仍是 131——更新跑在动画推进之前）；端口按 10 帧算，两边的相位差一帧（M997 §5 已记） | 同上 |
| 6b | **`previousCoords` 在迈步落地时收成 `currentCoords`** | 走路人站住时 `cur == prev`（`npc_ranks.log` f001 起、`npc_ranks2.log` f0042 起都是 `prev == cur`）；晃动的寿命跟着它走：`field_grass` 窗口里，玩家走进 (12,7) 时留下的那只晃动在**下一步落地**那一帧消失（M997 自己的 `ranks.log`：内容帧 0-14 有两只 FF01 晃动（`oamY` 70→56 与 86→72），内容帧 15 起只剩一只） | `/tmp/m1001/probe/npc_ranks.log`、`npc_ranks2.log`、`/tmp/m997/probe/ranks.log` |
| 7 | **NPC 换图落在草上的出生版** | 从城里走进 1 号道路：男孩的对象事件 f0162 出现，他的晃动 **f0163** 落在 (19,16)，`data[3]=0x0213`（他的 localId 2 / mapNum 0x13）、`animCmdIndex=4`（`SeekSpriteAnim(sprite,4)`）、`data[7]=0`，直到日志末尾 f0230 仍在（**68 帧以上**，人站着它就不走） | `probe/npc_spawn.log` |
| 8 | 出生版晃动的 `data[7]`（更正 M995） | 生成时是 **0**：台阶落地那只 f0161-f0177 全程 `flag=0`、`cmd=4` `ended=1`（十帧就 `animEnded`），玩家 f0177 走开、它同一帧 `flag=1` 就停了 | `/tmp/m995/agent/probe8.log`（M995 自己的探针） |
| 9 | 端口改前的画法（对照，见 §3 的单测断言） | 玩家那一半对第 5 行的晃动给的是 `Under`（`+4` 窗口）或 `Over`（窗口外），两者都画在 NPC 块**之后** ⇒ 男孩被草叶盖住 | 单测 `an_npcs_own_step_rustle_goes_behind_it_then_moves_in_front` 里那条 `!rustle_in_front_of_the_player` 断言 |

`npc_ranks.log` 的 f071 之后 RAM 里已经是战斗场的精灵（`oamY=0/160`、`sub=1/200/255`），
本片只用它的 f001-f070 有效窗口，`analyze_ranks.py` 里标了。

### 1.4 顺带更正：出生版的 `data[7]` 不是 1

M995 把 `gFieldEffectArguments[7] = 1`（那个 1 只决定 `SeekSpriteAnim(sprite, 4)`）与
精灵的 `data[7]` 混了：`FldEff_TallGrass`（src/field_effect_helpers.c:262-289）**从不写**
`data[7]`，它只由 `UpdateTallGrassFieldEffect` 在"对象既不在这一格、也不是刚从它上面
走开"时置起。所以出生版与步进版一样，人站在格上精灵就挂着；人走开时因为它的动画早
结束了（十帧），当帧就停。表里第 7、8 行是两条独立实测（一个是 NPC、一个是玩家），
端口原来的 `flag: spawn` 会按十帧就把它收掉，已改（§2）。

### 1.5 顺带查明的寿命账：落地那一帧 `prev` 就收成 `cur`

原作的 `previousCoords` 只在**迈步中间**指着"正离开的那一格"：迈步开始 `ShiftObjectEventCoords`
（:2249-2255）把 prev 挪过去，**落地**那一帧 `ShiftStillObjectEventCoords`（:2294-2297，
`UpdateMovementNormal` :5339-5349 与走慢/滑行/跳跃各条更新都在这一步调它）把 prev 收成
cur。端口的 `tick_grass_rustles` 原来只在"主人的格子变了"时挪 prev，所以它把 prev 留到
*下一次迈步*——晃动因此比真机多活一步。这一条在 `field_grass` 场景里看得见：玩家走进
(12,7) 留下的那只晃动，真机在下一步（南边 (12,8)）**落地那一帧**就消失（§1.3 第 6b 行），
端口原来会一直挂着到 50 帧动画播完；而 M1001 的出生版改动把这一格从"没有精灵"变成
"有一只在挂着"，差异就从这里冒出来（见 §4 的 field_grass 逐帧账）。修法是照抄原作：
不在迈步中就 `prev = cur`（`tick_grass_rustles`）。

## 2. 端口改动（都在 `crates/firered-app/src/game.rs`）

| 位置 | 改动 |
|---|---|
| `:175` `RustleLayer` | 加第三个值 `BehindNpcs`（画在 NPC 块之前），文档注释改成"对全体走路人" |
| `:33028` `rustle_walkers`（新） | 原作遍历的走路人序列：0 号 = 玩家，其后按 `self.npcs` 顺序（`spawn_npcs` 走 `events.objects`，与对象事件 id 同序）；`hidden` 的 NPC 是原作没建出来的模板（`active == FALSE`），不参战 |
| `:33060` `rustle_rank`（新） | 照抄原作第二段：`rank <= walker && walker_hands_rustle_to(..)` 命中就 `walker + 2` 并 `break`；闸门读的是第一段的基准名次 |
| `:33082` `rustle_in_front_of_rank`（新） | `SortSprites` 的两个键：名次小的在前，同值比 OAM y（小的在前） |
| `:33097` `rustle_in_front_of_the_player` | 改成上面两条的组合（对外行为不变：M997 的既有单测原样过） |
| `:33114` `walker_overlaps_rustle`（新） | 走路人 16x32 的框 `(px, py−16)..(px+16, py+16)` 与晃动那一格是否有像素相交——只有相交的 NPC 才参与"接住"（名次比较本身会让地图下方任何 NPC 都"压住"这只晃动） |
| `:33142` `rustle_layer`（新） | 一只晃动画哪一层的答案：先问有重叠的 NPC（在它身前就 `BehindNpcs`），再退回玩家那一侧（`Over`/`Under`） |
| `:33190` `draw_grass_rustles` | 判定换成 `rustle_layer` |
| `:78901` 世界绘制 | 新的一趟 `RustleLayer::BehindNpcs` 画在 `draw_npcs` **之前**（其后依次是 NPC → 尘土 → `Under` → 玩家 → `Over`） |
| `:28598`-`:28650` `tick_grass_rustles` | 主人的坐标账照抄原作：不在迈步中（玩家 `actor.is_moving()`、NPC `walking_to`/`script_step`）就把 `prev` 收成 `cur`（`ShiftStillObjectEventCoords`）——晃动的寿命因此与人"落地"同步（§1.5） |
| `:28544` `spawn_grass_rustle` | `flag: false`（`data[7]` 生成时是 0，两种变体都一样）；文档注释写清 `gFieldEffectArguments[7]` 与 `data[7]` 的区别 |
| `:30311`-`:30328` `enter_map` | 地图加载后给每一个"在场上"的 NPC 补一次出生版短晃（原作 `DoGroundEffects_OnSpawn` 对每个新建的对象事件都跑） |
| `:24877` `add_object` | 脚本 `addobject` 是原作的另一次对象事件创建（`TrySpawnObjectEvent`），所以也走一次出生版；`set_visible` （`place_npc`、`CutsceneStep::Add` 那种切镜头写法）**不**走——原作里那些对象早就存在、地面效果早跑过了 |

**没有动**：`draw_npcs` 的遍历顺序、玩家与 NPC 谁压谁、`SortSprites` 的 `oam.priority`
半边（都超出本片的证据范围，见 §5）。

## 3. 逐帧 / 单测账

`cargo test -p firered-app --lib`：**1460 passed / 0 failed / 10 ignored**（基线 1456
＋ 4 条新测试；另有 4 条按新的实测口径改写）。

| 测试 | 状态 | 钉住的东西 |
|---|---|---|
| `an_npcs_own_step_rustle_goes_behind_it_then_moves_in_front`（新） | — | §1.3 第 5 行那一支：男孩迈步进草的那一帧晃动的名次在他**身后**（`BehindNpcs`），十帧后（`+4` 过去）回到他**身前**；两段都逐像素验（前者男孩的不透明像素全赢、后者草叶全赢），并断言玩家那一半单独给的是 `Under`（即改前的错误画法） |
| `an_npc_below_the_rustle_covers_it_even_with_the_player_on_the_scene`（新） | — | 玩家与 NPC 同时在场的层次选择：玩家在上一格（不重叠、名次上草在人前）、NPC 在下面一格（原作那一顶的条件 `walker_hands_rustle_to` 成立）⇒ `BehindNpcs`、NPC 的不透明像素全赢；把 NPC 拿掉，同一只晃动回到"草叶全露" |
| `the_maps_npcs_get_their_own_spawn_rustle`（新） | — | §1.3 第 7 行：一次 `enter_map` 之后 (19,16) 上那只属于男孩的出生版晃动（`spawn`、`!flag`、图 0），玩家自己那一格照旧；20 帧后他还站着，精灵仍在 |
| `a_spawn_rustle_holds_while_its_walker_stands_on_the_tile`（新） | — | §1.4 的寿命：出生版 60 帧还在（M995 的旧实现十帧就收）；往南走一步**落地**后 `data[7]` 置起、当帧停（§1.5） |
| `a_ledge_landing_in_tall_grass_plays_the_short_spawn_variant`（改） | 旧断言 `r.spawn && r.flag`（"`data[7] = 1`"）与"十帧就结束"钉的是错口径 | 改成 `spawn && !flag`、图 0、**站着不走**；落地的下一步落地时才停；注释写明与 `gFieldEffectArguments[7]` 的区别 |
| `the_rustle_ranks_against_the_walker_frame_by_frame`（改） | 旧的 (12,7) 断言按旧寿命口径（到内容帧 27 才消失） | 现在逐帧 `Some(false)` 到内容帧 16，之后 `None`（南下一步落地，§1.5）；其余断言不动 |
| `the_rustle_stops_once_the_walker_has_left_and_the_shake_is_over`（改） | 旧断言"走开一格不算、两格才置 `data[7]`" | 改成"迈步中还不算（`previousCoords` 还指着它）、**落地那一帧**置起"；注释写明 M1001 的更正 |
| `the_rustle_goes_behind_a_walker_standing_below_it`（改） | 旧做法让玩家自己的晃动撑过他走开的那一步（新寿命口径下会提前消失） | 这一支改成让一名 NPC 当那只晃动的主人（同一格、同一精灵），名次/像素的比对原样 |
| M995 的其余 5 条、M997 的其余 2 条 | 原样过 | — |

新测试逐像素用的是与本片同样的口径：只在"晃动的图不透明 ∧ 走路人精灵也不透明"的地方
数谁的颜色在屏幕上（`rustle_vs_npc_pixels`，`:45006`）。

**`field_grass` 逐帧账（M997 §3 的表，同一份口径）**：M997 基线 = 合计 209 px /
19 帧有差异 / 单帧最大 **36 px**。本片改完 = 合计 **83 px** / 3 帧有差异 / 单帧最大
**36 px**（`f09` 17、`f15` 30、`f33` 36；其余 37 帧 0）：

* 修好的是 `f00-f14` 那一段（M997 里 3..30 px/帧）：真机在这一格画着上一步留下的
  晃动（图 0 = 草叶），端口以前什么都没有 —— 出生版寿命改对之后两边都有 ✔；
* `f33` 的 36 px（M997 剩下的那一类：走路人与草叶名次边界上的 1px 亚像素残留）
  原样保留；
* `f15` 的 30 px 是本片新出现的一帧相位差：真机在那一步**落地那一帧**就把上一格
  的晃动收掉，端口的 `tick_grass_rustles` 比玩家的移动早跑一帧，所以晚一帧
  （§5 的遗留）。

## 4. 门控

（四道门，mGBA 驱动的三道**串行**跑；没有跑 `scripts/battery.sh`——那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1460 passed / 0 failed / 10 ignored**（基线 1456 ＋ 4 条新测试；另改写 4 条） | — |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | — |
| 视觉 oracle（全 **72** 场景，严格） | **72/72 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（723 s）；非零差异只有两个场景：`field_grass` **36 px / 0.0938%**（= M997 基线那一个数字，逐帧见 §3）与 `summary_flip` 25 px（摘要画面自己的余量：本片改的草丛晃动/NPC 出生晃那几条路径在摘要屏上一行都不跑）；`field_bump` 0 px | `/tmp/m1001/oracle/report.json` |
| 内容回归 | **37/37 pass**（50.9 s） | `/tmp/m1001/content/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑；`battles: 459`、`whiteouts: 8`、`wall_seconds: 1055.8 s` —— 与 M997 的 459/8/1060.5 s 一致，说明端口时序/RNG 未受影响） | `/tmp/m1001/playthrough/first-clear-report.json` |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，39 分 52 秒**（证据 `/tmp/m1001/battery/`，日志 `/tmp/m1001/battery-run.log`）—— app_tests 1460 passed / 0 failed / 10 ignored（47s）、data_tests 313（2s）、web_check、content 37/37（51s）、oracle **72 场景严格**（723s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，`field_grass` 36 px / worst frame 33、`field_bump` 0 px）、playthrough 13/13（1057s，459 战 / 8 白屏）、field_move（285s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1001/battery-run.log` |

`field_grass` 的逐帧账见 §3；`field_bump` 0 px、其余 70 个场景逐场景不变
（`bedroom` 0 px 是校准场景）。

**中途的诊断跑**（都在 `/tmp/m1001/`，用来定位那一帧相位差，不是门控证据）：

| 跑法 | 结果 |
|---|---|
| 只改出生版寿命（还没补"落地收 prev"）的全 72 场景 | `field_grass` **41 px**、合计 386 px / 12 帧有差异（`oracle-run1/`） |
| 同上、只跑 `bedroom,field_grass` | 41 px（`oracle-dbg/`） |
| 补上"落地收 prev"、只跑 `bedroom,field_grass,field_bump` | `field_grass` **36 px**、合计 83 px / 3 帧（`oracle-grass2/`），`field_bump` 0 px |
| 端口侧单跑（`M1001_DBG=1` 的逐帧晃动表，用来定位是哪个精灵） | 见 §1.3 的结论：屏幕上只有 (12,7)/(12,8)/(11,8) 三只，问题在 (12,7) 那只的寿命（`dbg/`、`frlg-run-*/game.log`） |

## 5. 遗留

* **晃动"离开"的收尾有一帧相位差**：真机在走路人**落地那一帧**就收掉上一格的晃动
  （§1.3 第 6b 行），端口的 `tick_grass_rustles` 在玩家的移动之前跑，所以晚一帧 ——
  就是 `field_grass` f15 那 30 px。要对齐得把这一趟挪到玩家/NPC 的移动之后（或读移动
  后的状态），那是一处帧序改动，本片没做（`field_grass` 的单帧最大值仍是 36 px，
  与 M997 基线相同）。
* **NPC 层仍然是"一整块"**：`draw_npcs` 按模板顺序画、玩家最后画，本片只把"晃动画在
  NPC 块前/后"这一位补上，没有把 NPC 自己按 `subpriority` 排、也没有改"玩家与 NPC 谁
  压谁"。两个后果写在下面：
  * **两个走路人同时压在一只晃动上的几何**（玩家站在那格草上、NPC 正好在它下一格）：
    原作的答案是"晃动在 NPC 身后、又在玩家身前"，端口的两层结构表达不了，本片按"有
    重叠的 NPC 优先"取了前者 ⇒ 那种格子里草叶不再盖住**玩家**的腿（M997 的那条规则）。
    选它的理由：本片唯一的实测（§1.3 第 5 行）要求 NPC 优先（先问玩家会把那一支判成
    `Over`，男孩又被盖住），而这种三方重合的几何在探针里一帧都没出现，没有证据做更细
    的分支。
  * 玩家与 NPC **互相**压谁仍然按老规矩（玩家最后画），原作是按名次——这不是本片范围。
* **`+4` 窗口的相位**：真机 11 个采样帧、端口 10 帧（§1.3 第 6 行），差别在出生/迈步
  那一帧算不算第一条命令的第一帧；要精确对齐得改用 `animDelayCounter` 的口径
  （M997 §5 同款遗留，仍在）。
* **`hidden` 之外的对象事件创建点没有接**：端口还有几处把 NPC 放上场
  （`CutsceneStep::Add` 的过场写法、`place_npc`、Trainer Tower 的换层、盗贼的入场），
  本片只接了原作真正的两个入口——地图加载与 `addobject`；那几处要么是室内无草、
  要么在原作里不是"创建"（`set_visible`/`setobjectxyperm`）。真要收尾得先按原作逐个
  判定。
* **连接过图与晃动**（M995 §4 另一条，未动）：原作在连接过图时玩家对象不重建、晃动
  精灵靠 `UpdateTallGrassFieldEffect` 的贴图修正跟着保留一帧；端口 `enter_map` 一律
  清空。
* **`field_grass` 仍是判决级门控**（M997 §5 第一条，未动）：它的残余差异是 field effect
  的逐精灵亚像素残留，要单开一片把 `SetSpritePosToMapCoords` 的相机账搬进端口。

## 6. 顺带普查

* 原作的 `MetatileBehavior_IsLongGrass` / `IsShortGrass` / `IsAshGrass` / `IsFootprints`
  在 FRLG 里全是 `return FALSE`（src/metatile_behavior.c），所以
  `FLDEFF_LONG_GRASS` / `FLDEFF_SHORT_GRASS` 那几条地面效果在 FRLG 是**死代码**——
  `GetGroundEffectFlags_*` 里那几个判据永远不置位。端口不需要它们，本片也没碰。
* 脚本执行器的每帧预算与声音等待都已在 M585 对齐（不重复登记）。
* BGM 曲库齐全：`sound/song_table.inc` 里 92 个 `mus_*`，端口 91 首真实曲目，只差一个
  空的 `mus_dummy`（`PlayBGM` 的 `MUS_NONE`，`crates/firered-app/src/sfx.rs` 里就是按这个
  口径实现的）。

## 7. 证据清单（都在 `/tmp/m1001/`，没有覆盖既有目录）

| 路径 | 内容 |
|---|---|
| `probe/npc_ranks.log` + `npc_ranks.lua` | 玩家站在草上与男孩同时在场的逐帧 `gObjectEvents`/`gSprites`（`subpriority`/`oam.y`/晃动 `data`）；f001-f070 是有效窗口 |
| `probe/npc_ranks2.log` + `npc_ranks2.lua` | 男孩在草里左右晃、玩家在 4 格外的 1500 帧；**本片的主证据**（§1.3 第 5 行就是 f0027-f0038） |
| `probe/npc_spawn.log` + `npc_spawn.lua` | 从城里走进 1 号道路那一帧的对象事件/晃动表：男孩的出生版晃动的生成与寿命（f0162-f0230） |
| `probe/oe_dump.log`、`walk1.log`、`shot1.log` | 对象事件/精灵结构转储、走位与单帧取样（M997 的字段口径） |
| `analyze_ranks.py` | §1.3 第 1-6b 行的表：把 `sub - 端口名次` 的直方图与男孩迈步窗口逐帧打出来（不读任何图片） |
| `oracle-run1/`、`oracle-dbg/`、`oracle-grass2/` | §4 的三次中途诊断跑（第一版改动 → 只跑草丛 → 补上"落地收 prev"） |
| `dbg/` | 只跑端口侧的 `field_grass` 驱动（`M1001_DBG` 逐帧晃动表，instrumentation 已从代码里删掉） |
| `/tmp/m997/probe/ranks.log` | §1.3 第 6b 行（真机两只 FF01 晃动在内容帧 15 少了一只）——M997 自己的探针，只读引用 |
| `shots/`（202 张）、`shots2/`（60 张） | 前一位同事留的逐帧 PNG（本片没有用；数字证据走日志与 `oracle/shots` 的 PIL 读数） |
| `oracle/`、`content/`、`playthrough/` | §4 的三道门控证据 |
| `/tmp/m995/agent/probe8.log` | §1.3 第 8 行（台阶落地那只出生版晃动）——M995 自己的探针，只读引用 |
