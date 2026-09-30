# M1034 —— 地形 y 通道：`gBattle_BG3_Y` 的晃动真的上屏

起点 `8b8eba01`（M1033 的提交）。改动全部留在工作树（未提交、未 push）。
入口是 M1027 §3.2：`AnimTask_ShakeBattleTerrain` 写的地形 y **数字对、画面不动**
（端口的地形资产 272×160 只有左右余量，`battle.rs` 的 `blit_bg` 也只做水平位移）。

> **一句话结论**：地形资产 272×160 → **272×168**（上下各 4 行**地图真行**：BG3 的
> 地图是 32 tile=256 px 高、负向滚动在那里回绕，所以上面那 4 行是地图自己的
> 252..255 行）；`blit_bg` 多一个 `dy`（读 `terrain_y()`，与 x 同一条通道、同一处、
> 0 就逐像素不动）；ROCK_TOMB 的逐帧差分 **355 814 → 279 728 px（−76 086，−21.4%）**。
> 光接渲染器**总数一分不降**（355 814 → 355 814）——真正的账在一条**任务语义
> bug**：ROM 的 `gBattle_BG3_Y == -tYOffset` 是 `u16` 与负 `int` 比、**永远为假**，
> y 一旦被推到 `-yOffset` 就一直保持到任务销毁；端口原来按源码读成"中间会回 0"，
> 于是每修好 1 帧又弄坏 1 帧。真机逐帧读数（`0x02022982`）把这条钉死了。

---

## 1. 真机读数：`gBattle_BG3_X`/`_Y` 逐帧 + 抓帧

### 1.1 探针与地址

`tools/mgba/visual.lua` 新增一条驱动命令（M1034）：

```
bgscroll <count> <path>     # 与 animshots/monsprites 同一批帧
                            # （waitanim 起、gAnimScriptActive 倒就停）
                            # 每帧一行：frame  bg3_x  bg3_y（有符号 16 位）
```

**踩到的坑**：BG3 的两个滚动**寄存器**.是**只写**的 —— mGBA 上读
`0x0400001C`/`0x0400001E`（`read8` 两半拼）返回的是开路噪声：实测同一帧两个寄存器
读回同一个随机值（`0x1C18`/`0x4008`/`0xBC01`/`0xD0FA`…），换帧还变。所以探针读的是
`VBlankCB_Battle` 每帧拷进去的那两个**全局量**（battle_main.c:1658-1659 是唯一写入者）。

地址不是猜的：把 EWRAM 逐帧 dump 一遍（120 帧 × 256 KB，`emu:readRange`），筛"恰好
在那几帧等于 `-2` 的相邻 `u16` 对"，只剩一对：

* `gBattle_BG3_X` = **0x02022980**、`gBattle_BG3_Y` = **0x02022982**
  （`EWRAM_DATA u16`，battle_main.c:117-118）；
* 对得像：`0x02022980` 在 frame 7-24 的 `-2/+2` 交替**就是** sweep 量到 0 px 的那
  18 帧（横摇组）；`0x02022982` 只在四组 y 的帧上等于 `-2`。

### 1.2 读数（ROCK_TOMB，`waitanim` 起 120 帧）

```
frame : bg3_x bg3_y
  @  7 +2:  x= -2 y=  0        ← 横摇组 [2,0,10,1]：9 次翻转、18 帧
  @  9 +2:  x=  2 y=  0
  …              （每 2 帧翻一次）
  @ 23 +2:  x= -2 y=  0
  @ 36 +4:  x=  0 y= -2        ← y 组 [0,2,3,1] #1
  @ 56 +4:  x=  0 y= -2        ← #2
  @ 76 +4:  x=  0 y= -2        ← #3
  @ 96 +4:  x=  0 y= -2        ← #4
```

即 **y 每组 `-2` 保持 4 帧**、每组相隔 20 帧；`+yOffset`（+2）**一帧都不出现**
（init 写的 +2 在同一帧里就被第一次翻转覆盖掉了，和端口"创建帧跑两次体"的模型一致）。
真机的那张 `tasks.tsv` 也把**任务自己**的账照出来了（`--gateprobe`，func `080BA4D1`）：

