# M1032 —— `gSlidingKickSpriteTemplate`（脚自己走的那支，LOW_KICK / ROLLING_KICK 的返回腿）

起点 `af1db463`（M1031 的提交）。改动全部留在工作树（未提交、未 push）。

> **一句话结论**：`sprite_machine` 补上 `AnimSlidingKick` / `AnimSlidingKick_Step`
> 那台机器后，LOW_KICK 的端口帧数 **36 → 32**（真机就是 32），返回腿不再被脚精灵
> 拖晚 7 帧；ROLLING_KICK 的总差 **25 883 → 9 492（−63.3%）**。脚自己那 8 拍
> （ROLLING_KICK 10 拍）**逐像素 0 px** —— 真机 f7…f14 的 `x2 = 5…40`、f22…f31 的
> `4 9 14 19 23 28 33 38 43 47` 与端口一字不差，销毁帧也对上（第 9 / 第 11 拍）。
> SLAM / KARATE_CHOP / JUMP_KICK 三个对照招的总分**一字不差**。

---

## 1. 真机读数（`--monprobe`，`/tmp/m1032/probe_before/rom/`）

`tools/mgba/visual.lua` 的 `monsprites` 这一片加了 `d4 d5 d6 d7` 四列（`struct
Sprite` 的 `s16 data[8]` 下半，+0x36…+0x3C），整表在
`/tmp/m1032/rom_sliding_kick.tsv`。脚 sprite 是 `gSprites`（base `02020284`）
**slot 18**，LOW_KICK 起于 f7、ROLLING_KICK 起于 f22。

### 1.1 LOW_KICK —— `createsprite gSlidingKickSpriteTemplate, ANIM_TARGET, 2, -24, 28, 40, 8, 160, 0`

| rom 帧 | x | y | x2 | y2 | d0 | d1 | d2 | d3 | d4 | d5 | d6 | d7 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **7** | 152 | 80 | **5** | 0 | 7 | 1280 | 0 | 1280 | 0 | 0 | 160 | 160 |
| 8 | 152 | 80 | 10 | 0 | 6 | 1280 | 0 | 2560 | 0 | 0 | 160 | 320 |
| 9 | 152 | 80 | 15 | 0 | 5 | 1280 | 0 | 3840 | 0 | 0 | 160 | 480 |
| 10 | 152 | 80 | 20 | 0 | 4 | 1280 | 0 | 5120 | 0 | 0 | 160 | 640 |
| 11 | 152 | 80 | 25 | 0 | 3 | 1280 | 0 | 6400 | 0 | 0 | 160 | 800 |
| 12 | 152 | 80 | 30 | 0 | 2 | 1280 | 0 | 7680 | 0 | 0 | 160 | 960 |
| 13 | 152 | 80 | 35 | 0 | 1 | 1280 | 0 | 8960 | 0 | 0 | 160 | 1120 |
| 14 | 152 | 80 | **40** | 0 | **0** | 1280 | 0 | 10240 | 0 | 0 | 160 | 1280 |
| 15 | —— | | | | | | | | | | | |

* **创建帧就带第一次写**：f7 的 `x2 = 5`、`d0 = 7`（8 已经减过一次）、`d7` 已经
  `0 → 160`。`CreateSpriteAndAnimate` 在同一帧先跑 init 再跑 `AnimateSprite`
  （M1031 §1.5 的时间轴），所以端口那台机器**必须**在 spawn 帧跑掉第一次调用。
* `d1 = 1280 = (40 << 8) / 8`（`InitAnimLinearTranslation` 的 `xDelta`，
  `dest - start = args[2]`），`d3` 是累加器（`>> 8` 就是 `x2`），`d2 = d4 = 0`
  —— x/y 的终点起点分别是 `sprite->x` 与 `sprite->y`，所以**只有横移**。
* `d5 = 0`（正弦幅度 = args[5]）、`d6 = 160`（相位步进 = args[4]）、`d7` 每帧 +160：
  顺序是"先写 x2/y2 → 再 `y2 += Sin(d7 >> 8, d5)` → 再 `d7 += d6`"。幅度是 0，
  **两个 call site 都没用到正弦**（`y2` 恒 0），本片照原文实现了它并单测钉住。
