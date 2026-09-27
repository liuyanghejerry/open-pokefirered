# M1002 — `field_grass` 剩下 3 帧的相位账（收进精确表）

日期：2026-09-28。M1001 收完草丛晃动的 NPC 侧两条遗留之后，`field_grass` 的 40 帧
里还剩 3 帧有差异（f09 17 px、f15 30 px、f33 36 px，合计 83 px）。本片把这 3 帧
收成 **逐帧 0 px**，并把这张场景从判决级挪进 `SEQUENCE_EXACT_SCENES`。

两处根因都是**一帧的相位账**，都不是新的名次/图层规则：

1. **晃动 `+4` 窗口少一帧**（f09、f33）：`UpdateGrassFieldEffectSubpriority` 读的是
   `animCmdIndex == 0 ? 4 : 0`，而精灵回调跑在 `AnimateSprite` **推进之前**
   （src/sprite.c:256-268）——计数器排空的那一帧，回调读到的 `animCmdIndex` 还是 0。
   于是 `+4` 覆盖的是**十一**帧（端口 `frame` 计数 0..10），不是十帧。旧口径在
   `< 10` 处截断：走路人踩进草格的那一格上，草叶早一帧顶到人身前，`f09`/`f33`
   各差十几到三十几个像素。
2. **晃动"主人那一半"跑在步之前**（f15）：`previousCoords` 的收拢与 `data[7]` 在
   原作里是**精灵回调**的一部分，`AnimateSprites` 先让对象事件（精灵号小的）动、
   后跑场地效果（建在数组末尾的），所以它读的是**这一帧的步刚写好**的坐标。端口
   原来把整趟 tick 放在走路人的步之前，走路人**落地那一帧**收不掉上一格的晃动，
   晚一帧 —— 就是真机 f15 那 30 px（M1001 §5 记的遗留）。

## 1. 原作依据与实测

### 1.0 探针：把 oracle 自己的 ROM 磁带逐帧重放

`/tmp/m1002/probe/grass_probe.lua`（只读；mGBA headless）把 oracle 的
`field_grass` ROM 磁带**原样**重放（`load route1_grass.ss1` → `wait 48` →
DOWN 的按键读帧 → 40 张 shot，两个 LEFT tap 的位置与 `visual_oracle.py` 的
`rom_field_grass_scene_lines` 一致），每一帧做三件事：

* `emu:screenshot()` 写一张 PNG —— 与 oracle 的 `rom_field_grass_f*.png`
  **40/40 逐字节相等**（`/tmp/m1002/align.py`），所以日志里的 `shot fNN` 与
  oracle 的逐帧表索引一一对应，不需要任何对齐猜测；
* 读对象事件（`0x02036E38`，步长 0x24：`currentCoords` +0x10/+0x12、
  `previousCoords` +0x14/+0x16、`spriteId` +0x04、`previousElevation` +0x0B 高半字节、
  `fixedPriority` +0x03 第 2 位）与精灵数组（`gSprites` = `0x0202063C`，步长 0x44：
  `oam.y` +0x00、`pos` +0x20/+0x22、`animNum` +0x2A、`animCmdIndex` +0x2B、
  `animDelayCounter`(低 6 位)/`animPaused`(第 6 位) +0x2C、`data[0..7]` +0x2E、
  `inUse` +0x3E、`subpriority` +0x43、`oam` 的 tileNum/priority +0x08）；
* 读**硬件 OAM**（`0x07000000`，128 条 × 8 字节）：每条 `attr0` 的 y、`attr1` 的 x、
  `attr2` 的 tileNum —— 这是 PPU 真正画的那份顺序与坐标。

### 1.1 表面：一帧的相位账，不是名次账

