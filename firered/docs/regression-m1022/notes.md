# M1022 —— `AnimTask_TranslateMonElliptical*` 真的写 `x2`/`y2`（一族招式同时上屏）

起点 `32f8b9b4`（M1021 的提交）。改动全部留在工作树（未提交、未 push）。
入口是 M1021 §8.1：端口把这两个名字只当成"帧数"（`TaskMachine::Fixed`），**一次
`x2`/`y2` 都不写**，所以椭圆的横竖两轴一起没上屏。

> **一句话结论**：椭圆现在按 decomp 逐帧写 `x2 = Sin(data[5], 宽)`、
> `y2 = -Cos(data[5], 高) + 高`，`data[5] = (data[5] + 2^speed) & 0xFF`，整圈才减
> loop，归零则**同一帧**清 0 并自毁；`RespectSide` 非玩家侧取负。真机探针
> （QUICK_ATTACK）读到的八次体调用序列 `(16,2) (24,6) (16,11) (0,12) (-17,11)
> (-24,6) (0,0)` 与端口**逐帧一致**，并且**创建帧确实跑两次体**（init 自己的
> `func(taskId)` + 那一帧 `RunTasks` 那一趟）。像素上：**TAIL_WHIP 63 帧全 0 px**
> （73983 → 0，2 圈 64 次调用全对上）；QUICK_ATTACK 28994 → 27826（工具口径）/
> 30994 → 24569（本片量到的真对齐口径）；AGILITY 108993 → 88217 / → 51980。
> 顺带量到一条**工具口径**的问题：`move_anim_sweep.py` 的单一 `--align 1`
> 其实是**逐招不同**的（TAIL_WHIP 是 1 且 0 px，QUICK_ATTACK/AGILITY 是 0），
> 见 §5。

---

## 1. 改了什么

| 文件 | 改动 | 为什么 |
|---|---|---|
| `crates/firered-app/src/move_anim.rs` | 新增 `struct Elliptical` + `impl`（init 与 `_Step` 的逐行移植）、`TaskMachine::Elliptical` 变体与派发、`cmd_createvisualtask` 里的椭圆分支（替换原来的 `Fixed` 帧数账）、3 支单测、两处文档注释 | 见 §3 |
| `scripts/move_animation_differential.py` | `task_machine()` 里换成新的 `["calls", n]` 机器；`task_step()` 加 `calls` 分支；`createvisualtask` 处理里 `("shake", "calls")` 共用"创建帧再跑一次体"的分支 | 第 1 层差分逐招比帧数，不同步立刻红（M1020 §3.4 的坑）|

**没有**碰 `battle.rs`：椭圆写的还是 M1017/M1021 那个共享字段
（`MoveAnim::shakes[slot][0..1]`），绘制点早就在读它（`debug_mon_sprite_offsets()`
里的 `mon_shake()`，一帧 OAM 滞后），所以"写"做完就自动上屏。

**`Elliptical` 的形状**（`move_anim.rs:2208` 的结构体、`:2280` 的 `impl`、派发在
`:5378` 一带）：

* `new(slot, args, off)`：`period = 1 << clamp(args[4], 0, 5)`（**存 `2^speed`，
  不是 speed**）、`width = args[1]`、`height = args[2]`、`laps = args[3]`、
  `angle = 0`，然后跑一次体（decomp 的 init 结尾就是 `gTasks[taskId].func(taskId)`）；
* `step(off)`：先写 `x2 = sin_scaled(angle, width)`、`y2 = -cos_scaled(angle, height)
  + height`（**先取负再加高**，所以它是一条 0 → 高 → 0 的"抬起"，不是有符号位移），
  再 `angle = (angle + period) & 0xFF`，`angle == 0` 时 `laps -= 1`，
  `laps == 0` 时同一帧把 `[0, 0]` 写回去并自毁（返回 false）；
