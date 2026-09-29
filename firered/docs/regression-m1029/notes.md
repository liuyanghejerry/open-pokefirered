# M1029 —— 把"立绘旋转"接上屏（同一个绘制通道的第二条轴）

起点 `93b98847`（M1028 的提交）。改动全部留在工作树（未提交、未 push）。

> **一句话结论**：`MoveAnim::mon_rotation()` 那个数值通道现在**有渲染器**了：
> `battle.rs` 的立绘绘制点吃一个新的 `drawn_mon_rotation()`（与 x/y **同一条通道、
> 同一帧 OAM 滞后**），采样走一支吃完整 OAM 矩阵的 `blit_affine_mon_matrix`。
> 真机对拍：PECK 的 `gOamMatrices` 读数（`matrixNum=2`，f6..f10 为
> `(255,18,-18,255) … (249,56,-56,249) …`）与端口的 `obj_affine_matrix(-768/-1536/
> -2304)` **逐值相同**，相位也对上（端口 drawn 5..9 ↔ 真机 6..10，`--align 1`）。
> 差分：PECK **8906 → 7158 px（−1748，−19.6%）**；把目标立绘那一块 32×32 的**另一处
> 旧账**（`gFlashingHitSplatSpriteTemplate` 的命中星，见 §3.3）挖掉之后，立绘在整支
> 动画上对真机**每帧只剩 6 px**（改前那 5 帧是 156…207 px）。LOW_KICK 一字不变
> （39388 px，它是 `AnimTask_RotateMonSpriteToSide`，本片没动）。15 张冻结场景逐张
> 仍 **0 px**。

---

## 1. 真机读数（`--monprobe`，M1029 给探针加了六列）

`tools/mgba/visual.lua` 的 `monsprites` 以前只 dump `struct Sprite` 的 x/y/x2/y2/…，
这一片加了 sprite 自己的 **OAM 旋转/缩放**那一路（行尾六列）：

* `affine` = `oam.affineMode`（`+0x00` 的 bit8..9；`3` = `ST_OAM_AFFINE_DOUBLE`，
  正是 `PrepareBattlerSpriteForRotScale` 给立绘设的那个）；
* `matrixNum` = 同一个字的 bit25..29（`struct Sprite` 的 `oam` 头一个 u32 里，
  `x:9 / matrixNum:5 / size:2` 的中间那 5 位）；
* `pa pb pc pd` = **硬件 OAM 里那个矩阵的四个 8.8 项**。位置不是猜的：
  `CopyMatricesToOamBuffer`（`src/sprite.c:462-472`）把矩阵 n 的 PA..PD 写进
  `gMain.oamBuffer[4n..4n+3].affineParam`，而整个 buffer 被 DMA 到 `0x07000000`，
  于是矩阵 n 的 PA 在 `OAM + 32n + 6`（PB/PC/PD 依次 +8）。mGBA 的 OAM 就是那块
  内存，`read16` 直接读得到。

PECK（真机 `--frames 40`，`/tmp/m1029/monprobe/report.json`）：

| 帧 | 立绘 `y2`（sprite 字段） | OAM 矩阵（`matrixNum=2`） | `c>>3` | 换算成 rot |
|---|---|---|---|---|
| f4 | 2 | — | | |
| f5 | 4 | — | | |
| f6 | 7 | `255, 18, -18, 255` | 2 | −768 |
| f7 | 4 | `253, 37, -37, 253` | 4 | −1536 |
| f8 | 2 | `249, 56, -56, 249` | 7 | −2304 |
| f9 | 0 | `253, 37, -37, 253` | 4 | −1536 |
| f10 | 0 | `255, 18, -18, 255` | 2 | −768 |

（两个候选基址 `02020284` slot 22 与 `0202063C` slot 8 逐值相同 —— 它们是同一个数组
的两个偏移视图，M1027 已经这么记过。`c>>3` 那一列是 `SetBattlerSpriteYOffsetFromRotation`
的 `|c| >> 3`：它逐值等于 `2 4 7 4 2` —— 也就是**同一次写**里 `y2` 在 f4..f8 上那一串
（矩阵本身在 f6..f10 才读到，见 §6.4）。**这就把"矩阵"和"y2 补偿"钉成同一次写的两个面**。）