* **销毁帧 f15**：f15 那一次调用 `AnimTranslateLinear` 返回 TRUE（`data[0]` 空）
  → `DestroyAnimSprite`，同一调用里**不写** `y2`、也不推进相位。所以脚在屏上是
  f7…f14 八帧，端口的 `waitforvisualfinish` 在第 9 拍（f15）放行。

### 1.2 ROLLING_KICK —— `createsprite gSlidingKickSpriteTemplate, ANIM_ATTACKER, 2, -24, 0, 48, 10, 160, 0`

| rom 帧 | x2 | d0 | d1 | d3 | d7 |
|---:|---:|---:|---:|---:|---:|
| 22 | 4 | 9 | 1228 | 1228 | 160 |
| 23 | 9 | 8 | 1228 | 2456 | 320 |
| 24 | 14 | 7 | 1228 | 3684 | 480 |
| 25 | 19 | 6 | 1228 | 4912 | 640 |
| 26 | 23 | 5 | 1228 | 6140 | 800 |
| 27 | 28 | 4 | 1228 | 7368 | 960 |
| 28 | 33 | 3 | 1228 | 8596 | 1120 |
| 29 | 38 | 2 | 1228 | 9824 | 1280 |
| 30 | 43 | 1 | 1228 | 11052 | 1440 |
| 31 | **47** | 0 | 1228 | 12280 | 1600 |
| 32 | —— | | | | |

* `d1 = 1228 = (48 << 8) / 10`（向零截断，不是 1228.8），所以**第十拍落在 47 而
  不是 48** —— 又一次"整段末尾少 1"（和 M1031 §1.1 的 31/32 同源）。
* 同一张表里 `y = 52`（args[1] = 0），LOW_KICK 是 `y = 80`（52 + args[1] = 28）：
  **落点就是目标图自己的 `X_2` / `Y_PIC_OFFSET` 再加 args[0]/args[1]**
  （x = 152 = 目标的 X_2 176 + args[0] −24），与 `InitSpritePosToAnimTarget` 的
  TRUE 分支一致 —— 那一支对坐标本身是空操作。ROLLING_KICK 的脚本把
  `ANIM_ATTACKER` 传给 createsprite（只是 subpriority），**脚仍然落在目标身上**。

---

## 2. 改了什么

| 文件 | 改动 | 为什么 |
|---|---|---|
| `crates/firered-app/src/move_anim.rs` | 新 `SlidingKick` 结构（`flight` + `amplitude`/`wave`/`angle`/`sine`，带 `new`/`spawned`/`call`）、新枚举臂 `SpriteMachine::SlidingKick`、`step`/`init_offsets`/`offset` 三处各加一条、`cmd_createsprite` 的 `anchor_override` 加 `gSlidingKickSpriteTemplate → ANIM_TARGET`、`sprite_machine` 里新构造臂 + 1 支单测 | 见 §3 |
| `scripts/move_animation_differential.py` | 新增 `gSlidingKickSpriteTemplate → ["count", max(arg(3) - 1, 0)]` | 第 1 层逐招比帧数，模型不同步立刻红（M1020 §3.4 的坑） |
| `scripts/move_anim_sweep.py`、`tools/mgba/visual.lua` | `monsprites` 的 TSV 尾部加 `d4 d5 d6 d7` 四列（Lua 写 + Python 读的列名），注释同步 | §1 要读 `data[5..7]`（幅度/相位步进/相位）；旧列只到 `data[3]`。追加在行尾，老解析器不受影响 |

**没有**碰 `battle.rs`：这台机器写的是 sprite 自己的 `x2/y2`（`MoveAnim::offset`），
渲染器早就在读（`sprites()` 那条循环），所以"写"做完就自动上屏。

### 2.1 机器本身（`move_anim.rs:1054-1108`）

