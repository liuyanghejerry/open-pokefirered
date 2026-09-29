# M1028 —— "手/脚"精灵模板族的三个缺口（KARATE_CHOP 58 → 44）

日期：2026-09-30。起点 `7498ed97`（M1027）。改动全部留在工作树（未提交、未 push）。

> **一句话结论**：`gKarateChopSpriteTemplate` 接上 `AnimSlideHandOrFootToTarget` 那台机器后，
> KARATE_CHOP 的端口帧数 **58 → 44**（真机 45），第 2 个 SE 从 f32 落到 **f18**（真机行 19），
> 整段 44 帧里 **只有 1 帧** 与真机不是逐像素相同（271 px）。同族的
> `gCrossChopHandSpriteTemplate`（两只手：30 帧飞 + 11 拍 + 8 帧横扫）也照 decomp 补上，
> CROSS_CHOP 帧数 84 = 真机 84 不动、逐帧差从 173051 px 降到 **124414**；
> `gFistFootRandomPosSpriteTemplate` 补了寿命与落点，DOUBLE_KICK **35 → 30**（真机 32）。
> 作业单点名的另三招（JUMP_KICK / COMET_PUNCH / MEGA_PUNCH）**一个数字没动**。

---

## 1. 三个模板的实现状态与落点

`crates/firered-app/src/move_anim.rs`。作业单 §要做的 1 的 grep 在两支模板上都是空 ——
只有 `gJumpKickSpriteTemplate` 有实现（M870）。三个模板共用 decomp 的
`src/battle_anim_fight.c` 那张 `sAnims_HandsAndFeet` 表与 `ANIM_TAG_HANDS_AND_FEET`，
**资产层一个字节都不用改**（`assets/move_anim_sprites.json` 里三条模板的 sheet 早在册）。

### 1.1 `gKarateChopSpriteTemplate`（KARATE_CHOP，1 处）—— 接上既有的机器

它的 callback **就是** `AnimSlideHandOrFootToTarget`（`battle_anim_fight.c:88-97`），
也就是 `AnimJumpKick`（:428-436）转过去的那一个；jump kick 多的只有一条
`IsContest()` 的 y-flip，战斗里不跑。所以这一条**没有新机器**：

| 落点 | 行 | 内容 |
|---|---:|---|
| `cmd_createsprite` 的 `anchor_override` | `:4591` | `gKarateChopSpriteTemplate` 与 `gJumpKickSpriteTemplate` 同一支：按 args[5] 挂在攻击方/目标身上 |
| `sprite_machine` 的那台 `LinearFlight` | `:4972` | 同一个 match 臂（args 语义见那段注释：arg6 = anim frame、arg7 = y-flip） |

两支模板的 argv 只差三格：chop 是 `-16, 0, 0, 0, 10, 1, 3, 0`，jump kick 是
`-16, 8, 0, 0, 10, 1, 1, 1` —— 即 args[1]（抬多高）、args[6]（哪一帧：3 = 左手）、
args[7]（y-flip 开关）。**改前**这条 `createsprite` 走 `DEFAULT_SPRITE_LIFETIME = 25`
的兜底（`Fixed { total: 25 }`，24 拍），**改后** 11 拍 —— 差 13 帧，正好是 M1026 §7.7
照出来的那 +13。

### 1.2 `gCrossChopHandSpriteTemplate`（CROSS_CHOP，2 处）—— 新机器 `CrossChop`

`AnimCrossChopHand` / `AnimCrossChopHand_Step`（`battle_anim_fight.c:512-536`）：

* `InitSpritePosToAnimTarget(sprite, TRUE)`（:514）对坐标是**空操作** ——
  `Cmd_createsprite` 把所有动画精灵都建在**目标**的 X_2/Y_PIC_OFFSET 上
  （`src/battle_anim.c:395-399`），所以只剩 args[0] 的 `SetAnimSpriteInitialXOffset`
  与 args[1] 的 y；`anchor_override` 因此钉 `ANIM_TARGET`（`:4616`）。