**端口的 `obj_affine_matrix` 与真机逐值相同**：`rot = -768` → `(rot as u16) >> 8 = 0xFD = 253`
→ `sine_table[253] = -18`、`sine_table[(253+64)&0xFF] = 255` → `(255, 18, -18, 255)` ✓；
`-1536`（index 250）→ `(253, 37, -37, 253)` ✓；`-2304`（index 247）→ `(249, 56, -56, 249)` ✓。

端口逐帧（`monprobe_port`，`battle.anim` 的新字段 `rot` / `rot_drawn`）：

```
port frame : 4      5      6      7      8      9   10…
rot (live) : -768  -1536  -2304  -1536   -768    —    —     ← = 真机 gSprites 的同帧写
rot_drawn  :  —    -768   -1536  -2304  -1536  -768   —     ← 这一帧画出去的（滞后一帧）
真机 OAM   :  —      —    -768   -1536  -2304  -1536 -768   ← f6..f10
```

即：**`--align 1` 之下端口画的正是真机 OAM 那一串**（端口 drawn f ↔ 真机 f+1）。

---

## 2. 改了什么

| 文件 | 改动 |
|---|---|
| `crates/firered-app/src/move_anim.rs` | 新增 `drawn_rotation: Option<(usize, i32)>` 字段（`tick()` 开头与 `drawn_shakes` 同一处快照）+ `pub fn drawn_mon_rotation()`；`mon_rotation()` 的文档改成"任务自己的写、比屏幕早一帧"；`RotateMonToSide` 与那支单测的注释同步 |
| `crates/firered-app/src/battle.rs` | `blit_affine_mon` 加一个 `rot: Option<i32>` 形参（`None` = 老的对角矩阵，逐像素不变）；新 `blit_affine_mon_matrix`（吃完整 `(a,b,c,d)`）与 `mon_affine_matrix(scale, rot)`；`Battle::debug_mon_sprite_rotation()`；三处立绘绘制点接上（敌 **emerge** 分支、敌 **收球 resample** 分支前的旋转分支、我方的 affine 分支） |
| `crates/firered-app/src/game.rs` | `battle.anim` 探针多 `rot` / `rot_drawn` 两个字段（`{enemy, player}`）；Nidoran 开场那处 `blit_affine_mon` 传 `None`（它没有旋转） |
| `tools/mgba/visual.lua` | `monsprites` 行尾加 `affine matrixNum pa pb pc pd`（§1） |
| `scripts/move_anim_sweep.py` | `read_monprobe` 认新列；`--monprobe` 多打印/落一份 `monprobe_rot`（只列矩阵≠单位阵的帧） |

**绘制点的改法**：立绘以前是"对角矩阵 `pa = 0x10000/m`"的仿射采样；旋转只是把那个矩阵
换成 `SetSpriteRotScale` 真正写下去的那一个：

```rust
let matrix = rot.map_or((pa, 0, 0, pa), |rot| mon_affine_matrix(m, rot as u16));
// 采样：u = ((a*dx + b*dy) >> 8) + 32,  v = ((c*dx + d*dy) >> 8) + 32（盒心为原点）
```

`mon_affine_matrix(m, 0)` 恰好等于老的 `pa`（`(256 * pa) >> 8 == pa`），所以**旋转为 0
时两条路逐像素等价**；不过代码里仍然只在 `rot` 非 `None` 时才走矩阵那支，冻结场景
看到的是与 M1021 之后**逐字相同**的路径（15 张 0 px 就是这一点的证据）。

**一帧滞后**：`tick()` 开头与 `drawn_shakes` 同一处快照 `drawn_rotation = mon_rotation()`
—— 与 x/y 共用同一条规则、同一帧。我方侧的旋转也接上了（`RotateMonToSide` 的镜像那
一半会点到玩家侧），但当前没有招式脚本用到（PECK/COUNT 都是 ANIM_TARGET）。

**没碰**：`blit_affine_mon` 的对角路径、`debug_mon_sprite_offsets`、影子的"不跟 y"规则
（M1021 §2）、把立绘放在别的 sprite 上面的层序。

---

## 3. 差分