f09 / f15 / f33 三帧的差异像素全部落在**晃动那 16x16 框**里，两侧都是草色，只是
「谁盖住谁」不同（f09/f33）或「这一格里还有没有那只精灵」不同（f15）。用晃动图里
**只此一份**的颜色 `(184,248,136)`（`TALL_GRASS_PALETTE` 的 index 1；地图的
tileset 调色板里没有它，`/tmp/m1002/rustlemask.py` 的对比）当标记，能直接把
「这一帧的草叶画在哪、露出来多少」读出来：

| 帧 | ROM 侧 `(184,248,136)` 像素 | 端口侧 | 说明 |
|---|---|---|---|
| f08 | 0 | 0 | 两侧的草叶都被走路人的身体盖住（图片是图 1，本来没有这个颜色） |
| f09 | 19 | 36 | 同一张图 2、同一个位置：ROM 的 36 个里有 17 个被走路人盖住 ⇒ **ROM 的走路人在前**，端口的草叶在前 |
| f10 | 36 | 36 | 两侧都在前（0 px） |

`/tmp/m1002/epix.py` 打印了这三帧的像素坐标；f09 的 36 个里，ROM 的 19 个是它的
**真子集**（`R ⊂ O`），缺的那 17 个正是 `diff_pixels` 的那 17 个（`/tmp/m1002/dev-base/`
的 diff 表：ROM 侧是走路人的黑/蓝/肤色，端口侧是 `(184,248,136)`）。

f15 是另一半：ROM 的**上一格**（12,7）那只晃动在 f14 之后的**屏幕**上就不见了，
端口还在画。`/tmp/m1002/rustlemask.py`（把「非 16 周期」的像素当精灵像素）在
f13/f14 两侧完全一致，f15 起 ROM 侧那一块消失、端口侧留到 f16。

### 1.2 真机侧的实测表

`/tmp/m1002/probe/rom_grass.log`（解析后的表 `/tmp/m1002/rom_table.txt`）；
内容帧编号与端口自己的 `frame` 计数**逐帧相等**（见 §1.3），所以两边的表可以直接
并排读。

| # | 项目 | 实测 | 证据 |
|---|---|---|---|
| 1 | 步进版晃动（12,8）的 `+4` | 端口的 frame 2..10（f00-f08）都有（`sub=139` 对走路人 136），frame 11（f09）起没有（`sub=135`）⇒ 窗口覆盖 0..10，**十一帧**（创建帧与第 1 帧在窗口之外，没采到） | `rom_grass.log` f00-f09；`data[7]` 全文见 `/tmp/m1002/rom_table.txt` |
| 2 | 步进版晃动（11,8）的 `+4` | 同样：frame 0..10 有（f23-f32，其中 frame 1 被磁带的 `wait 1` 跳过），frame 11（f33）没有 | 同上 f23-f33 |
| 3 | 出生版晃动（12,7）从不吃 `+4` | 全程 `sub=137`（= 基准 137，`data[7]` 见下） | 同上 f00-f13 |
| 4 | `+4` 与图片相位的关系 | f08 的读数是 `cmd=1`（图 2）**配** `sub=139` —— 同 M1001 §1.3 第 6 行那句 "更新跑在动画推进之前"（M1001 在同类探针上数到的也正是 11 个带 `+4` 的采样帧） | 同上 f08、f32 |
| 5 | 出生版（12,7）的 `data[7]` 与寿命 | 走路人从 (12,7) 往南迈步：f00-f12 `data[7]=0`（`prev` 指着这一格）；**f13** `cur=prev=(12,8)`、`data[7]=1`；**f14** 精灵从数组里消失 | 同上 f00-f14 |
| 6 | 那只精灵在**屏幕**上的最后两帧 | 硬件 OAM f13/f14 仍有它（`tnum=26`，y=56），f15 起没有 ⇒ 屏幕比数组晚一帧 | 同上 f13-f15 的 `oam` 行 |
| 7 | 排序：屏幕用的是**上一帧**的名次 | f09 的 OAM 顺序 = [走路人, (12,7), (12,8)]，正是 f08 的名次（136/137/139）升序；f10 的 OAM = [(12,8), 走路人, (12,7)]，正是 f09 的（135/136/137）；f33 的 OAM = [(12,8), 走路人, (11,8)]，正是 f32 的（135/136/139） | 同上 f08-f10、f32-f33 的 `oam` 行 |
| 8 | 双方 `frame` 计数逐帧相等 | 端口 f00 的 (12,8) 晃动 `frame=2`、ROM 同一帧 `dly=7`（= 创建后 2 帧）；端口 f23 的 (11,8) 晃动 `frame=0`、ROM 同一帧 `dly=9` | `/tmp/m1002/dbg/port_dbg.log`（端口侧探针）与 `rom_grass.log` |
| 9 | 端口的**画面**用的是它上一帧的状态 | `M1002DRAW` 逐帧打印画面用的 `frame`/图层/框：capture f09 画的是 `frame=10`、`cam_y=51`、框顶 77 —— 与 PNG 里量到的草叶位置（77）一致 | `/tmp/m1002/dbg/port_dbg.log`、`/tmp/m1002/epix.py` |