* 派发处再跑一次体（创建帧第二趟），被这一趟打死（`laps == 0`）就不入队；
* `slot` 走 `shake_slot(ShakeKind::Mon, arg(0))`（= `GetAnimBattlerSpriteId`）：
  单打里 partner id 解不出 sprite，ROM 那一支**不会**自毁（不像 shake 家族），
  所以端口丢写、照跑圈数；
* `lifetime()` = `calls - 1`（`calls = laps × 256/period`）：创建帧第一次 + 每秒一次，
  最后一次是自毁那次 —— 也就是 `visual_tasks` 里**占用**的帧数。

三个数字上的坑（都对过真机，见 §2/§3）：`data[5]` 是 u8（加完 `& 0xFF`）；
`data[3] == 0` 的判定在**写完之后**同一帧；创建帧的体调用**两次**。

---

## 2. 真机逐帧读数（探针原始）

`tools/mgba/visual.lua` 的 `monsprites`（M1017）在 M1021 那趟已经把 QUICK_ATTACK
的 `gSprites` 整表落盘在 `/tmp/m1021/monprobe/rom/QUICK_ATTACK.sprites.tsv`，
本片把相关的两槽原样摘出来（未改一个数字）：`/tmp/m1022/monprobe_quick_attack_slots17_20.tsv`。
本片**又完整重跑了一遍**（`move_anim_sweep.py --monprobe --moves QUICK_ATTACK
--states /tmp/m1017/sweep_final/states --output /tmp/m1022/monprobe`，
同一份 ROM/同一张 savestate），两趟读数**逐字节相同** —— 下面这张表就是新那趟的
`rom/QUICK_ATTACK.sprites.tsv`。fixture：
`AnimTask_TranslateMonEllipticalRespectSide, 2, ANIM_ATTACKER, 24, 6, 1, 5`，
frame 0 = `gAnimScriptActive` 立起来那一帧。

`gSprites` base `02020284`，攻击方立绘 = **slot 20**（`x=72 y=90`，
`anims=082349BC`），它的影子/拷贝 = **slot 17**（同 anims、同 x/y）：

| frame | slot 20 `x2,y2` | slot 20 `invisible` | slot 17 `x2,y2` | 备注 |
|---|---|---|---|---|
| 0–3 | 0, 0 | 0 | 0, 0 | 还没建任务 |
| **4** | **16, 2** | 1 | 16, 2 | **创建帧**（`monbg` 同帧把立绘藏进 BG1） |
| 5 | 24, 6 | 1 | 16, 2 | |
| 6 | 16, 11 | 1 | 16, 2 | |
| 7 | 0, 12 | 1 | 16, 2 | |
| 8 | −17, 11 | 1 | 16, 2 | |
| 9 | −24, 6 | 1 | 16, 2 | |
| **10** | **0, 0** | 1 | 16, 2 | 第 8 次调用：写完立刻清 0 并自毁 |
| 11–16 | 0, 0 | 1 | 16, 2 → 0, 0 | 任务已不在 |

**从这张表读出来的三件事**（都是 §1 实现里照着写的那几条）：

1. **创建帧跑两次体**。f4 上立绘已经是 `(16, 2)` = 第二次调用的值
   （`Sin(32, 24) = 16`、`-Cos(32, 6) + 6 = 2`）；如果只跑一次，f4 该是 `(0, 0)`
   而 f5 才是 `(16, 2)`。所以第一趟（init 自带的 `func(taskId)`）写下的 `(0, 0)`
   在那一帧结束前就被盖掉了 —— 与 `ShakeMon` 家族同一条规矩（M1017）。
2. **八次调用 = 一圈**（speed 5 → `period = 32`，`256/32 = 8`），落点
   `(16,2) (24,6) (16,11) (0,12) (-17,11) (-24,6) (0,0)`：
   第 1、2 次在 f4，第 3…8 次在 f5…f10。`Sin/Cos` 的取值与端口
   `firered_data::trig::{sin_scaled, cos_scaled}` **逐值相同**（含负数右移向下取整：
   `(-181×6)>>8 = -5` → `y2 = 5 + 6 = 11`）。
