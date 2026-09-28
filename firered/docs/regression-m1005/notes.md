# M1005 — 送出场整条 **161 帧逐帧门控**（271 → 0 px：托盘精灵的混合对象 + 白爆发粒子的时钟）

日期：2026-09-28。送出场（每场对战都会看到的那段：球在训练家手里 → 抛出 → 落地释放 →
精灵显形 → 血条框落位）此前只有一张**定格帧**门控（`battle_sendout`，t≈123 那一帧，
0 px），整条时间线的中间帧是一套 **parked 探针**：M963–M967 把它从 53848 px 收到
**271 px（0.1432%）**，两块残差（f0..f78 的 45 px、f79..f93 的 226 px）写进了
`battle.rs` 的注释里，等下一片。本片把最后两块**收掉**，并把那条探针登记成正式场景
`battle_throw`（整条时间线、逐帧 0 px → 挂 `SEQUENCE_EXACT_SCENES`）。

## 1. 场景设计

### 1.0 送出场的时间线与窗口

`SEND_OUT_LEN` = 160（这个钟的 t=0 是送出自己的第一帧，"Go! \<mon\>!" 的框落下的那一帧
之后的第 66 帧）。五拍：

| 拍 | 秒表（本场景的帧号） | 画面 |
|---|---|---|
| 球在手 | f000..f033 | 训练家立绘从右边走出去，手里那颗球还没出手；托盘（六只球 + 条）在这一段淡出 |
| 抛出 | f034 | 球离手（(48,70)），立绘继续走出屏幕 |
| 落地 / 释放 | f077..f080 | 球落到精灵的落点、停住，开口；白爆发的粒子从 f079 起一颗一颗冒出来 |
| 显形 | f093..f117 | 九帧全屏白闪（f093..f101 平台段）之后，剪影从粉混到本色（16 帧） |
| 血条框落位 | f094..f117 | 两只 128×32 的框滑进来并停住（f094 是 §1.3 那一帧重复帧，框从 f095 起动） |
| （尾巴）暗场 / 换窗 / 旁白 | f123..f160 | M925 的四步暗场、M927 的换窗与 `gText_ForPetesSake` 的头几个字 |

**窗口取整条 161 帧（f000..f160）**，理由三条：

1. 任务书点名的五拍本身跨 f000..f117（118 帧）—— 40–80 帧的窗口装不下，而"裁窗口"
   正是本片要避免的事（裁掉的那一段里就有 226 px 里的 55 px）；
2. 尾巴（f119..f160）与五拍是**同一段时间线**，M925/M927 的暗场与换窗至今没有逐帧
   门控（`battle_sendout` 只钉 t≈123 那一帧）；
3. 代价对这一场是**常数**：ROM 侧一次 prologue（约 1.5k 帧，十二次 A）加每帧一张
   `shot`，端口侧一套完整对战加每帧一张 `capture_frame` —— 加长只是多几十张 PNG
   （整场 77 s，其中 setup 占大头）。

### 1.1 两侧的驱动（都是现成的，能复用就复用）

* **ROM 侧** `rom_battle_throw_scene_lines`：`battle_oaks_lab_rival.ss1`（大木研究所
  (10,5) 的自由态）+ `hold DOWN 32 / LEFT 64 / DOWN 16` 走进对战行 + **十二次 A**
  把问候、对手的送出、"Go! CHARMANDER!" 依次翻过去，然后
  `wait SCENE_THROW_ROM_WAIT + SCENE_THROW_FIRST`（= 143）加 **161 张逐帧 shot**。
  这个 `143` 是 M921 §2 的重量：送出自己的 t=0 落在**绝对 21703 帧**（M914 当年的
  21740 / `wait 179` 是两帧领先的旧读数），prologue 结束在绝对 21560 帧。
  本片只把窗口的**起点**从 t=34 挪到 t=0（`SCENE_THROW_FIRST`），栅格一帧没动。
* **端口侧** `rust_enter_rival_battle(..., capture_throw=True)`：
  `rust_walk_into_rival_battle` 的注入（两个 var + 走到 (6,8) 的对战行）+ 真实输入
  把开场告白页到 "Go! CHARMANDER!"，然后 `walk_to` 自己的 t 钟、一次一帧
  `capture_frame`。一个 `dump` 都不读（两端都只有输入与截图）。