```rust
struct SlidingKick { flight: LinearFlight, amplitude: i32, wave: i32, angle: i32, sine: i32 }

fn call(&mut self) -> bool {
    if self.flight.left <= 0 { return false; }      // AnimTranslateLinear 的 `if (!data[0]) return TRUE;`
    self.flight.advance();                          // x2/y2 先写、data[0] 再减
    let index = ((self.angle as i16) >> 8) as u8;   // 算术右移，s16
    let sine = firered_data::trig::sin_scaled(index, self.amplitude);
    self.sine = (self.flight.y2 as i16).wrapping_add(sine as i16) as i32;   // `y2 += …`
    self.angle = (self.angle as i16).wrapping_add(self.wave as i16) as i32;
    true
}
```

* `spawned(init)` 在创建帧把第一次 `call()` 跑掉（和 `LinearFlight::spawned`、
  `PowderParticle` 的 `left: duration - 1` 是同一条 M874 §2 的规矩）；
* 销毁那一拍直接返回 false（**没有** `LinearFlight` 的"先装 stored callback"两拍尾），
  因为原文那一支的 else 就是 `DestroyAnimSprite`；
* `offset()` = `(flight.x2, flight.y2 + sine)` —— `+=` 是加在"走法刚写下 0"上的那个
  正弦（加法而不是赋值），原文 `sprite->y2 += Sin(…)` 的读法；
* args[2] 按原文 `if (GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER)
  gBattleAnimArgs[2] = -gBattleAnimArgs[2];` 取负；双打伙伴位那条
  （`BATTLE_PARTNER(attacker) == target && position(target) < PLAYER_RIGHT`）在单打
  里恒不成立，端口没有双打通道，照旧不实现（单测里钉了"敌方攻方取负"那一半）。

---

## 3. 落点与单测

| 模板 | 调用处 | 落点（写什么） | 单测 |
|---|---|---|---|
| `gSlidingKickSpriteTemplate` | **2**（LOW_KICK / ROLLING_KICK） | 挂在**目标**上（`anchor_override = ANIM_TARGET`；`InitSpritePosToAnimTarget(sprite, TRUE)` 只加 args[0]/args[1]）；sprite 自己的 `x2` 走 `args[2]` 的 N 拍线性（非玩家侧取负），`y2` 每拍 `+= Sin(相位 >> 8, args[5])`、相位按 args[4] 前进；第 `args[3] + 1` 拍销毁 | `move_anim::tests::sliding_kicks_foot_walks_itself_over_the_target`（`move_anim.rs:9536`） |

单测钉住的数字**全部来自 §1 的真机表**，不是"跑出来对一对"：

* LOW_KICK：`(x2, y2)` 逐帧 `(5,0) (10,0) … (40,0)`、第 9 拍销毁、
  `spawn_end_frame = 9`（真机 f7…f14 八帧在屏 + 第 9 拍销毁）；
* ROLLING_KICK：`4 9 14 19 23 28 33 38 43 47`（1228 的向下取整）、第 11 拍销毁、
  `spawn_end_frame = 11`；
* 敌方攻方：args[2] 取负 → `−5 … −40`；
* 正弦（两个 call site 的幅度都是 0，只能合成着量）：幅度 160、相位步进 160 时
  `y2 = 0 0 3 3 7 11 11 15`（`(160*6)>>8`、`(160*12)>>8`、`(160*18)>>8`、`(160*25)>>8`，
  且创建帧那一次已经把 `angle` 推到 160 —— 与真机 `d7 = 160` 同号）。

顺带把 M1028 的复用核了一遍：`gKarateChopSpriteTemplate` 走的是
`gJumpKickSpriteTemplate` 那条 `LinearFlight` 臂，本片**只加新臂、没改任何既有臂**；
差分的对照招 KARATE_CHOP（271 px）与 JUMP_KICK（9 724 px）**改前改后一字不差**（§4）。

---

## 4. 差分（真机串行，`/tmp/m1032/sweep_{before,after}`）

同一份 savestate（`/tmp/m1027/sweep_before/states`）、同一批驱动、同一份清单
（作业单要的 3 招 + 两个对照招）。改前那一趟：先把工作树里那份 `move_anim.rs` 存到
`/tmp/m1032/move_anim_after.rs`，用 `git checkout --` 把它还原成 HEAD（只有这一个
文件参与像素），跑完再 `cp` 回来（`sha256 = e9bfb6d29a2e…`，与最终工作树逐字节相同）。