3. **收尾在 f10，且与最后一次写同帧**：第 8 次调用先写 `(-17, 11)`，接着
   `data[3]` 减到 0，**同一个 `_Step` 里**把 `x2/y2` 清 0 并 `DestroyAnimVisualTask`。
   所以屏上永远看不到 `(-17, 11)` 这一笔（f9 的 `(-24, 6)` 是最后一笔可见的），
   f10 直接回原点 —— 端口的 `Elliptical::step` 就是照这个顺序写的。

slot 17 那一列是**另一只 sprite**：它只跟着 `x2`（`y2` 停在 2 不动）、且晚一帧
（f5 起比 slot 20 慢一拍），是 `monbg` 那条 BG 拷贝/影子路径；端口不建模它，
本片也没动它。

---

## 3. 端口的两条序列（**写** vs **画**）

`battle.anim` 探针（端口侧只跑一场 QUICK_ATTACK，`/tmp/m1022/port_probe.py` →
`port_probe_quick_attack.txt`）：

```
port  off.player  shake.player(live)  shake_drawn.player(drawn)
  4      [0, 0]        [16, 2]            [0, 0]
  5     [16, 2]        [24, 6]           [16, 2]
  6     [24, 6]       [16, 11]           [24, 6]
  7    [16, 11]        [0, 12]          [16, 11]
  8     [0, 12]      [-17, 11]           [0, 12]
  9   [-17, 11]      [-24, 6]          [-17, 11]
 10   [-24, 6]        [0, 0]           [-24, 6]
 11      [0, 0]        [0, 0]             [0, 0]
```

* **写**（`shake` = live，`Elliptical::step` 落进 `shakes[slot]`）与 §2 的真机表
  **同帧同值**：`(16,2)@4 (24,6)@5 (16,11)@6 (0,12)@7 (-17,11)@8 (-24,6)@9 (0,0)@10`
  —— 真机 f4 = 端口帧 4、真机 f10 = 端口帧 10。
* **画**（`off` = 绘制点读的 `mon_shake()`，即上一帧的写）整体晚一帧，
  与 M1017/M1021 的 OAM 滞后同一条通道：真机屏上 f5 才出现 `(16, 2)`，
  端口屏上也是帧 5 出现 —— 两侧在**同一编号**的帧上像素相同（§5 的 off=0：f5 差 0 px）。

---

## 4. 差分表（改前 / 改后）

`move_anim_sweep.py --moves QUICK_ATTACK,TAIL_WHIP,AGILITY --frames 240
--states /tmp/m1017/sweep_final/states`（工具自己的 `--align 1`，
改前跑 `/tmp/m1022/sweep_before`，**用的是临时还原成旧 `Fixed` 分支的二进制**，
跑完立刻还原并重编）：

| 招式 | 真机帧 | 端口帧 | 对比帧 | 最差帧 px 改前→改后 | 总和 px 改前→改后 |
|---|---|---|---|---|---|
| **QUICK_ATTACK** | 29 | 29 | 28 | 2525@rom11 → 3044@rom11 | **28994 → 27826（−1168，−4.0%）** |
| **TAIL_WHIP** | 76 | 64 → **63** | 64 → 63 | 1509@rom10 → **0** | **73983 → 0（全部 63 帧逐像素相同）** |
| **AGILITY** | 83 | 76 | 76 | 2223@rom52 → 2061@rom19 | **108993 → 88217（−20776，−19.1%）** |

改前的 QUICK_ATTACK 一行与 M1021 §5 的 `28994` **逐字节相同**（同一份工具、同一批
真机帧），说明这条通道可复现。另两招 M1021 没量过，这趟自己量的。

> 改前那一趟的做法（与 M1021 §4.1 同规矩）：把二分派处临时换回旧的 `Fixed` 分支、
> 重编 release、跑完 `sweep_before` 立刻 `cp` 回备份（`/tmp/m1022/move_anim_after.rs`）
> 并重编；最终工作树里 `grep -c TEMP-M1022-BEFORE` = **0**，`git diff` 只有 §1 那
> 两个文件。