### 1.2 相位怎么对齐：端口的 `sendout_t` 比 capture 索引大 1

这张场景的驱动本来就用着一条约定（M420/M916/M921）：端口的送出自己的钟 `t=0` 是
"Go!" 那一 A 之后 **66 帧**，所以 `walk_to(k)` 之后 `capture_frame` 画的是 `sendout_t` 的
哪一个值，必须**量**而不是推。本片的探针
（`/tmp/m1005/probe/sendout_t.py`，在每一张 capture 之前读 `st['battle']['sendout']`）：

```
i= 84 clock= 84 sendout=85     …     i= 93 clock= 93 sendout= 94
i= 94 clock= 94 sendout=95     …     i= 99 clock= 99 sendout=100
```

**capture i 画的是 `sendout_t = i + 1`**（探针存下的 PNG 与 oracle 自己的
`ours_battle_throw_fNN.png` 逐字节相同，见 §6 的证据清单）。这条偏移是
`SEND_OUT_DISPLAY_HOLD`（= 95，见 §2.2）的来历：ROM 的 f93/f94 对应的正是端口的
`t=94` / `t=95`。

端口的其它 sprite 动画（球的位置与开口、现身爬升与缩放、两只血条框、暗场）本来就是
照 ROM 的**显示帧**定标的（`SEND_OUT_*` 那一堆常量），所以它们不需要这条偏移；只有
白爆发的粒子是按 ROM 的**代码**定标的，于是只有它踩到这条（§2.2）。

### 1.3 顺带量到的两条"重复帧"

ROM 的 **f93 与 f94 逐字节相同**（本片重量，两次独立运行都是），**f77 与 f78** 也一样。
后者在画面上不可见（那两帧里唯一会动的是球，而球的位置从 f75 起就被消息框的顶边盖住，
M970），前者正是 §2.2 那块 226 px 的来源。M965 的精灵表探针（`sprdump`）读出 f93→f94
之间每个精灵的 x/y、x2/y2、回调与不可见位都没变，而任务驱动的血条滑入恰好从那一帧
开始 —— 成因**只有猜测**（血条那次图形加载超了一帧，正好是 `SEND_OUT_BOX_IN` 待的地方；
f77/f78 那一对则正好是球的开口帧要加载新图的时候），这条写进 §5。

## 2. 逐帧表（改前 / 改后）

### 2.0 总表

| 段 | 帧数 | 改前 | 改后 |
|---|---|---|---|
| f000..f007 | 8 | 0 | 0 |
| **f008..f024** | 17 | **45** | **0** |
| f025..f078 | 54 | 0 | 0 |
| f079..f086 | 8 | 0 | 0 |
| **f087..f093** | 7 | **226** | **0** |
| f094..f118 | 25 | 0 | 0 |
| f119..f160 | 42 | 0 | 0 |
| **整段 f000..f160** | **161** | **271（0.1432%）** | **0（0.0%）** |

改前非零的十二帧（`/tmp/m1005/before-full/report.json`，与 M967 §3 的 271 px 逐帧一致）：

```
f008 17  f009  6  f016 12  f017  1  f024  9     ← 2.1：托盘精灵的混合对象（45 px）
f087  2  f088 14  f089 27  f090 36  f091 43
f092 49  f093 55                                 ← 2.2：白爆发粒子的时钟（226 px）
```

改后**每一帧 0 px**（`/tmp/m1005/dev1/report.json`、`/tmp/m1005/oracle/report.json`）。
最差帧从 f93（55 px）变成 f000（0 px）。

三次**独立运行**（`/tmp/m1005/fix2`、`dev1`、`dev2`，各自重建 savestate、各自跑一遍
ROM 与端口）的 161 张 ROM shot 与 161 张端口 capture **逐字节相同** —— 这张场景没有
"相位"要凑（两侧的钟都是定标的），差异就是差异。`dev2` 是**最终源码**（`dev1` 之后只
多了一个空行）上重跑的那一次，它重跑出来的 322 张帧与 §4 那次全量 oracle **逐字节相同**
（比对见 §6）—— 所以全量那一跑的证据适用于最终树。

### 2.1 那 45 px：托盘那六个球精灵压在**立绘**上（混合对象错了）