```
move              rom  port_before  port_after |   tot_before    tot_after
LOW_KICK           32           36          32 |        14904         4353
ROLLING_KICK       51           54          47 |        25883         9492
SLAM               50           51          51 |        27042        27042
KARATE_CHOP        45           44          44 |          271          271
JUMP_KICK          50           49          49 |         9724         9724
```

（`port_frames` / `total_px` 是工具自己的口径 `--align 1`；证据
`/tmp/m1032/sweep_{before,after}/report.json`，墙钟 34.7 s / 34.0 s，真机段 34 s。）

* **LOW_KICK 36 → 32**，真机 32 —— **±0**（作业单的验收线是 32 ± 1）。
* **ROLLING_KICK 25 883 → 9 492（−63.3%）**，帧数 54 → 47（真机 51，见 §4.3）。
* **SLAM / KARATE_CHOP / JUMP_KICK 逐值相同** —— 本片只动了 2 个 call site
  （`grep -c gSlidingKickSpriteTemplate data/battle_anim_scripts.s` = 2），对照招是
  "没被碰到"的证据。

### 4.1 LOW_KICK 的逐帧（工具口径 off = −1）

| rom 帧 | 改前 | 改后 | | rom 帧 | 改前 | 改后 |
|---:|---:|---:|---|---:|---:|---:|
| 8…11 | 1091…1124 | **1019** | | 25 | 42 | **0** |
| 12…15 | 108 | **0** | | 26 | 1061 | **0** |
| 16…23 | 42 | **0** | | 27 | 1449 | **0** |
| 24 | 319 | 277 | | 28…31 | 1652 / 1725×3 | **0** |

改后 32 帧里**只有 5 帧非零**，而它们正好是两笔旧账：

* `rom8…rom11` 各 **1019 px**，bbox 逐帧右移 5 px（`(49,69,101,112)` →
  `(64,69,116,112)`）—— 打在**攻击方立绘**那一侧，是"立绘位移慢一 tick"与"精灵当帧
  就画"这两条渲染通路差一帧（M1031 §4.3/§4.4 记过：工具那个全局常数对这几招是错一位
  的）。**同一区域的 rom6…rom16 在 off = +0 时逐帧 0 px**（`(20,60)-(130,125)` 的盒子里
  全 0），也就是说立绘那一支没变差、只是与精灵那一支的**对齐常数不同**。
* `rom24` **277 px**（bbox `(157,49,180,72)`，命中点那一格）—— M1028 §2.1 记的
  "端口比真机早一帧"的命中点相位（KARATE_CHOP 同款 271 px），不是脚。
* 其余 27 帧（含返回腿的 `rom25…rom31` 与结尾）**逐像素 0 px**；脚的 8 拍在
  `(132,32)-(218,72)` 这个盒子里合计 **1743 → 277**（剩下的 277 就是上面那颗命中点）。

### 4.2 ROLLING_KICK 的逐帧

改后（off = −1）非零帧两段：

* `rom22…rom32`（脚 + 命中点那一侧，合计 4 618 px）：**脚比真机的 PNG 序号早两帧**。
  在脚自己的相位上（`ours = rom − 2`，同一个盒子）`rom23…rom31` **逐帧 0 px**、
  改前是每帧 382 px；盒子总分 **7 418 → 3 598**（剩下的 `r32:755 / r34,36,38:863 /
  r40:254` 改前改后同值，是命中点与 monbg 那几笔）。
* `rom43…rom47`（立绘那一侧，798/1019×5 = 4 874 px）：立绘返回腿那段与真机的
  帧号/相位差（§4.3）。
* **立绘的 `rom8…rom20`（`AnimTask_TranslateMonEllipticalRespectSide` 那 13 帧）
  改前改后逐值相同**（1121 1088 882 622 519 592 705 711 775 745 670 544 447）——
  这一段是椭圆位移自己的账，本片没碰。

### 4.3 帧数从哪来（读表时要知道）

* **LOW_KICK 端口 32 = 真机 32**：脚 22 号 tick 建、第 9 拍（tick 32 那一带）销毁，
  `waitforvisualfinish` 从此不再被 "`Fixed { total: 25 }`" 的兜底拖到 tick 47。