第 7、9 两条合起来就是本片的相位账：**oracle 的磁带让"端口的第 N 帧状态"对上
"ROM 的第 N 帧状态"（第 8 条），而 ROM 的屏幕画的是它上一帧的状态（第 6、7 条）——
端口的画面用的又正好是它自己上一帧的状态（第 9 条），所以两边逐帧的"画面 = 哪一帧
状态"完全对齐**。既然对齐了，剩下的差异就是**同一条状态上，两端的规则不同**：

* f09：那条状态里的晃动计数器是 **10**（端口侧画面用的 `frame`，`M1002DRAW` 打的
  就是 10）。ROM 在这一条状态上把草叶画在走路人**身后**（它的回调在这一帧读到的
  `animCmdIndex` 仍是 0 ⇒ 吃 `+4`，`sub=139 > 136`），端口画在**身前**
  （`frame < 10` 不成立 ⇒ 不吃）。**`+4` 的窗口少一帧。**
* f33：同一条状态上的 (11,8) 晃动，`frame=10` —— 与 f09 完全同型。
* f15：ROM 侧屏幕用的状态是"出生版晃动已死"，端口侧的那条状态里它**还在**
  （`flag=true` 但还没到 `data[7] && animEnded` 的判定）—— 因为端口把"主人那一半"
  放在步之前算，落地那一帧读到的还是 `moving`。**主人那一半晚一帧。**

### 1.3 两条改动各修哪一帧（同一份磁带、同一台端口，逐帧量）

| 跑法 | f09 | f15 | f33 | 合计 |
|---|---|---|---|---|
| 改前（M1001 的终点） | 17 | 30 | 36 | 83 px |
| 只把主人那一半挪到步之后（`+4` 窗口仍是 `< 10`） | 17 | **0** | 36 | 53 px |
| 两处都改（`<= 10` + 主人那一半后移） | **0** | **0** | **0** | **0 px** |

（`/tmp/m1002/dev-base.log`、`/tmp/m1002/devB.log`、`/tmp/m1002/dev-fix1.log`；
逐帧表见 §3。）改动与帧号的对应就这样钉住：`f15 ← owner 那一半`，`f09/f33 ← +4 窗口`。

## 2. 端口改动（都在 `crates/firered-app/src/game.rs`）

