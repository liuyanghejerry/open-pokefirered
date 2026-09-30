# M1035 —— `waitforvisualfinish` 的相位：M1027 §4.3 被证伪，真正的第一处分歧量出来了

起点 `025da678`（M1034 的提交）。**本片结束时工作树与 HEAD 相同**（没有提交、没有 push）：
第 0 步的读数与改法都量清了，但改动没留在树里 —— 理由与"下一步怎么接"在 §5/§7，
改好的补丁在 **`/tmp/m1035/m1035-gate-fix.patch`**（361 行，含模型同步）。

> **一句话结论**：M1027 §4.3 的读法（"端口 `waitforvisualfinish` 的 2 帧轮询与 ROM 的
> `Cmd_waitforvisualfinish` 差一帧"）**不成立**。真机探针逐帧证明两端**都是每帧重判**、
> 轮询节奏**逐帧相同**。真正的第一处分歧在**帧内的调用顺序**：真机的招式脚本跑在
> `gMain.callback1`（`BattleMainCB1` → 控制器 → `gAnimScriptCallback`），
> sprite/task 回调跑在 `callback2`（`BattleMainCB2` → `AnimateSprites` + `RunTasks`），
> 于是**脚本读到的 `gAnimVisualTaskCount` 是上一帧结束时的值**；端口把 `tick_tasks()`
> 放在脚本**之前**，闸门因此**整体早放行一帧**。第一处分歧帧：**ROM 帧 25 ↔ 端口
> tick 25**（ROM 还停在 `c3:waitforvisualfinish`（`ftw=1`、`cb=Run`），端口已经跑完
> `c4:createsprite gRockTombRockSpriteTemplate` + `c5:delay 8`，石头在那一 tick 就出生）。
> 这一帧之差就是 M1034 记的"每组还剩 2 帧 × 9 676 px"的全部机制（§3 有算式）。

---

## 1. 第 0 步：逐帧表（本片的核心交付）

**探针**（两条都是 M1023 既有工具的复用，没有新写语义）：

```
# 真机：endgates 逐帧读 gAnimScriptActive/vtc/stc + --watch 点名的全局量
python3 scripts/move_anim_sweep.py --gateprobe --moves ROCK_TOMB --frames 240 \
    --states /tmp/m1027/sweep_before/states --output /tmp/m1035/gate_rom \
    --watch 02037ED4,02037EDC,02037EE0            # ptr / callback / ftw+两个计数器
python3 scripts/move_anim_sweep.py --gateprobe … --output /tmp/m1035/gate_reg \
    --watch 02022980,02022982,02037ED4,02037EE0   # 再加 gBattle_BG3_X / _Y
# 真机：sprite 表（stone 的生命周期与位置）
python3 scripts/move_anim_sweep.py --monprobe --moves ROCK_TOMB --frames 240 … --output /tmp/m1035/probe
# 端口：临时在 move_anim.rs 的 tests 里加一支 m1035_trace（保留在补丁里），逐帧打印
#   (frame, pc, 下一条命令, wait, callback, 活任务数, sprite 数, counted 数, 本帧 spawn)
M1035_MOVE=ROCK_TOMB cargo test -p firered-app --lib m1035_trace -- --nocapture
```

弹药（真机探针的原始表都在 `/tmp/m1035/evidence/`）：
`ROCK_TOMB.gates.tsv`（ptr/cb/ftw/vtc）、`ROCK_TOMB.gates_registers.tsv`（＋BG3 两个滚动）、
`ROCK_TOMB.sprites.tsv`（`gSprites` 逐帧）、`ROCK_TOMB.tasks.tsv`（`gTasks`）。

### 1.1 前 36 帧：两侧逐帧对照

真机那一侧的行 = **该帧跑完时的**状态（`sBattleAnimScriptPtr` 指向"下一条要执行的命令"，
所以它是"这一帧已经执行到哪"的读数）；端口那一侧 = `tick()` 返回后的状态。
端口列给出**改前**（工作树 HEAD 的行为）与**改后**（补丁的行为）两栏，改后那一栏
就是"照真机的顺序读闸门"的结果。