* **ROLLING_KICK 端口 47 vs 真机 51**：脚那一支现在与真机同形（10 拍走完销毁），
  差的 4 帧是端口**既有的**"被计数闸门放行的命令早一帧"（M1026 §7.3 / M1031 §4.4.2）
  在这条脚本上叠了两次 `waitforvisualfinish`（椭圆那一段 + 脚那一段）：脚在端口是
  `ours = rom − 2`，脚本尾部因此整体靠前。改前是 54（比真机**多** 3 帧：兜底让脚
  活 25 拍），像素总差仍是 25 883 → 9 492 全降。
* 归一化说法（M1031 §4.3 那张欠条的老口径）：端口的**精灵**通路当帧就画、
  **立绘**通路（`drawn_offsets`）慢一 tick，所以同一条动画在两个通路上"正确对齐"
  的常数天然差 1 —— 工具的 `--align 1` 描述的是精灵那一支，立绘那几帧的分差就是
  它的镜像。改这个口径等于把所有冻结数字重算一遍，仍是单独一片的活。

---

## 5. 门控（全部在改后、最终源码上跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1 506 / 0 / 10**（基线 1 505 + 本片 1 支） | `/tmp/m1032/app_tests.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 / 0** | `/tmp/m1032/data_tests.log` |
| 招式差分 | `move_anim_sweep.py --moves LOW_KICK,ROLLING_KICK,SLAM,KARATE_CHOP,JUMP_KICK --frames 240` | §4（改前/改后两趟） | `/tmp/m1032/sweep_{before,after}/` |
| 真机探针 | `move_anim_sweep.py --monprobe --moves LOW_KICK,ROLLING_KICK --frames 160` | §1（含新增的 d4…d7 列） | `/tmp/m1032/probe_before/`、`rom_sliding_kick.tsv` |
| 视觉 oracle（15 场景） | `visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim{,_pound,_sting,_watergun,_growl,_jumpkick,_stringshot,_earthquake,_earthquake_terrain,_fissure},battle_throw,battle_oak_page,battle_transition` | **15/15 逐张 0 px**、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]`、166.8 s | `/tmp/m1032/oracle/report.json`、`oracle.log` |
| 四层自检 | `move_animation_differential.py --selftest`（**单独跑**） | 见下 | `/tmp/m1032/selftest.log` |
| 内容回归 | `content_regression.py --output /tmp/m1032/content` | **37/37 pass**、64.1 s | `/tmp/m1032/content/report.json`、`content.log` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1032/battery` | **全部阶段 PASS、30 分 55 秒**；`oracle` 901 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 326 s / **16/16**、`move_anim` 四层 PASS | 证据 `/tmp/m1032/battery/`，日志 `/tmp/m1032/battery-run.log` |

`--selftest` 的四层（跑在最后：它会把 release 二进制打回无 feature 版，M1025 §7.2）：

```
LAYER1 cross-check PASS: 356 moves, frames + SFX identical
LAYER2 decomp fidelity PASS: 30 sampled moves match the .s source
LAYER3 SFX sanity PASS: all song ids defined (347 ids in songs.h)
LAYER4 task coverage PASS: 576 sites implemented, 155 missing / 109 names (111 moves)
```

第 1 层是 Rust↔Python 两套实现的逐招对拍 —— 本片改了 LOW_KICK / ROLLING_KICK 的
帧数，模型不同步这一层会立刻红（所以 Python 那份同步改了 §2）。第 4 层的数字
（576/155/109）与 M1031 一字不差：本片动的是**精灵模板**，与 `createvisualtask`
的覆盖面无关。

阈值/断言一个都没放宽；本片**没有**跑 `scripts/battery.sh`（作业单边界）。
oracle / 内容回归 / 差分都跑在带 `debug-server` 的 release 二进制上，
`--selftest` 跑在最后。

---

## 6. 坑与遗留

1. **两个 call site 的幅度都是 0**（args[5] = 0）—— 真机读数里 `y2` 恒 0、`d5` 恒 0。
   `y2 += Sin(…)` 这条语义只能靠合成参数单测钉（§3），真机侧没有像素证据可对。
   照原文实现 + 单测，是本片能给的最强证据。