### 4.1 工具口径下 QUICK_ATTACK 只降 4%，是因为 `--align 1` 对它是错一位的

本片顺手把"对齐"量了一遍：对每一招，把 `rom[i]` 与 `port[i+off]`（off = −2…+2）
逐帧比总像素，取最小（`/tmp/m1022/align_scan.txt`）：

| 招式 | 改前 best（off） | 改后 best（off） | 工具口径 `--align 1` 改后 | 本片量到的真对齐改后 |
|---|---|---|---|---|
| QUICK_ATTACK | 28994（−1） | **24569（0）** | 27826 | **24569（−20.7%，off=0）** |
| TAIL_WHIP | 70565（+2） | **0（−1）** | **0** | 0（−1，工具口径即真对齐） |
| AGILITY | 108993（五个 offset 全同，端口一动不动） | **51980（0）** | 88217 | **51980（−52.3%，off=0）** |

也就是说：**TAIL_WHIP 的真对齐就是工具的 `--align 1`，而且现在是 0 px**；
QUICK_ATTACK / AGILITY 的真对齐是 0（工具少给一帧），工具的固定常数把这两招的
改善吃掉了一大半。逐帧证据（本片直接量像素，输入就是两份 `report.json` 的 PNG）：

* QUICK_ATTACK：off=0 时 **rom5 与 port5 逐像素 0 px** —— 真机 f4 写下的 `(16, 2)`
  在 f5 上屏（OAM 那一帧滞后），端口帧 5 画的正是它自己帧 4 写下的 `(16, 2)`，
  两边同一帧同一张图；f6–f9 各 ~933 px、f10 = 1333 px（§4.2），
  而工具口径下同一批帧是 1621/1901/1757/1637/2029/2143/2525。
* TAIL_WHIP 在 `--align 1` 下 63 帧**全 0**：2 圈 64 次调用、绕过两次 wrap
  的整条椭圆（含收尾清 0）在两侧逐像素一致。

### 4.2 QUICK_ATTACK 剩下的那 ~933 px（本片没吃掉的）

off=0 时 f6–f9 各 ~930 px，bbox 固定在 `[65,71,112,112]`（立绘右下角那一块），
而平移搜索（±6 px）的 argmin 就是 (0,0) —— **不是位移差**。f5 是 0 px 说明
椭圆自己的落点与混合都对了，所以这一块更像是 `monbg` 那条 BG1 图层的东西
（端口画的是立绘 sprite，`monbg` 只是渲染提示），本片没查完，见 §8。

---

## 5. 门控（全部在改后、最终源码上重跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1488 passed / 0 failed / 10 ignored**（基线 1485 + 本片 3 支） | `/tmp/m1022/app_tests.log` |
| 单测 data | `cargo test -p firered-data --lib` | **320 passed / 0 failed** | `/tmp/m1022/data_tests.log` |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**；第 1 层 `356 moves, frames + SFX identical`（Rust 与 Python 的新机器**逐招对上**）；第 4 层 `560 sites implemented, 171 missing / 113 names`（与 M1021 同一组数字） | `/tmp/m1022/selftest.log`（最终源码那一趟，fingerprint `98cb84e85350`） |
| 视觉 oracle（15 场景 + bedroom 校准） | `visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,…`（M1021 §7 那一组） | **15/15 逐张 0 px**、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]` | `/tmp/m1022/oracle/`、`oracle.log` |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1022/content` | **37/37 pass** | `/tmp/m1022/content/report.json` |
| 招式差分 | 见 §4 | QUICK_ATTACK −4.0%、TAIL_WHIP 0 px、AGILITY −19.1%（工具口径） | `/tmp/m1022/sweep/`、`/tmp/m1022/sweep_before/` |
| **电池（21 阶段，最终源码）** | `bash scripts/battery.sh --out /tmp/m1022/battery` | **全部阶段 PASS**、**52 分 48 秒**；`oracle` 906 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 1627 s（**16/16、452 战 / 17 白屏**，与前几片同一组数字）、`move_anim` 四层自检 PASS | 证据 `/tmp/m1022/battery/`，日志 `/tmp/m1022/battery-run.log` |