差异像素全在 y 88..95、x 7..55 —— **玩家侧托盘的球精灵**（`160 + 10*slot + x2`，
y = 92±4）。托盘在送出的 t=0 开始淡出（`Task_HidePartyStatusSummary`），六个球从
右往左滑出去；这一段它们的路径正好跨过**正在走出去的训练家立绘**
（`TRAINER_BACK_PIC_X/Y` = (48,48)，64×64，t=8 时 `x2 = -19` ⇒ 覆盖 x −3..61、y 48..112）。

逐像素（fix2 的证据里这些像素已经相等）：

| 帧 | 像素 | ROM | 端口（改前） | 端口（改后） |
|---|---|---|---|---|
| f008 | (50, 89) | (248, 248, 248) | (184, 184, 184) | (248, 248, 248) |
| f008 | (50, 88) | (112, 112, 128) | (72, 64, 72) | (112, 112, 128) |
| f008 | (52, 91) | (112, 104, 128) | (48, 48, 64) | (112, 104, 128) |
| f024 | (17, 90) | (200, 200, 200) | (56, 56, 112) | (200, 200, 200) |
| f024 | (11, 92) | (200, 200, 208) | (16, 16, 16) | (200, 200, 208) |

**原作规则**：托盘的精灵是 `ST_OAM_OBJ_BLEND`（src/battle_interface.c:1272-1274），
而它的 `BLDCNT` 是 `SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT2_ALL | BLDCNT_EFFECT_BLEND)`
（:1266）—— 2nd target 是**所有层**。半透明 OBJ 像素的 2nd target 是该像素下面
**优先级最高的 BG**（OBJ 层整体只有一层，绝不会是下面另一只精灵），所以球压着立绘时，
它混的是立绘**底下那片场地**。

端口原来的 `blend_pixel` 拿的是**整帧缓冲**里的那个像素 —— 而托盘画在精灵之后，
那里已经写着立绘了，于是同样的球美术混出 (72,64,72) 而不是 (112,112,128)。
M966 §5 已经定性过（"要修得给端口做 OBJ 对 BG 的分层"），本片做掉：见 §3.1。

### 2.2 那 226 px：白爆发粒子的**时钟**（两块，缺一不可）

差异像素全是球口那一圈粒子（白 (248,248,248) / 橙 (248,168,0)）与它们没盖住时露出来的
粉色剪影 (248,176,240)，位置 x 57..87、y 101..112。它由**两块**组成：

**(a) 锚点**：`AnimateBallOpenParticles` 在释放的回调里建任务，任务的**第一次运行**
（`RunTasks` 排在 `AnimateSprites` 之后，src/battle_main.c:1449/1453）里
`PokeBallOpenParticleAnimation` 造出 0 号粒子 —— 也就是"释放的下一帧"。
端口的钟里那是 **`SEND_OUT_RELEASE`（80）**；旧代码传的是 `SEND_OUT_RELEASE + 1`（81），
整整晚一帧。

**(b) 停帧**：ROM 的机器在 f93/f94 把**整层精灵**压住一帧（§1.3 的逐字节相同），粒子的
那一格因此没有走 —— 端口的钟里这对应 **`SEND_OUT_DISPLAY_HOLD`（95）：t≥95 的绘制用
`t-1`**（`sendout_sprite_clock`）。

两块的作用可以从中间态看出来（本片的 dev 表）：

| | 锚点 | 停帧 | f087..f092 | f093 | f094..f118 | 整段 |
|---|---|---|---|---|---|---|
| 改前 | `+1`（81） | 无 | 171 px | 55 | 0 | 271 |
| 只做 (a)（M965/M971 量过） | 80 | 无 | 0 | 0 | **1745** | — |
| 只做 (b) 但阈值早一帧（`/tmp/m1005/fix1`） | 80 | t≥94 | 0 | **55** | 0 | 55 |
| **本片（a+b）** | **80** | **t≥95** | **0** | **0** | **0** | **0** |

`fix1` 那一行是 §1.2 那条偏移的实证：停帧阈值写成 94 时，恰好剩下 f93 那一帧差一格
（1 px 的格子，55 px 的账）。