| 帧 | 真机 `sBattleAnimScriptPtr`（下一条） | 真机 ftw / cb | 真机 vtc | 端口改前（pc/op, wait, cb） | 端口改后 |
|---:|---|---|---:|---|---|
| 0 | `c0:loadspritegfx` (081D3E50) | 0 / `08072829 Run` | 0 | （动画刚建） | 同 |
| 1 | `c1:loadspritegfx` | **1** / WAIT(080727FD) | 0 | pc=1 `loadspritegfx` w=1 WAIT | 同 |
| 2 | `c1` | 0 / WAIT | 0 | pc=1 w=0 WAIT | 同 |
| 3 | `c1` | 0 / **Run** | 0 | pc=1 w=0 Run | 同 |
| 4 | `c2:createvisualtask` | 1 / WAIT | 0 | pc=2 `createvisualtask` w=1 WAIT | 同 |
| 5 | `c2` | 0 / WAIT | 0 | pc=2 w=0 WAIT | 同 |
| 6 | `c2` | 0 / **Run** | 0 | pc=2 w=0 Run | 同 |
| 7 | `c3:waitforvisualfinish` | **1** / **Run** | **1** | pc=3 `waitforvisualfinish` w=1 Run，任务 1 | 同 |
| 8…24 | `c3`（一字不动） | **1 / Run 每帧** | 1 | pc=3 w=1 Run，任务 1（每帧） | 同 |
| **25** | **`c3`（还在轮询）** | **1 / Run** | **1 → 0（本帧销毁）** | **pc=6** `createvisualtask` **w=8 WAIT**，任务 0、**石头已出生** | **pc=3 w=1 Run（仍在轮询）** |
| **26** | **`c6:createvisualtask`**（`delay 8` 已跑） | **8** / WAIT | 1 | pc=6 w=7 WAIT | **pc=6 w=8 WAIT，石头本帧出生** |
| 27…33 | `c6` | 7…1 / WAIT | 1 | pc=6 w=6…0 | pc=6 w=7…1 |
| 34 | `c6` | 0 / WAIT | 1 | pc=6 w=0 Run | pc=6 w=0 Run |
| 35 | `c6` | 0 / **Run** | 1 | **pc=9** `createsprite` w=8 WAIT，**地形任务 2 在 tick 35 建** | **pc=6 w=0 Run** |
| **36** | **`c9:createsprite`**（`c6`+`c7`+`c8` 已跑） | **8** / WAIT | 2 | pc=9 w=7 WAIT | **pc=9 w=8 WAIT，地形任务 2 在 tick 36 建** |

即：**第 1–24 帧两侧逐帧相同**（连 `waitforvisualfinish` 的"每帧重判"都一样：
真机 f8–f24 是 `ftw=1 / cb=Run`，端口是 `w=1 / Run`）；**第一处分歧在帧 25**。

### 1.2 分歧的判定证据（三条，独立）

1. **真机的轮询是每帧一次的**：f8…f24 的 `gAnimScriptCallback` 一直是
   `RunAnimScriptCommand`（`08072829`）、`sAnimFramesToWait` 恒为 1、ptr 恒为
   `081D3E65`。没有任何"跳 2 帧"的形态（若真是 2 帧轮询，`cb` 会在两个回调之间
   交替、`ftw` 会出现 0/1 的交替）。端口的 `waitforvisualfinish`（`move_anim.rs:4530-4539`）
   同样是 `wait=1`、不改回调、下一帧再 `Run` —— **两侧语义相同**。
2. **任务的销毁帧是量得到的**：`ROCK_TOMB.tasks.tsv` 里 `func=080BA4D1`（地形任务）
   在 f7…f24 每帧都在，**f25 起消失**；`gAnimVisualTaskCount`（vtc）在 f24 结束是 1、
   **f25 结束是 0**。也就是说销毁发生在 **f25 之内**，而脚本在 f25 仍然看到 `vtc=1`
   （ftw=1 被卡住）→ **脚本读的是上一帧的计数**。
3. **收尾那一段是反向验证**：f122 起 `vtc=7`，一路降到 f171 的 1，**f172 结束才是 0**，
   而脚本在 f172 那一行仍然是 `c28:waitforvisualfinish / ftw=1` —— 真正放行发生在
   f173（探针在那一帧之后看到 `gAnimScriptActive=0` 就停了）。同一个"晚一帧"的形态。