**阈值/断言一个都没放宽**：oracle 一律严格，`--align` 用默认，没动
`SEQUENCE_EXACT_SCENES`；差分表的"变差"帧（QUICK_ATTACK rom11 2525→3044）
照原样写在 §4 里，没有藏。

### 5.1 oracle 与内容回归的数字

* **oracle 15 场景**（`/tmp/m1022/oracle/report.json`）：**15/15 逐张 0 px**、
  `strict_ok=true`、`calibration_ok=true`、`needs_review=[]`；
  校准三件套 `rom_self_zero 0 px`、`ours_self_zero 0 px`、
  `injection_detected 64 px`（注入检测照常阳性）。这一组里没有任何一招用椭圆
  （GROWL / POISON STING / POUND / WATER GUN / JUMP KICK / STRING SHOT /
  EARTHQUAKE / FISSURE / SCRATCH），所以"逐张 0 px"是**预期**而不是"没生效"。
* **内容回归**：`37/37 pass`（`/tmp/m1022/content/report.json`，`calibration=false`
  是这条工具自己的既有字段含义，不是本片的失败）。

---

## 6. 单测（app 1485 → **1488**）

| 测试名 | 位置 | 钉住什么 |
|---|---|---|
| `move_anim::tests::translate_mon_elliptical_matches_the_rom_frame_for_frame` | `move_anim.rs:6796` | **QUICK_ATTACK 的八次调用逐帧对上真机表**：写 `(16,2) (24,6) (16,11) (0,12) (-17,11) (-24,6) (0,0)`（含创建帧那一趟与最后一趟"写完就清"），画整体晚一帧 `(0,0) (16,2) … (-24,6)`，动画在第 7 帧结束、收尾后 `live` 回 0 而**那一帧画的还是上一笔** |
| `move_anim::tests::translate_mon_elliptical_respect_side_mirrors_the_foe_only` | `move_anim.rs:6864` | `RespectSide` 在**攻击方不是玩家侧**时把宽度取负（x 序列 `-17 -24 -17 0 16 24 0`，y 序列一字不改）；顺带钉住"取负发生在 `>>8` 之前"这条（敌侧 `-17` vs 玩家侧 `+16`，不是简单取反）；plain 那支永不取负 |
| `move_anim::tests::translate_mon_elliptical_counts_laps_before_it_dies` | `move_anim.rs:6911` | 两圈（TAIL_WHIP 的 `12, 4, 2, 3`）：64 次调用、第一圈的 wrap 只减 loop 不死，第二圈逐值重复第一圈，第 63 帧（第 64 次调用）清 0 收场 |

M1017/M1021 的抖动测试全绿（`shake_mon_half_wave_matches_the_rom`、
`shake_mon_amp_y_walks_the_same_half_wave_one_frame_late`、
`shake_mon2_amp_y_mirrors_x_frame_for_frame`、`two_shakes_on_one_sprite_share_the_field`、
`battle::tests::the_foe_sprite_rides_the_vertical_shake_one_frame_late`）。

---

## 7. 怎么复核（父代理用）

```
cd firered
git diff --stat                       # move_anim.rs + 那份 Python 模型，其他文件没动
cargo test -p firered-app --lib       # 1488 / 0 / 10
cargo test -p firered-data --lib      # 320 / 0
python3 scripts/move_animation_differential.py --selftest         # 四层 PASS
python3 scripts/content_regression.py --output /tmp/x-content     # 37/37
python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,battle_move_anim_pound,battle_move_anim_sting,battle_move_anim_watergun,battle_move_anim_growl,battle_move_anim_jumpkick,battle_move_anim_stringshot,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure,battle_throw,battle_oak_page,battle_transition --output /tmp/x-oracle
python3 scripts/move_anim_sweep.py --moves QUICK_ATTACK,TAIL_WHIP,AGILITY --frames 240 \
    --states /tmp/m1017/sweep_final/states --output /tmp/x-sweep
```