2. **端口精灵通路与立绘通路差一帧**（§4.3）—— 这是 M1031 §4.3 就量到的同一件事
  （"`--align` 是逐招各异的"），本片又量了两次（LOW_KICK 精灵 off −1 / 立绘 off 0；
  精灵 off −2 / 立绘 off −1），没有动口径。
3. **ROLLING_KICK 的 −4 帧**（§4.3）是既有账：端口"被计数闸门放行的命令早一帧"。
   要收就得动 `waitforvisualfinish`/`tick_tasks` 与脚本的先后（M1031 §4.4.2 提到的
   那笔），属于单独一片。本片的验收线（总分下降）不依赖它。
4. **ROLLING_KICK 立绘 `rom8…rom20` 的分差**（椭圆位移 `AnimTask_TranslateMonElliptical
   RespectSide`）改前改后逐值相同，本片没碰，也没查它是不是"相位差"还是"形状差"。
5. **双打伙伴位那条特例**（`BATTLE_PARTNER`）端口没有双打通道，恒不触发，未实现
   （§2.1 写了理由）。敌方攻方那条取负实现了并有单测。
6. **`monsprites` 的 TSV 多了 4 列**：解析器按列名取，追加在行尾不影响老字段；
   但如果有外部脚本按"列数 = 21"硬解析，会看到 25 列（仓库里没有这样的脚本，
   `grep -rn sprites.tsv` 只有 `move_anim_sweep.py`）。
7. **没碰**：`scripts/battery.sh`、`playthrough*`/`save.json`/`.kimi-code/local.toml`，
   也没提交、没 push、没跑 `cargo fmt`。

---

## 7. 怎么复核

```
cd firered
git diff --stat                      # move_anim.rs + 两个 Python + visual.lua，其他文件没动
cargo test -p firered-app --lib      # 1506 / 0 / 10
cargo test -p firered-data --lib     # 321 / 0
python3 scripts/move_anim_sweep.py --moves LOW_KICK,ROLLING_KICK,SLAM,KARATE_CHOP,JUMP_KICK \
    --frames 240 --states /tmp/m1027/sweep_before/states --output /tmp/x-sweep
#   期望：4353 / 9492 / 27042 / 271 / 9724；帧数 32 / 47 / 51 / 44 / 49
python3 /tmp/m1032/align_scan.py /tmp/x-sweep LOW_KICK,ROLLING_KICK,SLAM
python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,battle_move_anim_pound,battle_move_anim_sting,battle_move_anim_watergun,battle_move_anim_growl,battle_move_anim_jumpkick,battle_move_anim_stringshot,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure,battle_throw,battle_oak_page,battle_transition --output /tmp/x-oracle
python3 scripts/move_animation_differential.py --selftest           # 四层（单独跑！）
python3 scripts/content_regression.py --output /tmp/x-content       # 37/37
```

## 8. 证据清单（`/tmp/m1032/`）

| 路径 | 内容 |
|---|---|
| `probe_before/` | 真机 `gSprites` 逐帧（LOW_KICK / ROLLING_KICK，含新增的 `d4…d7`）与端口逐帧 `battle.anim` |
| `rom_sliding_kick.tsv` | §1 那两张表（slot 18 的 `x/y/x2/y2/d0…d7` 原样） |
| `sweep_before/`、`sweep_after/` | 5 招 240 帧逐帧差分（改前那一趟用 `git checkout --` 还原 HEAD 的 `move_anim.rs`） |
| `move_anim_after.rs` | 改后那一趟的 `move_anim.rs`（`sha256 = e9bfb6d29a2e…`，与最终工作树相同） |
| `align_scan.py` | 逐招 `rom[i]` vs `ours[i+off]`（off = −2…+2）总像素，两趟都有 |
| `app_tests.log`、`data_tests.log` | 1 506 / 321 |
| `oracle/`、`oracle.log` | 15 场景视觉 oracle（逐张 0 px） |
| `content/`、`content.log` | 内容回归 37/37 |
| `selftest.log` | 四层自检 |
| `probe_before.log`、`sweep_{before,after}.log` | 原始日志（真机 + 端口逐条） |