* `data[0] = 30`（速度）、`data[2] = x ∓ 20`（args[2] 选边）、`data[4] = y - 20`、
  `callback = StartAnimLinearTranslation` → 一条 **30 拍的对角线**。
* 到了以后 `AnimCrossChopHand_Step`：`++data[5] == 11` → **11 拍按住**，第 11 拍
  `data[2] = x - x2`、`x += x2`、`data[0] = 8` → **8 拍横扫**（第二段是 `-2 * x2`，
  从"手现在的位置"到"出发点的镜像"，即从目标左上 20 px 扫到右下 20 px），
  后面挂着 `DestroyAnimSprite`。

机器落在 `SpriteMachine::CrossChop { phase, hold, flight, carry }`（枚举 `:1146`、
步进 `:1875`、构造 `:5008`）。`carry` 是这么来的：`sprite->x += sprite->x2` 这一步
改的是 ROM 的**基准坐标**，而端口的渲染器把精灵的 `x` 当创建时的快照用
（`AnimSprite::x`），所以基准那一动必须记在 offset 里，否则那 8 拍会少 20 px。
寿命 = **51 拍**（0..50 在屏，第 52 拍销毁）。右侧那只手（args[2] != 0）走另一边，
并 `sprite->hFlip = 1` —— 端口用 `flip.0`（`:5028`），帧号两支都是 3（左手格，
模板的 anim 表原本就是 `&sAnims_HandsAndFeet[3]`，callback 从不 `StartSpriteAnim`）。

### 1.3 `gFistFootRandomPosSpriteTemplate`（THRASH 3 处 + DOUBLE_KICK 1 处）

`AnimFistOrFootRandomPos` / `…_Step`（`battle_anim_fight.c:457-510`）：落在 args[0]
那只宝可梦**图里**的随机点（`Random() % (宽/2)`、`Random() % (高/4)`，各带一次
`Random() & 1` 定符号；玩家侧那只再抬 16 px），args[2] 是帧号（负数时 `Random() % 5`），
`data[0] = args[1]` 数完就销毁自己与 `data[7]` 那颗命中点。

端口落了 `SpriteMachine::FistFootRandomPos { left, jitter }`（枚举 `:1167`、
步进 `:1921`、构造 `:5037`、`init_offsets → Some((0,0))` 与 `offset → jitter`），
随机数走 AnimCtx 的同一支 LCG（`self.random()`），尺寸取
`GetBattlerSpriteCoordAttr(…, ATTR_WIDTH/HEIGHT)` = 玩家侧的 back / 敌人侧的 front
（新加的 `MoveAnim::mon_pic_size_side`）。

**两处按口径收住的地方**（都在 §5 有数字）：

* `data[7]` 那颗 `gBasicHitSplatSpriteTemplate` **不画**。它由 `CreateSprite` 造、
  callback 是 `SpriteCallbackDummy`、不进 `gAnimVisualTaskCount`（帧数上无影响），
  而且 `subpriority + 1` = **在拳头背后**；真机那几帧的 ink 只有拳头的 541 px，
  也就是说这颗点在真机上被拳头整个盖住。端口照画时它是一颗**不动的满尺寸**
  命中点（端口的仿射只跑一遍表，表里那一格是常量缩放），实测反而多出 ink：
  DOUBLE_KICK 21810 → 25340、THRASH 150676 → 156936（`/tmp/m1028/sweep_nosplat`）。
* 随机落点对不上的部分**没法钉**（M873 §5 已经立过这条口径：随机流位置不同），
  这里只保证"落在正确的那只宝可梦的图里、尺寸按它的宽高取"。

### 1.4 单测（3 支，都在 `move_anim.rs` 的 `mod tests`）