| 位置 | 改动 |
|---|---|
| `:33000`-`:33021` `rustle_subpriority` | `offset = animCmdIndex == 0 ? 4 : 0` 的窗口从 `r.frame < GRASS_RUSTLE_FRAMES`（十帧）改成 `<=`（**十一帧**）。注释写清：精灵回调跑在 `AnimateSprite` 之前（src/sprite.c:256-268），计数器排空那一帧回调读到的 `animCmdIndex` 还是 0（真机 f0037 = `cmd=1` 配 `sub=127+4`） |
| `:28578`-`:28598` `rustle_owner_state`（新） | 抽出"主人这一帧长什么样"：`tile` / `present`（`TryGetObjectEventIdByLocalIdAndMap` 的答案）/ `moving`，玩家与 NPC 各一条 |
| `:28600`-`:28658` `tick_grass_rustles` | 只留**精灵自己的钟**与两条不需要坐标的停法：①对象事件不在了、②格子不再是高草、③`data[7] && animEnded`（`frame += 1` 仍在这一趟，所以出生那一帧仍然画图 1：`frame` 的相位没动） |
| `:28659`-`:28694` `tick_grass_rustle_owners`（新） | 另一半：`previousCoords` 的收拢（`ShiftStillObjectEventCoords`）、`owner_cur`/`owner_prev` 的跟账、`data[7]` 的置起。文档注释写清它必须跑在走路人移动之后（`AnimateSprites` 的对象事件先于场地效果） |
| `:78837` 帧循环 | 新的一趟 `self.tick_grass_rustle_owners();` 挂在**玩家这一步处理完**之后（`tick_npcs` 早就在帧首跑过、NPC 也动完了），在 eye-contact 之前 |

没有动 `SortSprites` 那套名次模型（`subpriority_row_term` / `walker_subpriority` /
`rustle_rank` / `rustle_layer` 一行未改）：本片量到的是**相位**，名次规则自
M997/M1001 起就是对的。

`scripts/visual_oracle.py`：

* `SEQUENCE_EXACT_SCENES` 加上 `field_grass`（原来的那段"特意不在这张表里"的注释
  改写成"M1002 起在这张表里"+ 两处相位账的来龙去脉）；
* `SCENE_GRASS_FRAMES` 上方的注释同步（原来写"`SEQUENCE_EXACT_SCENES` 先不挂"）。

## 3. 逐帧表（改前 / 改后）

`field_grass` 40 帧、`diff_stats` 的逐帧 `diff_pixels`（偏移全部 `[0,0]`）：

| 帧 | 改前 | 只改 owner | 改后 | | 帧 | 改前 | 只改 owner | 改后 |
|---|---|---|---|---|---|---|---|---|
| f00 | 0 | 0 | **0** | | f20 | 0 | 0 | **0** |
| f01 | 0 | 0 | **0** | | f21 | 0 | 0 | **0** |
| f02 | 0 | 0 | **0** | | f22 | 0 | 0 | **0** |
| f03 | 0 | 0 | **0** | | f23 | 0 | 0 | **0** |
| f04 | 0 | 0 | **0** | | f24 | 0 | 0 | **0** |
| f05 | 0 | 0 | **0** | | f25 | 0 | 0 | **0** |
| f06 | 0 | 0 | **0** | | f26 | 0 | 0 | **0** |
| f07 | 0 | 0 | **0** | | f27 | 0 | 0 | **0** |
| f08 | 0 | 0 | **0** | | f28 | 0 | 0 | **0** |
| f09 | 17 | 17 | **0** | | f29 | 0 | 0 | **0** |
| f10 | 0 | 0 | **0** | | f30 | 0 | 0 | **0** |
| f11 | 0 | 0 | **0** | | f31 | 0 | 0 | **0** |
| f12 | 0 | 0 | **0** | | f32 | 0 | 0 | **0** |
| f13 | 0 | 0 | **0** | | f33 | 36 | 36 | **0** |
| f14 | 0 | 0 | **0** | | f34 | 0 | 0 | **0** |
| f15 | 30 | **0** | **0** | | f35 | 0 | 0 | **0** |
| f16 | 0 | 0 | **0** | | f36 | 0 | 0 | **0** |
| f17 | 0 | 0 | **0** | | f37 | 0 | 0 | **0** |
| f18 | 0 | 0 | **0** | | f38 | 0 | 0 | **0** |
| f19 | 0 | 0 | **0** | | f39 | 0 | 0 | **0** |