> 关于"要不要把停帧建模出来"：M965 当年量到了它（两次运行、精灵表探针），但没落地 ——
> 理由是**成因**只在 ROM 代码层面存疑，怕"硬凑"。本片落地的依据是：这不是拟合像素，
> 而是**照机器的时序**（M963 以来的同一套做法）—— ROM 自己的两帧逐字节相同，是一台
> 机器的实测行为；端口的其它 sprite 动画本来就按显示帧定标、已经带着这一跳，只有
> 粒子这一条是按代码定标的。两块合起来之后，粒子**可见的每一帧**（f79..f118）都是 0 px；
> 成因仍写在 §5 里留给以后。

## 3. 端口改动

### 3.1 `crates/firered-app/src/battle.rs` / `double_battle.rs`

| 位置 | 改动 |
|---|---|
| `battle.rs:1453`-`:1477`（新） | `SEND_OUT_DISPLAY_HOLD = 95`：那一帧"机器重复的显示帧"在**本钟**里的位置，含它的实测依据（f93/f94 逐字节相同、精灵表探针、M965/M971 的分段数字）与"本钟比 ROM 帧号大 1"的来历 |
| `battle.rs:1482`（新）`sendout_sprite_clock(t)` | 停帧本身：`t >= SEND_OUT_DISPLAY_HOLD` 时用 `t - 1` |
| `battle.rs:16186`-`:16213` 白爆发粒子的调用 | 锚点 `SEND_OUT_RELEASE + 1` → `SEND_OUT_RELEASE`，钟走 `sendout_sprite_clock(t)` |
| `battle.rs:15762`-`:15779`（新）`tray_under` | 在**精灵那一趟之前**（场地/白闪/两个淡入淡出都已完成、`darken_play_area` 之后）给托盘留一份 BG 快照；只在"托盘真的在混"（`1..16` 的权重）时才 clone —— 一次淡出 32 帧，其余帧零成本 |
| `battle.rs:16378` 托盘的调用 | `draw_party_tray(fb, tray, side, tray_under.as_deref())` |
| `battle.rs:17022` `draw_party_tray` | 多一个 `under: Option<&[u8]>` 参数 |
| `battle.rs:17143`-`:17180` `blend_pixel` | 混合的目标改成"`under` 有就用它、没有就用帧缓冲"，并把这条例（2nd target = BG）写在文档注释里 |
| `double_battle.rs:8611` | 传 `None`（旧的混合对象）：双打那份没有场景覆盖，见 §5 |

`blend_pixel` 只有托盘这两个调用点（条 + 球），算术（`expand5` / `blend_alpha` 的截断
8 位）一个字没动 —— 那部分是对着 ROM 自己的托盘像素解出来的（见 `blend_pixel` 的文档
注释），本片只换了它读谁当 2nd target。

### 3.2 单测

| 测试 | 钉住的东西 |
|---|---|
| `party_tray_blends_with_the_background_not_the_sprite_layer`（新，`battle.rs:33990`） | 在托盘会画到的一个像素上先放一个"精灵"色、再给 `under` 一份纯场地的缓冲：结果必须与"托盘画在裸场地上"**逐字节相同**；同时断言"用帧缓冲混"（改前的做法）**不同** —— 后者保证这条测试真的会咬人 |
| `the_bursts_particles_hold_the_frame_the_roms_machine_repeats`（新，`battle.rs:34668`） | 锚点（`SEND_OUT_BALL_OPEN` 那一帧球口是空的、`SEND_OUT_RELEASE` 那一帧 0 号粒子就在）+ 停帧（`sendout_sprite_clock(94) == 94`、`(95) == 94`、`(96) == 95`，两帧的**像素**完全相同，而 94 与 93、96 与 95 各自不同 —— 停帧是停帧，不是停表） |

### 3.3 `scripts/visual_oracle.py`

* 新场景 `battle_throw`（把 parked 的那条登记进来）：`SCENE_THROW_FIRST = 0`、
  `SCENE_THROW_FRAMES = 161`、`SCENE_THROW_ROM_WAIT = 143`（§1.0/§1.1）；
* `rom_battle_throw_scene_lines` 的 `wait` 由"写死 177"改成 `SCENE_THROW_ROM_WAIT +
  SCENE_THROW_FIRST`（同一张栅格，只是起点参数化），文档字符串重写成整条时间线；