### 3.1 五招逐帧（`/tmp/m1029/sweep_{before,after}`，真机串行，`--align 1`）

| 招式 | 真机帧 | 端口帧 | 总差改前 | 总差改后 | 变差帧 |
|---|---|---|---|---|---|
| **PECK** | 30 | 30 | 8 906 | **7 158（−1 748，−19.6%）** | **0** |
| LOW_KICK（对照，`AnimTask_RotateMonSpriteToSide`，端口还是 Fixed） | 32 | 37 | 39 388 | 39 388（**0**） | 0 |
| COUNT（同一支任务的名字） | 30 | — | — | — | 端口"no animation started"，两版一样 |

PECK 逐帧（rom 帧号，px）：

| rom | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 改前 | 600 | 791 | 984 | 877 | 984 | 791 | 600 | 493 | 600 | 493 | 600 | 493 | 600 |
| 改后 | 600 | **493** | **600** | **493** | **600** | **493** | 600 | 493 | 600 | 493 | 600 | 493 | 600 |

改后的 493/600 是**另一处旧账**（§3.3），与旋转移除得干干净净：把那个 32×32 的盒
（`150..183 × 32..69`）挖掉之后，逐帧对角比：

| rom f ↔ port f−1 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 改前 px | 0 | 6 | **156** | **203** | **207** | **203** | **156** | 6 | 6 | 6 | 6 | 6 |
| 改后 px | 0 | 6 | **6** | **6** | **6** | **6** | **6** | 6 | 6 | 6 | 6 | 6 |

**相位与矩阵都在这里对上**：5 帧倾斜（rom 6..10）改前每帧还剩 156–207 px 的立绘差，
改后全部落到那 6 px（≈ 立绘边缘一两个抗锯齿行的常数残差，全片每帧都有）。

### 3.2 真机 vs 端口：`rot` 序列（对拍表）

§1 的两张表并排就是：端口 `rot_drawn` 的 `-768 -1536 -2304 -1536 -768`（port 5..9）
= 真机 OAM f6..f10 的 `(255,18,-18,255) …`，`--align 1` 一格不差；
端口 `rot`（live）的同一串 = 真机立绘 `y2` 的 `2 4 7 4 2`（f4..f8，M1027 已量）。
改前端口这两列恒 0（`battle.anim.rot` 不存在、`rot_drawn` 恒 None）。

### 3.3 剩下的 493/600 px 不是旋转：`gFlashingHitSplatSpriteTemplate`

改后剩下的差**全部**落在一个 32×32 的盒上（`x 152..181, y 36..67`），形状是
四瓣对称、中间带环的"星"，而且**在没有倾斜、没有 y2 的帧上（rom 5、11..17）一模一样**
——即它与本片无关：

* PECK 的脚本只造两样东西（`data/battle_anim_scripts.s:6305-6312`）：
  `createvisualtask AnimTask_RotateMonToSideAndRestore` 与
  `createsprite gFlashingHitSplatSpriteTemplate, ANIM_TARGET, 3, -12, 0, ANIM_TARGET, 3`；
* 那个 sprite 中心 = 目标立绘中心 + (−12, 0) = `(164, 52)`，正好是这个盒的中心；
* **端口把它画在立绘之上**（端口没有 OAM 优先级模型：动画 sprite 一律在立绘之后画，
  `battle.rs:16916-16917` 的注释就是这么记的），真机那颗星在立绘**后面**。两边的
  像素读法：
  * 端口 f1（星上屏之前）在这个盒里画的正是立绘的头，与**真机 f5**同一块**逐像素相同
    （0 px）**；
  * 星一上屏（端口 f4 ↔ 真机 f5）同一块就整块变红，diff 594 px —— 即真机在 f5
    "星在、但盖不住头"，端口是"星盖在头上面"，差的正是那圈轮廓。

**M1027 §3.4 的结论要改一句**：那 8 906 px 里"剩下的就是 ±12.6° 的旋转本身"只对了一部分
—— 旋转占 1 748 px，剩下 7 158 px 是这一颗命中星（13 帧 × 493/600）。下一批修它要么给
端口补一层"动画 sprite 的优先级"，要么把这一族 splat 的绘制顺序按 `oam.priority` 排；
**别**以为是旋转没对上。