---

## 8. 遗留 / 下一批入口

1. **`monbg` 那条 BG 图层没建模**：椭圆写的是 `gSprites[].x2/y2`，但 QUICK_ATTACK/
   AGILITY 这类脚本先 `monbg` 把立绘搬进 BG1，ROM 侧 `Task_InitUpdateMonBg`
   每帧把 `gBattle_BG1_X/Y = -(sprite->x + x2) + 0x20` 写进寄存器 —— **同帧生效**
   （不像 OAM 有一帧滞后）。端口画的是立绘 sprite + 一帧滞后的偏移，两边在
   QUICK_ATTACK off=0 的 f5 逐像素相同，但 f6–f9 各留 ~930 px 的静态块
   （§4.2，bbox `[65,71,112,112]`，平移搜不出来）。下一批值得量的是：
   那一块到底是 BG1 图层的边角瓦片、还是 `setalpha 12, 8` 的 BG 混合。
2. **`--align` 是每招各异的**（§4.1）：TAIL_WHIP 的 −1（0 px）、QUICK_ATTACK 与
   AGILITY 的 0。工具现在用一个全局常数：这两招的降幅因此从 20.7% / 52.3%
   被读成 4.0% / 19.1%。要做成"逐招 argmin"得改 `move_anim_sweep.py` 的口径，
   等于把**所有冻结数字**重算一遍 —— 该单独一片做，别混进招式实现里。
3. **TAIL_WHIP 的端口 63 帧 vs 真机 76 帧**（M1015 §3.5 就有的 12 帧差，本片把
   任务寿命改精确后变成 13 帧）：椭圆任务本身现在是 ROM 的调用数（2 + 62），
   多出来的那十几帧在**声音尾巴**（`loopsewithpan 160,-64,24,3` + `Cmd_end` 的
   SE 排空），不是椭圆的事。
4. **另外 17 招没逐招差分**：19 个 call site（18 招）现在都走同一支实现，
   但本片只差分/单测了 3 招。ROLLING_KICK / DOUBLE_EDGE / OUTRAGE / PETAL_DANCE
   这些多圈的、以及 SUBMISSION 那个**负宽度**（脚本自己传 `-18`）值得各来一条。
5. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。
6. M1021 §8 的其余条目（Splash 的仿射补偿、受击纵抖）本片没碰。

---

## 9. 证据清单（`/tmp/m1022/`）

| 路径 | 内容 |
|---|---|
| `monprobe/`、`monprobe.log` | 本片**新跑**的真机 `gSprites` 表 + 端口每帧 `battle.anim`（QUICK_ATTACK；与 M1021 那趟逐字节相同） |
| `monprobe_quick_attack_slots17_20.tsv` | M1021 那趟原始 TSV 的摘录（slot 20 立绘 + slot 17 影子，frame 0–16） |
| `port_probe_quick_attack.txt` | 端口侧 `battle.anim` 逐帧（`off`/`shake`/`shake_drawn`），`port_probe.py` 产出 |
| `sweep/`、`sweep.log` | 三招改后（QUICK_ATTACK 27826 / TAIL_WHIP 0 / AGILITY 88217 的逐帧表） |
| `sweep_before/`、`sweep_before.log` | 三招改前（临时还原旧分支的二进制；QUICK_ATTACK 28994 与 M1021 逐字节相同） |
| `align_scan.txt` | `rom[i]` vs `port[i+off]`（off=−2…+2）逐招总像素，改前/改后 |
| `quick_attack_frames.txt` | QUICK_ATTACK / AGILITY 逐真机帧 px（改前→改后） |
| `app_tests.log`、`data_tests.log` | 1488 / 320 |
| `selftest.log` | 四层自检（第 1 层 356 招帧数+SFX 全等） |
| `oracle*`、`content/` | 15 场景 oracle 与内容回归 |