### 1.3 机制（源码）

```c
/* src/battle_main.c */
static void BattleMainCB1(void) { gBattleMainFunc(); …gBattlerControllerFuncs[i](); }
void BattleMainCB2(void) { AnimateSprites(); BuildOamBuffer(); …; RunTasks(); }
```
真机的招式脚本由 `BattleControllerPlayer_*`（`src/battle_controller_player.c:2355`）在
**case 2** 里调 `gAnimScriptCallback()`，而控制器是 `BattleMainCB1`（= `gMain.callback1`）
调的；`AnimateSprites`（sprite 的 `DestroyAnimSprite`）与 `RunTasks`（visual task 的
`DestroyAnimVisualTask`）都在 `BattleMainCB2`（`gMain.callback2`）。`main.c` 每帧
**先 callback1 再 callback2** ⇒ 脚本永远读到上一帧结束时的计数器。
端口的顺序是反的：`MoveAnim::tick` 里先 `tick_tasks()`（sprite + 任务），再跑脚本
（`move_anim.rs:4343-4370`）⇒ 同帧的死亡立刻被闸门看见，**每个被计数的闸门都早放行一帧**。
这也正是 M1031 §4.4.2 / M1032 §6.3 反复记下的"被计数闸门放行的命令端口早一帧"
——本片把它量清并给出了机制。

---

## 2. M1027 §4.3 的判决

| M1027 §4.3 的说法 | 本片的读数 | 判决 |
|---|---|---|
| "端口 `waitforvisualfinish` 的 2 帧轮询" | 端口 `w=1` + 下一帧 `Run`（每帧一次）；真机 f8…f24 `ftw=1` + `cb=Run`（每帧一次） | **证伪**：没有 2 帧轮询，两端节奏逐帧相同 |
| "与 ROM 的 `Cmd_waitforvisualfinish`（每帧重判）差一帧" | 轮询本身**不差帧**；差的是**闸门读到的计数是"本帧"还是"上一帧"** | **改为**：`cmd_waitforvisualfinish` 每帧重判这一半是**对的**，"由此差一帧"这一半是**错的**，差的帧来自**帧内顺序** |
| "这是几十招共用的节奏" | 共用性**成立**，但对象不是"轮询"，而是**所有被计数的闸门**（`waitforvisualfinish` / `end` / `waitsound` 读 `gAnimVisualTaskCount` / `gAnimSoundTaskCount`） | 保留 |

作业单第 0 步要求的"没量表之前不许改一行语义"照办：上面两张表 + 三条判定证据先落地，
才动 §3 的算式与 §5 的补丁。

---

## 3. 这"一帧"怎么变成 M1034 记的"每组 2 帧 × 9 676 px"

真机的 BG3 滚动全局量**先写、下一帧才上屏**（`VBlankCB_Battle` 在帧末把
`gBattle_BG3_X/_Y` 拷进 `REG_BG3HOFS/VOFS`），端口是在同一 tick 里直接画的
（`battle.rs::blit_bg` 读 `terrain_x()/terrain_y()`）。两条通路合起来就是那 2 帧：

```
真机寄存器（本片 --watch 02022982 直读）  R_y = -2 在帧 36,37,38,39
真机屏幕（= VBlank 的滞后）                S_y = -2 在帧 37,38,39,40
端口寄存器（改前）                        r_y = -2 在 tick 35,36,37,38
端口屏幕（同帧画）                        = r_y
工具口径「rom j ↔ port j-1」对齐后：
   rom 37,38,39 ↔ port 36,37,38   两侧 -2  → 0 px（M1034 记的"每组修好 3 帧"）
   rom 36       ↔ port 35         真机 0、端口 -2 → 9 994 px
   rom 40       ↔ port 39         真机 -2、端口 0 → 9 994 px（M1034 记的"每组还剩 2 帧"）
端口寄存器（改后）                        r_y = -2 在 tick 36,37,38,39 = R_y
   → rom 36…40 五帧逐帧对上都对 → 每组的 2 帧 9 994 px 应该归零
```