```
frame  d0 d1 d2 d3      = tXOffset tYOffset tNumShakes tTimer
  36    0  2  2  1      ← 翻转；tNumShakes 3→2
  37    0  2  2  0      ← 只是倒计时
  38    0  2  1  1      ← 又翻一次（但 y 还是 -2，见 §1.4）
  39    0  2  1  0
```

### 1.3 抓帧与"多出来的行是什么"

同一批帧的 PNG 在 `/tmp/m1034/sweep_after/rom/ROCK_TOMB/0NN.png`（`animshots`）；
把每张 ROM 帧按 **5 bit/通道量化**逐行与资产对齐（避免 ROM 与端口 1 个色阶的抖动
把判据淹掉）：

| rom 帧 | 场地最好对齐到 | 帧间变化 |
|---|---|---|
| 33–36 | 资产视角行偏移 **0** | — |
| **37–40** | **-2**（资产第 `vmargin-2 = 2` 行起，即地图 254/255 行 + 视图） | 36→37 变 **9 678 px**（整场），37→38/39/40 **0 px** |
| 41–44 | 0 | 40→41 变 9 678 px |

—— 也就是"多出来的那 2 行"就是**地图自己的行 254、255**（BG3 的图高 256 px 回绕），
不是补边、不是复制边缘行；`scripts/verify_battle_art.py` 的 20 张逐字节复核是同一件事
的独立复算（`RESULT: 0 diffs`，含新加的上下余量）。

### 1.4 这条读数顺手照出的**任务语义 bug**

真机的 y 是 `-2, -2, -2, -2`（一整个保持），而 `tasks.tsv` 里 `tTimer` 明明每 2 帧翻
一次、`tNumShakes` 走 3→2→1 —— 也就是说**翻转发生了、寄存器没动**。原因是源码那行：

```c
if (gBattle_BG3_Y == -gTasks[taskId].tYOffset) gBattle_BG3_Y = 0;
else                                            gBattle_BG3_Y = -gTasks[taskId].tYOffset;
```

`gBattle_BG3_Y` 是 **`u16`**、`-tYOffset` 是负的 `int` ⇒ 左值提升后是
`65534 == -2`，**永远为假**，每次都走 `else` 再写一遍 `-yOffset`；那个"中间的 0"
只有**销毁那一次**的 `gBattle_BG3_Y = 0` 才会出现。X 那半边不受影响（比的是
`X == tXOffset`，正数，行为与源码读法一致 —— 18 帧逐像素 0 px 就是它的证据）。

端口的 `ShakeBattleTerrain::step` 原来按源码字面读（`bg3_y == -y_offset → 0`），
所以每组的 y 只保持 **2 帧**、中间插一个 0。改法是照 ROM 的算术：
`self.bg3_y = -self.y_offset;`（`yOffset = 0` 的两招两种写法同值）。

---

## 2. 资产加高（口径）

`tools/firered-asset-converter/convert.py`：

* 新增 `BATTLE_VMARGIN = 4` / `BATTLE_ASSET_H = 160 + 2*4 = 168`；
* `compose_battle_bg(ref, gfx_dir, pal_rel, width, hofs, height, vofs)` 泛化：
  逐输出行算地图行 `(oy + vofs) % (32*8)`（**地图 32 tile = 256 px 高，在这里回绕**），
  再 `divmod(..., 8)` 得到 tile 行与行内像素（`-4` 不是 8 的倍数，所以一个输出 tile 行
  会跨两个地图行 —— 循环因此按输出行走，x 那半边一个像素都没动）；
* `extract_battle_terrain` 用 `compose_battle_bg(..., BATTLE_ASSET_W, -BATTLE_MARGIN,
  BATTLE_ASSET_H, -BATTLE_VMARGIN)`，`index.json` 的 `height` 同步写 168。

**每个地形上下各 4 行**：

| 资产行 | 内容 |
|---|---|
| 0..3（上余量） | 地图行 **252..255**（回绕到 256 px 图的末尾） |
| 4..163 | 地图行 0..159（= 原来的整张资产，逐字节相同） |
| 164..167（下余量） | 地图行 **160..163** |

20 个 `.bin`：**174 080 → 182 784 B**（272×160×4 → 272×168×4），`index.json` 20 条
`height: 160 → 168`。