| 单测 | 行 | 钉住的东西 |
|---|---:|---|
| `karate_chops_hand_is_the_jump_kick_machine_without_the_flip` | `:8701` | 非兜底寿命、落点在 args[5]（目标）、`StartSpriteAnim(args[6]) = 3`、11 拍的 offset 序列 `3,6,…,31,31` 与第 12 拍销毁、`spawn_end_frame = 12`（= 真机 f7–f17 的 11 帧）、敌人攻击时 args[7] = 0 不翻 y |
| `cross_chop_hands_sweep_out_hold_and_cross` | `:8757` | 30 拍飞到 `-20,-20`（含 `171/256` 的截断）、11 拍按住、8 拍横扫到 `+20,+20`、第 52 拍销毁；右侧手 `+19`（真机自己的截断：`170 &= ~1` 对左飞那支会 `|1`）、hFlip |
| `fist_foot_random_pos_counts_down_on_its_battler` | `:8853` | 落点换到 args[0] 那只、帧号取 args[2]、随机抖动落在 `64×64` 默认图的 `±31/±15` 内、20 拍后第 21 拍销毁、THRASH 的 10 拍那支 = 11 |

`app` 单测 **1495 → 1498**（基线 + 本片 3 支），没有改任何既有断言的期望值。

---

## 2. 逐帧差分（真机串行，`move_anim_sweep.py`）

同一份 savestate（`/tmp/m1028/sweep_before/states`，来自 M1027 的跑）、同一批驱动，
改前/改后各一次。**作业单的 5 招 + 自己加的 DOUBLE_KICK/THRASH**（这两个模板另外 4 处
落点就在这两招上，不一起量就等于"改了不验"）。

```
move              rom  port_before  port_after | worst_b worst_a     tot_b     tot_a
KARATE_CHOP        45           58          44 |    1207     271     24560       271
CROSS_CHOP         84           84          84 |   20725   20387    173051    124414
JUMP_KICK          50           49          49 |    1272    1272      9724      9724
COMET_PUNCH        33           33          33 |    1266    1266      8998      8998
MEGA_PUNCH        155          149         149 |   20725   20725    868233    868233
DOUBLE_KICK        32           35          30 |    1269    1502     15606     21810
THRASH            102          102         102 |    2902    3254    161211    150676
```

证据：`/tmp/m1028/sweep_before/report.json`、`/tmp/m1028/sweep_after/report.json`
（日志 `sweep_before.log`、`sweep_after.log`；墙钟 26.9 s / 43.7 s，真机段 14.6 s）。

* **验收线**：KARATE_CHOP **44**，真机 45 —— 在 ±1 内（差的这 1 帧是 M1026 §7.3 那条
  "端口的命令帧本身早真机一帧"：SE1 端口 f7 / 真机行 8、SE2 端口 f18 / 真机行 19）。
  第 2 个 SE 从 f32 落回 f18，`waitforvisualfinish` 不再多等那 13 帧。
* **别的招**：JUMP_KICK / COMET_PUNCH / MEGA_PUNCH 的 `worst`/`total` **一字不差**；
  CROSS_CHOP 帧数不动、逐帧差**降了 28%**（173051 → 124414，剩下的是 M873 §5 记的
  `gComplexPaletteBlendSpriteTemplate` 整屏调色板轮播那笔旧账：worst 那帧 bbox 仍是
  整屏 `[0,0,240,112]`）。
* **THRASH**：帧数不动，逐帧差 161211 → **150676**（更好）。
* **DOUBLE_KICK**：帧数 35 → **30**（真机 32，差从 +3 收到 −2），但逐帧差 15606 → 21810
  **变差**了 —— 见 §5.1，这条是"端口原来那一格画的是一颗兜底杂点"的账。

### 2.1 KARATE_CHOP 的逐帧表（"新盖上的帧"是不是逐像素接近）

改后端口那 44 帧逐帧对过去（真机 j ↔ 端口 j−1），**非零的只有 1 帧**：