x 通道（`[2,0,10,1]`，帧 7–24）**不受影响**：它由创建于 f7 的 `c2` 驱动，在第一个
`waitforvisualfinish` 之前，两侧同为 f7（本片直读：真机 `R_x` 与端口 `terrain_x`
逐帧同号同值 `-2,+2` 交替 18 帧、f25 归 0）——所以 M1027 的"18 帧 0 px"与本片不冲突。

---

## 4. 落石那一侧（顺带量清，不是本片的目标）

`ROCK_TOMB.sprites.tsv` 的 slot 17/18/19/21 = 四块石头（`anims=083E74A8`，
`d1` = 脚本里那一组 `args` 的 y：114/98/82/66），创建帧 = 真机 26/46/66/86
（= `c4/c9/c14/c19` 的执行帧，与 gates 表逐帧对上）。真机石头自己的 `y2` 走
`-52,-49,-45,-40,-34,-27,-19,-10,0,11`（抛物线落下、9 帧），端口那一支 **`offset()`
恒为 `(0,0)`**（sprite 表本片没改）—— 也就是说 M1034 §4 里"相位对上的 3 帧里剩下的
318/778/1 305/1 153 px"是**落差没建模**（端口把石头画在落点上），不是相位。
**下一片的入口**：`gRockTombRockSpriteTemplate` 的 init（`InitAnimArcTranslation`
或它自己的 `data[]` 弧线）——与相位无关，单独一片。

---

## 5. 改法（已写好、已自证、未留在树里）

补丁 `/tmp/m1035/m1035-gate-fix.patch`（`crates/firered-app/src/move_anim.rs` +
`scripts/move_animation_differential.py`；另含临时的 `m1035_trace` 探针测试）：

* 新增 `GateCounters` 与 `MoveAnim::deferred_deaths`：`tick()` 里 `tick_tasks()` **之前**
  清零，`tick_tasks()` 把本帧**被回调销毁**的 counted sprite / visual task / sound task
  数记进去；`gate_view()` 返回"活着的 + 本帧回调已销毁的"= **上一帧结束时的计数**；
  `waitforvisualfinish` / `end` / `waitsound` 改读 `gate_view()`。
  （**关键细节**：脚本自己在同一帧 `createvisualtask`/`createsprite` 加上的计数必须**立刻
  可见**——真机 f7 里 `Cmd_createvisualtask` 当场 `gAnimVisualTaskCount++`、同一帧的
  `waitforvisualfinish` 就被卡住；所以不能整份快照，只能"延后死亡"。第一版快照写法
  在 trace 里当场露馅：tick 7 就把 c4/c5 一起跑掉了。）
* `sMonAnimTaskIdArray`（monbg）**没有**延后：`Task_ClearMonBg` 的释放帧是 M1023
  对着探针钉过的（命令帧 +3），不在本片动。
* 模型同步（`scripts/move_animation_differential.py` 的 `PyInterpreter`）：同一个
  `deferred[0..2]` + `gate_view()`，`waitforvisualfinish`/`end`/`waitsound` 三处。
* 自证：加上补丁后 `m1035_trace` 的输出与真机 gates 表**逐帧相同**
  （石头 tick 26、地形任务 tick 36、`ftw` 序列 8,7,…,0 一致），
  且 `python3 scripts/move_animation_differential.py --selftest` **四层全 PASS**
  （第 1 层 356 招 frames + SFX 完全相同 = Rust 与模型同改的证据；第 4 层 576/155/109）。
* **没跑完的部分**：补丁会让 **69 支既有单测**的帧数断言各差一帧（`waitforvisualfinish`/
  `end` 现在晚一帧放行，正是改动的定义），需要逐支重钉；`--moves ROCK_TOMB,TAIL_WHIP,
  LOW_KICK,ROLLING_KICK` 的 4 招 sweep、15/79 场景 oracle、内容 37/37 都**没有**在补丁上跑。
  为了不把一棵"红的树"留给下一片，本片结束时把两处源码**还原成了 HEAD**（`git diff` 为空），
  探针测试也在补丁里而不是树里。**下一片的第一件事**：`git apply /tmp/m1035/m1035-gate-fix.patch`
  → 重钉那 69 支断言（一次性的机械活）→ 跑 sweep/oracle/内容回归。

**门控（本片实际跑了的）**：