---

## 4. 单测（app 1 498 → **1 499**）

| 测试名 | 位置 | 钉住什么 |
|---|---|---|
| `battle::tests::the_foe_sprite_tilts_with_the_rotation_one_frame_late` | `battle.rs`（M1021 那支的紧后面） | **像素级 + 滞后级**：真 PECK 脚本逐帧断言 (a) 绘制点读的就是 `drawn_mon_rotation()` 的敌方那一半；(b) 这一帧画的是**上一帧的写**；(c) 从帧缓冲里**投票**选"屏上是哪个角度"——把 art 按候选矩阵（`None`/±768/±1536/±2304）采样、数落点颜色对上的像素，argmax 必须是画出去的那个；(d) 写入帧（live 已非零、drawn 还是 0）上 argmax 必须是"不倾斜" |
| `move_anim::tests::anim_task_rotate_mon_to_side_walks_pecks_rotation`（扩写） | `move_anim.rs` | 原有 `y2` 与 live rot 之外，加 `drawn_mon_rotation()` 的逐帧序列（`None -768 -1536 -2304 -1536`）与"drawn(N) == live(N−1)"，以及脚本 `end` 之后那一帧的冻结行为 |

**反证（实测，两次都当场还原）**：

1. 把 `debug_mon_sprite_rotation()` 直接 `return (None, None)`（= 绘制点拿不到旋转）：
   同一支测试红在**通道断言**上 —— `left: None / right: Some(-768)`。
2. **只**把绘制点那两个形参改成 `(None, None)`（通道照旧、只是不用它）：红在**像素断言**上：

```
assertion `left == right` failed: the tilt on screen is the drawn rotation, not the square
blit (520 px matched the tilted box, 520 the untilted one)
  left: None
 right: Some(-2304)
```

即这支测试钉的确实是"绘制点把旋转画出去了"。正常跑时那两个数是 **556（倾斜）对 136（不倾斜）**、
滞后帧 **505 对 ≤505**（argmax 落在"不倾斜"）—— 判别力足够，没有靠阈值硬凑。

---