**关键不回归**：新资产第 4..163 行与旧资产第 0..159 行**逐字节相同（20/20）**，
所以 scroll 0 的画面一个像素都不变（oracle 15/15 逐张 0 px 是这条的门）。

**为什么是 4**：`AnimTask_ShakeBattleTerrain` 的 `yOffset` 在全部脚本里只有 0 与 2
（四组 `0,2,3,1`），4 = 最大幅度 + 2。更大的滚动（`AnimTask_MoveSeismicTossBg` 的
`+=`、`AnimTask_UpdateSlidingBg`）端口还没建模，真出现会被 `clamp` 夹边 —— 与 x 越过
16 px 余量时的行为一致（M881 的既有口径，本片没动）。

---

## 3. 渲染层

| 位置 | 改动 |
|---|---|
| `battle.rs` 的 `blit_bg` | 多一个 `dy` 形参；行号 `row = (vmargin + y + dy).clamp(0, height-1)`，其中 `vmargin = (height - SCREEN_H)/2`（240×112 的特效底图 height < 160 ⇒ vmargin 0、dy 0，行为与原来逐像素相同） |
| 同一个 `blit_bg` 的调用点 | 地形那一路传 `terrain_scroll_y`（= `MoveAnim::terrain_y()`），与 `terrain_scroll`（x）**同一处、同一条通道**、scroll 0 时不动 |
| `firered-data::BattleTerrainImage` | 新增 `TERRAIN_VIEW_H = 160` 与 `vmargin()`（`(height-160)/2`，`margin()` 的镜像）；`view_pixel(x, y)` 的"屏幕坐标"语义不变（内部加 `vmargin`） |
| `double_battle.rs::draw_field` | 行下标加 `vmargin`（原来直读 `pixels` 会把整个场上移 4 行） |
| `battle.rs` dex"重建背景"那一层 | 源行 `vmargin + src_y`（M881 同型的直读点） |
| `double_battle.rs` 两处测试里的"取地形像素" | 改走 `view_pixel`（语义与原来相同） |

**没动 x**：`terrain_column` 的公式、`blit_bg` 的 `dx` 通路、`terrain_x()` 的写入者
都没有改动；`battle.rs` 里唯一新增的 `*_sprite_*` 之外的读者就是 `terrain_y()`。

---

## 4. 差分（真机 vs 端口，`--align 1`，同一批 states、同一 240 帧上限）

| 口径 | 改前（M1027 的 `sweep_after`） | 改后 | |
|---|---|---|---|
| 总差 | **355 814** | **279 728** | **−76 086（−21.4%）** |
| 四个 y 组（rom 36–40 / 56–60 / 76–80 / 96–100） | 每组 4 帧满场 9 994 px | 每组 **3 帧修好**（9 994 → 318/778/1 305/1 153，bbox 只剩那块石头） | 每处 +9 676 |
| 变好的帧 / 变坏的帧 | — | 12 帧（−114 129）/ 4 帧（+38 043） | |
| 端口帧数 / 真机 | 159 / 173 | 159 / 173 | 未动 |

**中间那一步必须记下来**：只把渲染器接通（资产 + `dy`）、任务语义还是旧的时候，
总数**一分没降**（355 814 → 355 814）：端口的 y 只保持 2 帧，正好"修好 1 帧、弄坏
1 帧"（rom 36 从 318 变 9 994、rom 37 从 9 994 变 318，四组各一次）。把 §1.4 的语义
修对之后才是 −21.4%。

**剩下的 2 帧/组**（rom 36 与 rom 40，各 +9 676）是**脚本相位**：端口那条尾巴整体
早一帧（落石那一串本来就有一帧相位账，M1027 §3.3/§4.3）。它与渲染无关：**相位对上的
那 3 帧，整个 battle 场地逐像素 0 px**，全部差异只剩那块石头（318 px，
bbox x 184–208 / y 50–73；第 2、3、4 组是 778 / 1 305 / 1 153 px，同型）——
也就是说"资产那 4 行 + blit 的 dy"和 ROM 的画面**逐像素相同**。

ROCK_TOMB 的 `--frames 240` 逐帧表：`/tmp/m1034/sweep_after/report.json`。

---

## 5. 视觉 oracle（15 场景，改后）