合计：改前 **83 px / 3 帧**、单帧最大 36 px；改后 **0 px / 40 帧**（`/tmp/m1002/dev-fix1.log`）。

单测（`cargo test -p firered-app --lib`：**1461 passed / 0 failed / 10 ignored**，
基线 1460 ＋ 1 条新测试；另有 3 条按新口径改写）：

| 测试 | 状态 | 钉住的东西 |
|---|---|---|
| `a_rustle_on_the_tile_a_step_left_goes_the_frame_after_the_landing`（新） | — | §1.2 第 5/6 行那一支的**绝对帧号**：出生版晃动的 `data[7]` 在**落地那一帧**（这一步的第 16 帧）置起、精灵在**下一帧**消失。把主人那一半挪回步之前，这条立刻红（实测：`left: Some(17)` 对 `right: Some(16)`） |
| `the_rustle_carries_the_four_point_offset_on_its_first_command_only`（改） | 旧断言"十帧后就没有 `+4`" | 现在钉**十一帧**：`GRASS_RUSTLE_FRAMES` 帧后仍带 `+4`（计数器排空那一帧回调读到的还是 `animCmdIndex == 0`），再一帧才没有 |
| `the_rustle_ranks_against_the_walker_frame_by_frame`（改） | 旧断言 (12,8) 的 `+4` 到内容帧 9、(11,8) 到 35、出生版活到内容帧 16 | 三条各挪一帧：(12,8) 到 10、(11,8) 到 36、出生版活到 15（下一帧停）—— 后一条是 owner 那一半后移的结果 |
| `the_rustle_stops_once_the_walker_has_left_and_the_shake_is_over`（改） | 旧断言"离开那一格的当帧还没有 `data[7]`" | 落地那一帧就有（`ShiftStillObjectEventCoords` 跑在 `UpdateMovementNormal` 里），注释写明 M1002 的相位改动 |

## 4. 门控