| 真机帧 | 端口帧 | px | bbox | 说明 |
|---:|---:|---:|---|---|
| 0 | — | — | — | 对齐用的领头帧（端口那串从自己的 0 起） |
| 1–18 | 0–17 | **0** | — | 真机 f7–f17 那只手（11 帧）整段逐像素相同 |
| 19 | 18 | **271** | `[165, 41, 188, 64]` | 命中点那一格的相位：端口比真机早一帧（§2 的 ±1） |
| 20–44 | 19–43 | **0** | — | 命中点 + ShakeMon 那一段逐像素相同（含真机最后那一帧 44） |

注意这一片端口是**变短**（58 → 44），不是变长：所谓"新盖上的帧"在这条上是"改后剩下的
每一帧"。上一片的 TACKLE/POUND 那种"端口多走的尾巴"这里没有 —— 端口的收尾帧（真机 44）
对过去也是 0 px。

改前那一串是 58 帧、**36 帧非零**、总共 24560 px（真机 f8–f43 逐帧都差：835 px 的拳头那几帧
×11、1207 ×4、841 ×4、637 ×6、366 ×4、加上真机最后那 7 帧 271 px 的命中点）。
也就是说：这一片不是"把缺口填上、像素再慢慢修"，而是**整段归位**之后差只剩一格。

---

## 3. 门控