* 端口驱动 `rust_enter_rival_battle` 里的 `capture_sendout`：窗口起点从 34 挪到 0 之后，
  送出的 t≈123 那一帧落在窗口**里面**了 —— 于是 `battle_sendout` 直接**复用**这一张
  capture（在 `SCENE_THROW_FIRST + i == 123` 那一格把 PNG 复制成
  `ours_battle_sendout.png`），不再走"窗口之后再回挪"那条（时钟回不去）。两个场景
  一起跑时，`battle_sendout` 的证据文件与它单独跑时（M1004 那一轮）**逐字节相同**
  —— §4 那张 3578 张的比对里就有它；
* 挂进 `SCENES`、`SEQUENCE_SCENES`、`SCENE_SEQ_FRAMES`、`SEQUENCE_EXACT_SCENES`；
* 文件头的场景索引加一条（并把 parked 的那句说明删掉）。

## 4. 门控

（四道门；mGBA 驱动的几道**串行**跑。没有跑 `scripts/battery.sh` —— 那是提交前的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1467 passed / 0 failed / 10 ignored**（基线 1465 ＋ 2 条新测试） | — |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed / 0 ignored** | — |
| 视觉 oracle（全 **74** 场景，严格） | **74/74 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**逐张 0 px**（`comparisons` 里 `diff_pixels` 非零的条目为空）、810.7 s（M1004 的 73 场景是 777.8 s，本片多一张 161 帧）；新场景 `battle_throw` **161 帧逐帧 0 px**（`worst_frame` 0、无排除带） | `/tmp/m1005/oracle/report.json`、`/tmp/m1005/oracle.log` |
| 旧 73 张场景**不变** | 与 M1004 那一跑逐文件比：**3578 张 PNG（rom\_/ours\_/cmp\_/stability）逐字节相同、0 处不同** | `/tmp/m1004/oracle/shots` vs `/tmp/m1005/oracle/shots` |
| 内容回归 | **37/37 pass**（51.1 s） | `/tmp/m1005/content/report.json`、`/tmp/m1005/content.log` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、`battles: 459`、`whiteouts: 8`、`wall_seconds: 1059.1 s` —— 与 M1004 的 459 / 8 / 1058.6 s 一致，说明端口时序/RNG 未受影响 | `/tmp/m1005/playthrough/first-clear-report.json`、`/tmp/m1005/playthrough.log` |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，40 分 39 秒**（证据 `/tmp/m1005/battery/`，日志 `/tmp/m1005/battery-run.log`）—— app_tests 1467 passed / 0 failed / 10 ignored（47s）、data_tests 313（2s）、web_check、content 37/37（51s）、oracle **74 场景严格**（772s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，**逐张 0 px**，`battle_throw` 161 帧全 0）、playthrough 13/13（1056s，459 战 / 8 白屏）、field_move（316s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1005/battery-run.log` |

顺带同步了 `scripts/battery.sh` 的 oracle 说明（73 → **74** 场景、三张 → **四张**逐帧窗口）
与 `docs/TEST_REGRESSION.md` 的 oracle 行（73 → **74**、多一条 `battle_throw` 的说明）与
app_tests 数字（1465 → **1467**）。

## 5. 遗留

1. **停帧的成因仍未落到 ROM 代码层**：本片只把它当成机器行为建模（§2.2 的引文已经写进
   `SEND_OUT_DISPLAY_HOLD` 的注释）。嫌疑仍是"图形加载超帧"（血条的图、球的开口图），
   要坐实得有一条 ROM 侧的计时证据（例如读 `gMain` 的帧计数与 VBlank 标志），目前没有。
   它现在的**表现**是确定的：f93/f94 逐字节相同，且**只有**粒子那一格因此差 55 px。
2. **双打那份托盘还是旧的混合对象**（`double_battle.rs:8611` 传 `None`）：双打的球在淡出
   时是否跨过精灵框，没有场景覆盖过（`double_battle` 停在行动菜单，托盘早已淡完）。
   要动它得先有一条能看见那一段的帧。
3. **`tray_under` 每次淡出帧多一次 153 KB 的 clone**：只在 `1..16` 的权重里发生（一场
   对战 32 帧），当前不动它；若以后要抠，可以只快照托盘能碰到的行（y 32..104）。
4. **`battle_throw` 的 f160 落在送出**之外**：capture i 画的是 `sendout_t = i+1`（§1.2），
   所以窗口最后一帧（f160）在端口侧是 `sendout_t = 161 > SEND_OUT_LEN`，那时送出已经
   结束、画的是收尾后的那一帧。它现在与 ROM 的 f160 逐字节相同（两条时间线在那个点
   画的是同一张图），但这条"巧合"没有建模：哪天端口在送出结束的那一帧多做一件事，
   红的是这一帧。窗口若要更"纯"，把 `SCENE_THROW_FRAMES` 收到 160 即可（那样最后一帧
   对应 `sendout_t = 160`）。
5. **对手侧的送出（`foe_sendout_t`）仍然没有逐帧门控**：它比玩家侧早两拍（在问候页与
   "Go!" 之间），本场景的窗口从玩家的 t=0 起，看不到它；它的粒子调用点也照旧传
   `FOE_BALL_OPEN + 1`（本片没动 —— 玩家的停帧是**玩家侧**量出来的，对手侧那一份的
   相位没有证据）。`battle_intro`/`battle_typing` 两张场景覆盖了它的开头与打字段。

## 6. 证据清单（都在 `/tmp/m1005/`）

| 路径 | 内容 |
|---|---|
| `probe/run_seq.py` | 量测驱动：import oracle 后打补丁（`SCENE_THROW_FIRST/FRAMES`、注册 `battle_throw`），跑 `--scenes bedroom,battle_throw` 的逐帧表（本片每次 dev 都用它，仓库里一个字没改） |
| `probe/analyze.py` | 逐帧差异的**分区表**（托盘/粒子/立绘/框）与两类残差的逐像素清单（PIL，纯数字） |
| `probe/phases.py` | 两侧**逐帧自差**（各区域）—— 用来定时间线（哪一帧球离手、哪一帧框落位）并确认端口与 ROM 的相位从头到尾一致 |
| `probe/part_align.py` | 帧间对齐矩阵（rom[i] × ours[j]）：证明 f87..f93 的差**不是**时间平移，以及 rom f93 == rom f94 |
| `probe/ascii.py` | 球口那一圈的字符画（白/橙/粉/其它的分类）—— §2.2 的定位 |
| `probe/sendout_t.py` | **端口钟的探针**：每一张 capture 之前读 `st['battle']['sendout']`（§1.2 的 i+1），并存下同一批 PNG 与 oracle 的对照（逐字节相同） |
| `probe/shots/` | 上面那支探针的 16 张 PNG（与 oracle 的 `ours_battle_throw_f84..f99` 逐字节相同） |
| `before-full/`、`before-full.log` | **改前**那一跑：161 帧、271 px、最差 f93 = 55 px（与 M967 §3 一致） |
| `fix1/`、`fix1.log` | 中间态：锚点改对 + 停帧阈值写早一帧（94）—— f87..f92 归零、f93 剩 55 px（§2.2 的表） |
| `fix2/`、`fix2.log` | 锚点 + 停帧（95）**都对**：161 帧 0 px |
| `dev1/`、`dev1.log` | 场景**登记之后**的第一跑（`--scenes bedroom,battle_throw,battle_sendout`）：三张全 0 px，验证 `battle_sendout` 复用 capture 那条路 |
| `dev2/`、`dev2.log` | **最终源码**上重跑同一组：`battle_throw` 161 帧 0 px，且它的 322 张帧与 `oracle/` 那次全量跑**逐字节相同**（§2.0） |
| `oracle/`、`oracle.log`、`oracle-tail.log` | §4 的全 74 场景严格跑（含新场景 161 帧）。`oracle.log` 是从 `oracle/report.json` 复排的逐场景行（跑的时候 stdout 只留了尾巴，见 `oracle-tail.log`；逐场景的 ROM 驱动日志在 `oracle/rom_*.log`） |
| `content/`、`content.log` | §4 的内容回归 |
| `playthrough/first-clear-report.json`、`first-clear-progress.json` | §4 的 playthrough：最终判定行（`status: pass`、13/13、459 战、8 白屏、1059.1 s）与逐里程碑的快照 |
| `playthrough.log` | 上面那一跑的**尾巴**（脚本自己的 stdout 被随后的一支命令截成了尾巴；完整数据在上面两份 JSON 里） |