（四道门，mGBA 驱动的三道**串行**跑；没有跑 `scripts/battery.sh`——那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1461 passed / 0 failed / 10 ignored**（基线 1460 ＋ 1 条新测试；另改写 3 条） | — |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** | — |
| 视觉 oracle（全 **72** 场景，严格） | **72/72 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（715.0 s）；`field_grass` **0 px / 0.0%**、40 帧**逐帧 0**（`SEQUENCE_EXACT_SCENES` 的 `require` 直接钉这一条）；唯一还有差异的场景是 `summary_flip` **25 px / 0.0651%**（与 M1001 基线同一个数字，本片没碰摘要画面） | `/tmp/m1002/oracle-run/report.json`、`/tmp/m1002/oracle-run.log` |
| 内容回归 | **37/37 pass**（50.97 s；`results` 全 `status: pass`） | `/tmp/m1002/content/report.json`、`/tmp/m1002/content.log` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑；`battles: 459`、`whiteouts: 8`、`wall_seconds: 1054.1 s` —— 与 M1001 的 459/8/1055.8 s 一致，说明端口时序/RNG 未受影响） | `/tmp/m1002/playthrough/first-clear-report.json`、`/tmp/m1002/playthrough.log` |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，40 分 12 秒**（证据 `/tmp/m1002/battery/`，日志 `/tmp/m1002/battery-run.log`）—— app_tests 1461 passed / 0 failed / 10 ignored（47s）、data_tests 313（2s）、web_check、content 37/37（51s）、oracle **72 场景严格**（731s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，**`field_grass` 0 px / worst frame 0、`field_bump` 0 px**）、playthrough 13/13（1056s，459 战 / 8 白屏）、field_move（314s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1002/battery-run.log` |

## 5. 遗留

* **`field_grass` 的 40 帧虽然 0 px，但那 1 px 的"逐精灵亚像素残留"并没有被解释
  掉**：M997 §5 记的那套 `SetSpritePosToMapCoords` / `gFieldCamera` 账在这 40 帧里
  没有露面（两端的草叶框逐帧相等：`/tmp/m1002/epix.py` 的像素坐标把 ROM 的画面
  反解到同一个框顶）。也就是说，本片收掉的是**相位**，不是那套账；将来若做
  "走路中晃动与格子差 1 px"的场景，仍要单独复现它。
* **端口仍然没有"整个画面晚一帧"的那套管线**：真机的 OAM 在 VBlank 里 DMA，
  屏幕画的是上一帧的状态（§1.2 第 6/7 行）。oracle 的磁带把这件事对齐掉了，
  所以本片不需要它；但**任何**将来要按"逻辑帧"对齐的探针/场景都要知道这条。
* **`+4` 的十一帧只在"计数器从 9 递减到 0 再翻"的常态下等于 `frame <= 10`**：
  真机那边这个窗口是"回调看到 `animCmdIndex == 0`"的那些帧，若哪天端口的
  `frame` 与动画计数器脱钩（例如中途 `SeekSpriteAnim`），这条要跟着重算。
* **NPC 那一半的相位没有单独的场景**：本片只改了共用的一趟 tick；NPC 的晃动
  （M1001 的 `BehindNpcs`）在 `npc_ranks2` 那类探针里仍是同一套模型，但没有
  逐帧像素门控。

## 6. 证据清单（都在 `/tmp/m1002/`）

| 路径 | 内容 |
|---|---|
| `probe/grass_probe.lua` + `probe/rom_grass.log` + `probe/rom_f*.png` | §1.2 的**主证据**：oracle 磁带的逐帧重放（40 张 PNG 与 oracle 的 ROM shot 逐字节相等）、对象事件/精灵/硬件 OAM 的逐帧读数 |
| `rom_table.txt` | 上面那份日志解析成的表（对象事件坐标、每只晃动的 `sub`/`oam`/`cmd`/`dly`/`data[7]`） |
| `dbg/port_dbg.log` 里的 `M1002DRAW` 行（`port_dbg.py` 驱动的端口侧绘制探针） | §1.2 第 9 行：端口画面用的 `frame`/图层/框（同一份日志里还有 `M1002` 行的逐帧晃动表） |
| `dbg/port_dbg.log` | 端口侧的逐帧晃动表（`port_dbg.py` 驱动，`M1002_DBG` instrumentation 已从代码里删掉） |
| `epix.py`、`rustlemask.py`、`devmask.py`、`timeline.py`、`analyze_diff.py`、`rows.py`、`crossmatch.py`、`mapshift.py`、`align.py` | 纯数字分析（PIL 差分、调色板分类、逐帧颜色码、跨帧匹配）；**没有**ReadMediaFile，也没有肉眼看图 |
| `dev-base.log` / `devB.log` / `dev-fix1.log` | §1.3 与 §3 的三次逐帧表（改前 / 只改 owner / 两处都改） |
| `dev-base/`、`devB/`、`dev-fix1/` | 三次跑的 PNG（`shots/`，ROM 与端口两侧） |
| `frames_before_after.txt` | §3 那张表的原始输出 |
| `dev-final.log` | 收尾（只剩注释改动之后）再跑一次的端口侧确认：40 帧仍 0 px |
| `oracle-run/` + `oracle-run.log` | §4 的全 72 场景严格跑（含 `shots/`、`report.json`） |
| `content/`、`playthrough/` | §4 的另两道门控 |
| `dev.py`、`port_dbg.py` | 本片的两个回路（单场景重跑 / 端口侧 instrumentation 驱动） |

`/tmp/m997/probe/ranks.log`、`/tmp/m1001/probe/npc_ranks2.log` 等 M997/M1001 自己的
探针只作只读引用（§1.2 里提到 `+4` 与 `cmd` 的关系那一条）。