## 5. 门控（全部在改后重跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1 499 / 0 / 10**（基线 1 498 + 本片 1 支） | `/tmp/m1029/app_tests.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 / 0** | `/tmp/m1029/data_tests.log` |
| 视觉 oracle（15 场景） | `visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim{,_pound,_sting,_watergun,_growl,_jumpkick,_stringshot,_earthquake,_earthquake_terrain,_fissure},battle_throw,battle_oak_page,battle_transition` | **15/15 逐张 0 px**、`strict_ok`/`calibration_ok` 都 true（`rom_self_zero 0`/`ours_self_zero 0`/`injection_detected 64 px`），168.4 s | `/tmp/m1029/oracle/report.json` |
| 招式差分 | `move_anim_sweep.py --moves PECK,LOW_KICK --frames 240 --states /tmp/m1027/sweep_before/states` | §3.1（改前 8 906 / 39 388 → 改后 7 158 / 39 388） | `/tmp/m1029/sweep_{before,after}/` |
| 四层自检 | `move_animation_differential.py --selftest` | **四层全 PASS**；第 1 层 `356 moves, frames + SFX identical`；第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（与 M1027/M1028 同一组数字，基线文件未改），并打出 `6 name(s) since implemented: …` | `/tmp/m1029/selftest.log` |
| 内容回归 | `content_regression.py --output /tmp/m1029/content` | **37/37 pass** | `/tmp/m1029/content/report.json` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1029/battery` | **全部阶段 PASS、30 分 30 秒**；`oracle` 876 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 326 s / **16/16**、`move_anim` 四层 PASS | 证据 `/tmp/m1029/battery/`，日志 `/tmp/m1029/battery-run.log` |

阈值/断言一个都没放宽；`--selftest` 单独跑（它会把 release 二进制打回无 feature 版，
M1025 §7.2）—— **它跑在最后**，所以上面那几趟差分/探针/oracle 用的都是带
`debug-server` 的 release 二进制（源码与最终工作树一致：`--selftest` 之后源码只多了一行
`--monprobe` 的帮助文本）。

---

## 6. 坑 / 与作业单预期不符的地方

1. **`RotateMonSpriteToSide` 还是不转**：DOUBLE_EDGE / FURY_ATTACK / LOW_KICK /
   SKULL_BASH / ARM_THRUST 用的是 `AnimTask_RotateMonSpriteToSide`（同一个 `_Step`、
   同样 `SetSpriteRotScale(0x100,0x100,data[3])`），但端口这一支在
   `cmd_createvisualtask` 里仍落在 **`Fixed` 的帧数账**（`move_anim.rs:6015` 一带），
   一次都不写 rotation — 所以 LOW_KICK 的 39 388 px 一字不变。**它不是绘制通道的事，
   是数值通道缺一支任务**（M1021 §8.1 的 `TranslateMonElliptical` 同一类）。下一批入口。
2. **`COUNT` 在端口侧"no animation started"**：真机 30 帧、端口一帧都没有（两版一样），
   和本片无关 —— 记为既有的场景/选招缺口，没查。
3. **`drawn_mon_rotation` 在脚本 `end` 之后会冻住**：`tick()` 在 `active == false`
   时早退（M1020 §3.5），于是快照停在最后一个**任务自己写**的值（PECK 是 −768，而
   任务最后一调用写的是 0）。屏幕上没有后果：`battle.rs` 在 `!MoveAnim::tick()` 的
   **同一帧**就把 `move_anim` 丢掉（`battle.rs:4652`/`:4717`），渲染器读不到这个陈旧值；
   单测把这条如实钉住了（`"frozen at the end"`）。
4. **真机 OAM 矩阵比 `gSprites[].y2` 晚两帧读到**（§1 的表：y2 在 f4..f8、矩阵在
   f6..f10，两者是同一次写的两面）。那是探针的读数相位（OAM 是 DMA 过去的 staging
   拷贝），不是 ROM 的行为差；**判据用像素**：`--align 1` 下端口画出去的那一串与
   真机 OAM 的 f6..f10 一格不差，而且挖掉命中星之后每帧只剩 6 px（§3.1）。
   下一批要读 OAM 矩阵时别按"同帧"去对 `y2`。
5. **命中星（§3.3）**：PECK 残差的大头，属于"图层序"旧账 —— 端口把
   `gFlashingHitSplatSpriteTemplate` 画在立绘之上，真机它在立绘后面（端口没有
   OAM 优先级模型，动画 sprite 一律最后画）。修它要给这一族 splat 的绘制顺序补上
   `oam.priority`，是另一片的事。
6. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。

---

## 7. 怎么复核（父代理用）

```
cd firered
git diff --stat                      # battle.rs / move_anim.rs / game.rs / visual.lua / move_anim_sweep.py
cargo test -p firered-app --lib      # 1499 / 0 / 10
cargo test -p firered-data --lib     # 321 / 0
python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,... --output /tmp/x-oracle
python3 scripts/move_anim_sweep.py --moves PECK,LOW_KICK --frames 240 \
    --states /tmp/m1027/sweep_before/states --output /tmp/x-sweep   # PECK 7158
python3 scripts/move_anim_sweep.py --monprobe --moves PECK --frames 40 \
    --states /tmp/m1027/sweep_before/states --output /tmp/x-probe  # OAM 矩阵 + 端口 rot
python3 scripts/move_animation_differential.py --selftest           # 四层（单独跑！）
python3 scripts/content_regression.py --output /tmp/x-content       # 37/37
```

## 8. 证据清单（`/tmp/m1029/`）

| 路径 | 内容 |
|---|---|
| `monprobe/`、`monprobe.log` | 真机 `gSprites` 的 x2/y2 **与 OAM 矩阵六列**、端口逐帧 `battle.anim`（`rot`/`rot_drawn`） |
| `sweep_before/`、`sweep_before.log` | 改前（`93b98847` 的二进制）PECK+LOW_KICK 逐帧差分 |
| `sweep_after/`、`sweep_after.log` | 改后同一批真机帧 |
| `app_tests.log`、`data_tests.log` | 1 499 / 321 |
| `oracle/`、`oracle.log` | 15 场景视觉 oracle（§5 表） |
| `selftest.log`、`content/` | 四层自检 / 内容回归（§5 表） |