**15/15 逐张 0 px**、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]`，
`exit 0`（`/tmp/m1034/oracle/report.json`）。含三张地形摇的：

```
bedroom 0 · battle_turn 0 · battle_move_anim 0 · _pound 0 · _sting 0 · _watergun 0
_growl 0 · _jumpkick 0 · _stringshot 0 · **_earthquake 0 · _earthquake_terrain 0 ·
_fissure 0** · battle_throw 0 · battle_oak_page 0 · battle_transition 0
```

这三张是 x 通道的（`yOffset = 0`），它们逐张 0 px 证明**加高资产没有动 scroll 0**；
y 通道的像素证据在本片的单测（§6）与差分（§4）里。**阈值一个都没放宽**（oracle 一律
严格）。

---

## 6. 单测与反证

| 测试 | 位置 | 钉住什么 |
|---|---|---|
| `battle::tests::the_terrain_field_rides_the_vertical_scroll`（新） | `battle.rs` | **像素级**：ROCK_TOMB 的 `[0,2,3,1]` 组第一帧（`terrain_y() == -2`）的画面上，凡"两像素滚动能分辨"的像素（13 199 个）里 **11 878 个（90.0%）**是**移位后**那一行、只有极少数是原位；反证见下 |
| `move_anim::tests::anim_task_shake_battle_terrain_toggles_and_restores`（改） | `move_anim.rs` | y 序列按真机读数改成 `-2, -2, -2, -2, 0`（原 `-2, -2, 0, 0, 0`）；x 那 9 次 `±2` 与"第十次同帧清零自毁"一个字没动 |
| `firered-data::battle_bg::tests::every_terrain_has_a_screen`（改） | `battle_bg.rs` | 20 个地形 `vmargin() == 4`、`(width, height) == (240+2*margin, 160+2*vmargin)`、`pixels.len()` 对得上 |

**反证（实测）**：把 `blit_bg` 的地形调用点里的 `terrain_scroll_y` 临时换成 `0`
（只关 y、其余一字不动）—— 同一支测试红在**像素断言**上：

```
the field shows the shifted rows (0/13199)
```

即它钉的确实是"绘制点把 y 画出去"，而不只是"函数返回了 y"（0/13199 也说明
"能把两种行分开"的像素一个都没落在正确的那一行）。临时改动当场还原，
最终 `git diff` 里 `battle.rs` 只有 §3 那几处。

---

## 7. 门控（改后重跑）

| 门 | 命令 | 结果 |
|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1507 passed / 0 failed / 10 ignored**（基线 1506 + 本片 1 支） |
| 单测 data | `cargo test -p firered-data --lib` | **321 passed / 0 failed** |
| 战斗美术复核 | `python3 scripts/verify_battle_art.py` | **`RESULT: 0 diffs`**、exit 0（20 背景 272×168 逐字节 + 148 立绘 + 12 界面元素） |
| 视觉 oracle（15 场景） | `python3 scripts/visual_oracle.py --scenes …` | **15/15、逐张 0 px**、`strict_ok` |
| 招式差分 | `python3 scripts/move_anim_sweep.py --moves ROCK_TOMB --frames 240 --states /tmp/m1027/sweep_before/states --output …` | 355 814 → **279 728** |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1034/content` | **37/37 pass**、exit 0 |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**（第 4 层 576/155/109 与 M1027 同） |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1034/battery` | **全部阶段 PASS、30 分 23 秒**；`oracle` 889 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 289 s / **17/17**、`move_anim` 四层 PASS | 证据 `/tmp/m1034/battery/`，日志 `/tmp/m1034/battery-run.log` |

**构建时间线（免得对不上）**：`sweep_after` 07:39:43（含 y 语义修复）、oracle
07:40:39 起（同一份 release 二进制，构建于 07:40:5x，**含全部行为改动**）、
之后再动的只有：`battle.rs` 那条**单测阈值**（07:42，测试专用）、`visual.lua` 的
`bgscroll` 探针（07:42，oracle 不用它）、`verify_battle_art.py` 自己的纵向口径
（07:44，脚本）+ 文档。也就是说 §7 每一行的结果都落在**同一份行为代码**上。

---

## 8. 坑 / 与作业单预期不符

1. **"接上渲染器"不等于"差分下降"**（§4）：本片最容易走错的一步。端口 y 的
   *保持长度* 是错的（源码字面读法），渲染一通，总数原封不动。
2. **作业单说的 "rom 8–25 那 18 帧"是横摇组**（M1027 起就逐像素 0）。y 的四组在
   rom 36–40 / 56–60 / 76–80 / 96–100（各 4 帧）。
3. **BG 的滚动寄存器是只写的**：mGBA 读回来是噪声（§1.1），要读就得读全局量；
   地址靠"EWRAM 逐帧 dump + 值模式"找（`0x02022980/0x02022982`）。
4. **ROM 与端口的 PNG 有 1 个色阶的系统差**（ROM 高 1）：直接 `==` 比会被淹掉，
   要么 5 bit 量化（oracle/sweep 的口径），要么按 ≥8 判。
5. `--selftest` 按 M1025 §7.2 的记录会把 release 二进制打回无 feature 版，所以它排在
   最后跑（本片遵守）；这一趟它**没有 relink**（二进制 mtime 停在 oracle 那次的
   07:46，自检用的就是那一份），所以 `target/release/firered-app` 现在仍然是
   带 feature 的、与 §7 各行同源的构建。

---

## 9. 遗留 / 下一批入口

1. **每处还剩 2 帧**（+9 676/组 = 总共 +38 043）是**脚本相位**：端口整条尾巴早一帧。
   M1027 §4.3 已经把它记成"`waitforvisualfinish` 2 帧轮询 vs ROM 每帧重判"的共用账
   —— 动它要全量重跑，仍应单独一片；本片没有为了总数好看去动相位。
2. **yOffset 更大的招**没有素材可比：`BLAST_BURN`/`HYPER_VOICE` 传 0（通道通了但它们
   本来就不动）；`AnimTask_MoveSeismicTossBg`/`AnimTask_UpdateSlidingBg` 的 `+=`
   （SEISMIC TOSS / SKY UPPERCUT）端口还是 `Fixed`，真做起来 y 会远超 4 行，
   `BATTLE_VMARGIN` 要跟着加（20 个资源 + `index.json` 一条命令重生成）。
3. `--bgprobe` 这种"一次跑完读数 + 抓帧"的入口目前在 `/tmp/m1034/bgprobe.py`（用
   sweep 的驱动件 + 新的 `bgscroll` 命令拼出来的），没有并进 `move_anim_sweep.py`
   的 flag 表；要常用的话按 `--monprobe`（M1017）的样子加一个即可。
4. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。

---

## 10. 证据清单（`/tmp/m1034/`）

| 路径 | 内容 |
|---|---|
| `bgprobe/rom/ROCK_TOMB.bgscroll.tsv`（副本 `evidence/ROCK_TOMB.bgscroll.tsv`） | **真机逐帧 `gBattle_BG3_X`/`_Y`**（§1.2 的表） |
| `evidence/bgscroll_registers-garbage.tsv` | 第一次尝试：直接读 BG3 寄存器的**噪声**（"只写"那条坑的原始记录） |
| `evidence/ROCK_TOMB.tasks.tsv`、`ROCK_TOMB.gates.tsv` | `--gateprobe` 的真机 `gTasks` 表（§1.4 的 `tNumShakes`/`tTimer`） |
| `ewram/ewram.bin`、`ewram_dump.py`、`visual_mem.lua` | 找 `gBattle_BG3_X/Y` 地址那一趟（逐帧 256 KB EWRAM dump + 临时 `ewram` 命令的 lua 副本） |
| `sweep_before/` | 本片的"中间态"差分（渲染接通、语义未修）：355 814 |
| `sweep_after/`、`sweep_after.log` | **最终差分 279 728** 的逐帧表与两侧 PNG |
| `evidence/sweep_m1027-report.json` | M1027 那一趟的逐帧表（本片的"改前"355 814 的原始出处） |
| `oracle/`、`evidence/oracle-report.json` | 15 场景视觉 oracle（逐张 0 px、strict） |
| `evidence/verify_battle_art.txt` | 战斗美术独立复核 `0 diffs` |
| `content/` | 内容回归 37/37 |
| `evidence/`（其余） | 单测/data/自检日志（见 §7 各行） |