（一次跑完，`/tmp/m1028/gates.sh` → `gates_run.log`；七个阶段全 exit 0。）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1498 passed / 0 failed / 10 ignored**（基线 1495 + 本片 3 支） | `/tmp/m1028/app_tests.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（基线 321，本片没动 data 层） | `/tmp/m1028/data_tests.log` |
| `move_animation_differential.py --selftest` | **四层全 PASS**：LAYER1 `356 moves, frames + SFX identical`、LAYER2 30 招、LAYER3 347 id、LAYER4 `576 sites implemented, 155 missing / 109 names` | `/tmp/m1028/selftest.log` |
| 视觉 oracle（12 张：`bedroom` + 十张 `battle_move_anim*` + `battle_turn`） | **12/12 `pass`、逐张 0 px**、`strict_ok=true`、`calibration_ok=true`、墙钟 83.3 s | `/tmp/m1028/oracle/report.json`、`oracle.log` |
| 内容回归 | **37/37 pass**、exit 0、63.3 s | `/tmp/m1028/content/report.json`、`content.log` |
| 真机差分（7 招） | §2 | `/tmp/m1028/sweep_before/`、`/tmp/m1028/sweep_after/` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 30 秒**；`oracle` 905 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 327 s / **16/16**、`move_anim` 四层 PASS | 证据 `/tmp/m1028/battery/`，日志 `/tmp/m1028/battery-run.log` |

* **LAYER1 是 Rust↔Python 两套实现的逐招对拍** —— 三个模板的帧数都变了，这一层不同步
  Python 模型会立刻红；`scripts/move_animation_differential.py` 里相应加了
  `gKarateChopSpriteTemplate`（与 jump kick 同支）、`["crosschop", phase, hold, left]`
  与 `gFistFootRandomPosSpriteTemplate`（`count`，含创建帧那一次 chained call 的预扣）。
* 没有放宽任何阈值/断言；`--selftest` 会把 release 二进制打回无 feature 版
  （M1025 §7.2），所以它跑在驱动器**之后**。
* oracle 那 12 张场景里没有一条招式用到这三个模板（10 张 `battle_move_anim*` 是
  earthquake/fissure/growl/jumpkick/pound/sting/stringshot/watergun），
  所以"逐张 0 px"是预期 —— 本片动的是**别的招式**的画面。

---

## 4. 模型同步与"没有别的招变差"的证法

`--move-anim-audit` 全 356 招的 before/after 对拍（`/tmp/m1028/audit_before.json`
vs `audit_after.json`）：**只有两招动了** —— KARATE_CHOP 58→44、DOUBLE_KICK 35→30；
CROSS_CHOP/THRASH 帧数不变（改的是画面与逐帧差）。随机数那支：`FistFootRandomPos`
现在一次多抽 4 个数（x/y/两个符号），THRASH 抽 12 个 —— 全表扫下来没有第三招的帧数
被这条流位置改到。

---

## 5. 坑与遗留

1. **DOUBLE_KICK 的逐帧差变差（15606 → 21810）是"原来没画"的账**。改前这一格走的是
   `DEFAULT_SPRITE_LIFETIME` 兜底，画面上是一颗**兜底杂点**（实测端口自己那几帧在
   攻击方一侧的 ink 只有 **42 px**，且不随招式动），真机那一格是 541 px 的拳头。
   改后端口画的是真的拳头（ink 819–1130）—— 位置落在目标图里，但抽查帧上真机抽到
   `(−14,+13)`、端口抽到 `(+6,+11)`（都在 `±32/±16` 的合法范围内），两个 32×32 的
   拳头错开 20–30 px，XOR 自然比"一个拳头 + 一颗杂点"大。**这条按 M873 §5 的口径
   只能"只报"**（随机落点），本文把它单列，没有为了变绿把落点换回兜底。
   * 顺带量了三档（`/tmp/m1028/sweep_childfirst|nosplat|lifetimeonly`，DOUBLE_KICK/THRASH）：
     只接寿命不接落点是 17902/146476，接落点再画那颗命中点是 25340/156936，
     **本片取中间那档**（接落点、不画 `data[7]`）。三档的帧数都是 30/102。
2. **KARATE_CHOP 的 −1 帧**是端口与真机"命令帧"那条旧账（M1026 §7.3），不是这一片的；
   同一条账也是 §2.1 那一格 271 px 的来源（命中点的相位早一帧）。
3. **`carry` 是端口模型的限制**：ROM 的 `sprite->x += sprite->x2` 改的是基准坐标，
   端口的 `AnimSprite::x` 是创建时的快照，所以 `CrossChop` 必须自己把这一动记在
   offset 里，否则横扫那 8 拍会从原点起飞（单测钉的就是这条）。
4. **没画 `data[7]`**：`gBasicHitSplatSpriteTemplate` 那颗（§1.3）。它的寿命跟着拳头走，
   帧数上无影响；画上去反而多 ink（实测），所以留空并在这里写明。
5. **`gBasicHitSplatSpriteTemplate` 的静态仿射**：端口这条表只跑一遍且表里那一格缩放是
   常量（`{"x":0,"y":0,"dur":8}`），真机是"膨胀一下就停/被拳头盖住"。这是命中点族
   自己的账，本片没碰（和 §5.1 的 ink 差是同一件事）。
6. **没碰**：`scripts/battery.sh`、playthrough/checkpoints、`docs/regression-m1024|m1025|m1026|m1027`
   的任何文件，也没提交/push、没跑 `cargo fmt`。

---

## 6. 证据清单（都在 `/tmp/m1028/`）

| 路径 | 内容 |
|---|---|
| `audit_before.json` / `audit_after.json` | 全 356 招的 before/after（§4） |
| `sweep_before/`（含 `report.json`、`states/`） | 改前的 7 招真机差分（§2） |
| `sweep_after/` | 改后的 7 招真机差分（§2、§2.1） |
| `sweep_childfirst/`、`sweep_nosplat/`、`sweep_lifetimeonly/` | §5.1 那三档的量 |
| `app_tests.log`、`data_tests.log`、`selftest.log` | 三道门（§3） |
| `oracle/`、`oracle.log`、`content/`、`content.log` | oracle 与内容回归（§3） |
| `gates.sh` / `gates_run.log` | §3 那七道门一次跑完的原始日志（七行 exit 0） |
| `notes.sweep.txt` | §2 那张表的原始输出 |