| 门 | 结果 |
|---|---|
| `cargo test -p firered-app --lib`（HEAD，还原后） | 未在还原后重跑；两个文件与 HEAD **逐字节相同**（`git diff` 空），M1034 记的基线 1507 / 0 / 10 仍成立 |
| 补丁版本的单测 | **69 支红**（全部是"闸门晚一帧"的帧数断言，未重钉 —— §5 末） |
| `python3 scripts/move_animation_differential.py --selftest`（补丁版本） | **四层全 PASS**：第 1 层 `356 moves, frames + SFX identical`、第 2 层 30 招对 .s、第 3 层 347 ids、第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（基线未改）。这一趟**重生成**了 356 招 audit（`/tmp/move-anim-audit/audit.json`，`[audit] regenerating (fingerprint ae116bd8c21b)`） |
| 4 招 sweep / oracle / 内容回归 | **没跑**（时间） |

---

## 6. 证据清单（`/tmp/m1035/`）

| 路径 | 内容 |
|---|---|
| `evidence/ROCK_TOMB.gates.tsv` | 真机逐帧 `gAnimScriptActive`/`vtc`/`stc` + `sBattleAnimScriptPtr`(02037ED4) + `gAnimScriptCallback`(02037EDC) + ftw/两个计数器合成字(02037EE0) —— §1.1 的两列 |
| `evidence/ROCK_TOMB.gates_registers.tsv` | 同上 + **`gBattle_BG3_X/_Y` 直读**（02022980/02022982）—— §3 的 R_x/R_y |
| `evidence/ROCK_TOMB.tasks.tsv` | `gTasks` 逐帧（地形任务 `080BA4D1` 的 d0..d3 与存活帧 7…24） |
| `evidence/ROCK_TOMB.sprites.tsv` | `gSprites` 逐帧（四块石头的槽/位置/`d1`）—— §4 |
| `evidence/sweep_m1034_report.json` | M1034 的 240 帧逐帧差（§3 里"每组 2 帧 9 994 px、3 帧 318"的原始出处） |
| `gate_rom/`、`gate_reg/`、`probe/` | 上述四趟探针的完整目录（含真机脚本与日志） |
| `m1035-gate-fix.patch`、`move_anim_with_fix.rs`、`move_animation_differential_with_fix.py` | 改法（含 `m1035_trace` 探针）与两份带改动全文 |
| `frame_table.txt` | §1.1 那份表的机器可读版（真机侧） |

**没有**提交、**没有** push；**没有**跑 `scripts/battery.sh`；mGBA 全程串行；
**没有**跑 `cargo fmt`；没有碰 `.kimi-code/local.toml` / `save.json` / `playthrough*`。

---

## 7. 遗留 / 下一批入口

1. **把补丁落地**：`git apply /tmp/m1035/m1035-gate-fix.patch` → 69 支单测重钉
   （每一支都是"闸门晚一帧"，重钉时要顺手看一眼它钉的到底是哪一帧，别整批 +1）→
   4 招 sweep（`ROCK_TOMB,TAIL_WHIP,LOW_KICK,ROLLING_KICK`）+ 15/79 场景 oracle + 内容 37/37。
   预期收益：ROCK_TOMB 的四个 y 组 8 帧 × 9 994 px 归零（≈ −8 万 px，M1034 的 279 728 起算）；
   其余招式的变化都是"闸门晚一帧"这一条，逐招列出来即可。
2. **落石自己的弧线**（§4）：端口把石头画在落点上（`offset()` 恒 0），真机是
   `y2 = -52…+11` 的 9 帧抛物线 —— 这是 `ROCK_TOMB` 剩余 318/778/1 305/1 153 px 的全部。
3. **BG3 的滚动在真机是"下一帧上屏"**（§3）而端口同帧画：当 x/y 每帧都在翻转的招
   （`AnimTask_HorizontalShake` 的地形模式、`AnimTask_UpdateSlidingBg`）真做起来时，
   这条又是独立的一帧差。本片没有动渲染器。
4. **同一族还没量的闸门**：`waitbgfadeout/in`（读的是 fade 的排期而不是计数）、
   SE 那道闸（M1023 §8.1 的欠条）。它们与"脚本在 callback1"是同一件事，
   但本片只量了 counted 的两个计数器。
5. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。
