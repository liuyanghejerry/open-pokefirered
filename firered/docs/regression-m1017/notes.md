# M1017 —— 招式动画的"抖动族"定死并实现

日期：2026-09-29。任务书点名的那一族：**M1015 量出 24 招的差异落在"挨打方被挪几
像素"上**，但当时**没有改**——因为抖动的振幅与端口自造的 `dash_anim`/`hit_anim`
叠在同一个 `enemy_shake_x` 上，两处错误互相抵消，不先读寄存器就盲改是搏运气
（`docs/regression-m1015` §4）。本片先加一条**逐帧读 `gSprites[].x2/y2`** 的真机
探针，把两种 Shake 的逐帧序列读出来，再照它改端口。

本片交三样东西：

1. **真机逐帧表**（§1）：`AnimTask_ShakeMon` 是 **0/+amp 的半波**、
   `AnimTask_ShakeMon2` 是 **±amp 的整波**，两者的创建帧都会跑**两次任务体**
   （decomp 的 init 自己调一次 + 同一帧 `RunTasks` 再调一次），写的值在
   **下一帧的画面**上（逐帧对齐钉死）；顺带量到第三个名字
   `AnimTask_ShakeMonInPlace` 的语义与前两个完全不同（相对位移、±2·amp、收尾半步）。
2. **实现**：`move_anim.rs` 里一台"三个名字共用"的机器拆成三支（§3.1），
   抖动的"写"与"画"两个时钟各按真机的值钉住（§3.1/§4.1），抖动与端口自造的
   dash/hit 分开（渲染器里那条 `enemy_shake_x` 的账重记，§3.2/§3.3）。
3. **逐招差分表**（§4，27 招"抖动族"改前/改后）与四道门（§5）。

**四道门**（§5）：app **1479 passed / 0 failed / 10 ignored**（删 1 支、加 4 支）、
data **320**、oracle **79 场景全绿**（新挂 `battle_move_anim_pound`）、
内容 **37/37**、playthrough（隔离树）**14/14**。

## 1. 真机逐帧表：两种 Shake 的精确语义

### 1.1 探针：`tools/mgba/visual.lua` 新增 `monsprites`

`waitanim`/`animshots`（M1015 加的两条）划出动画的首尾，但 PNG 只能说"画面上
有几像素不一样"，说不了**是哪一个 sprite 被挪了**。本片加第三条：
`monsprites <count> <path>` —— **同一批帧**（同样从 `gAnimScriptActive` 立起来
那一帧起、倒了就停），但每一帧往 TSV 里写**每个在用 sprite** 的
`struct Sprite`（`include/sprite.h`）字段：

```
frame  base  slot  x  y  x2  y2  inuse  invisible  animCmdIndex  d0 d1 d2 d3  anims
```

`x2`/`y2`（`+0x24`/`+0x26`）就是 `AnimTask_ShakeMon*` 写的那两个字段，`d0..d3`
（`+0x2E`）是任务自己的计数器，`anims`（`+0x08`）落在 ROM 地址区间这件事顺带
把**数组基址**也钉住了。

**基址**：M855/M857 的探针用 `0x02020284`（当年按 tileTag 找 sprite 找出来的），
M997/M998 的地图探针用 `0x0202063C`。两个候选**同时** dump（`SPRITE_BASES`），
读数分得很干净：`0x0202063C` 的槽 0/1/2 是 `(158,88)`/`(44,30)`/`(176,69)`，
槽 8 是 `(176,52)` —— 正是 `sBattlerCoords` 的对手左位每帧那只怪的
`(176, 40 + front_y)`（`src/battle_anim_mons.c:31-38`）；`0x02020284` 那些
"在用"的行里 x/y 是 4、13076 之类，`anims` 指针也不是 ROM 地址。两个窗口相差
正好 14 个槽（`0x3B8 = 14 × 0x44`），所以是同一个数组错位读——**`gSprites` 是
`0x0202063C`**，M1015 §6.1 里"要加逐帧探针"那件事在片里落地。

跑法（真机侧**串行**，一次 mGBA 跑完清单）：

```
python3 scripts/move_anim_sweep.py --monprobe \
    --moves POUND,TACKLE,POISON_STING,GROWL \
    --states /tmp/m1015/sweep/states --output /tmp/m1017/monprobe
```

输出：`rom/<MOVE>.sprites.tsv`（真机逐帧 sprite 表）、`report.json` 的
`monprobe`（真机）与 `monprobe_port`（端口每一帧的 `battle.anim.off`/`shake`/
`drawn`，见 §3.3）。

### 1.2 `AnimTask_ShakeMon`：**0/+amp 的半波**

`src/battle_anim_mon_movement.c:94-137`：init 写 `x2 = amp`、`y2 = amp_y`，
`data[1] = repeats`、`data[2] = data[3] = delay`、`data[4]/[5] = 振幅`，
**末尾自己调一次 `func(taskId)`**；`_Step` 里 `data[3] == 0` 的那一次把
`x2` 在 **0 与 +amp 之间翻**（`if (x2 == 0) x2 = amp; else x2 = 0`，y 同理），
`--data[1] == 0` 时写 0 并销毁。

真机（POUND，`AnimTask_ShakeMon(2,1,3,0,6,1)` = 目标、amp 3、6 次、间隔 1），
探针读到的**写进去的值** S(n)（n = 动画自己的帧号，任务在 n=4 建起来）：

| n | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S(n) | 0 | 0 | **3** | **3** | 0 | 0 | **3** | **3** | 0 | 0 | 0（销毁） |

**关键的两点**，都不是"读代码就能猜到"的：

* **创建帧的 +amp 是看不见的**：init 写了 +3，同一帧的 `RunTasks` 又跑一次
  `_Step`，`data[3]`（= 间隔 1）已经被 immediate 调用减到 0，于是这一帧就把
  `x2` 翻回 0。所以屏幕上读到的是 `0 0 +3 +3 0 0 +3 +3 …`（2·(间隔+1) 的周期），
  而不是从 +amp 开始的半波。
* **写进去的值在下一帧的画面上**：同一批帧的 PNG（`animshots`）里，挨打方的
  躯干带在 **7、8、11、12** 帧才平移 3 px（`/tmp/m1017/analysis/pound.png`：
  逐帧求"平移几像素能对上参考帧"，残差 455 = 精灵挪了 3 px + 命中星）。
  也就是 **pic(j) = S(j−1)**：GBA 的 OAM 在帧末建，下一帧才扫出去。M1015 §3.2
  里那张"真机 0/0/−3/−3"的表就是这个滞后差一帧的表象。

`TACKLE`（同一个任务，创建帧 n=12）读出 `14,15,18,19` 四个 +3——同一形状、同一
相位；`SCRATCH` 同。**半波只画一个极性**这件事是这一族的签名。

### 1.3 `AnimTask_ShakeMon2`：**±amp 的整波**

`src/battle_anim_mon_movement.c:146-196`：init 与上面几乎一样（`x2 = amp`、
`data[4] = amp`），但 `_Step` 的翻法是
`if (x2 == data[4]) x2 = -data[4]; else x2 = data[4]` —— **两个极性都画**。
它还有一条 `args[0]` 的解析分岔：`< MAX_BATTLERS_COUNT` 走
`GetAnimBattlerSpriteId`，`4..7` 走"按位置"的 `GetBattlerAtPosition`，
`8` 是动画的攻方；取到的 battler 不可见（单打里的右位/伙伴位）就
**在创建帧直接销毁任务**。

真机 POISON_STING（`AnimTask_ShakeMon2(2,1,2,0,5,1)`，创建帧 n=32）S(n)：

| n | 32 | 33 | 34 | 35 | 36 | 37 | 38 | 39 | 40 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S(n) | −2 | −2 | **+2** | **+2** | −2 | −2 | **+2** | **+2** | 0（销毁） |

真机 GROWL（`(2,1,1,0,9,1)`，创建帧 n=33，**第二支 `args[0] = 3` 的任务在同一
帧自毁**——`GetAnimBattlerSpriteId` 的伙伴位在单打里是 `SPRITE_NONE`）：

| n | 33 | 34 | 35 | 36 | 37 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 48 | 49 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S(n) | −1 | −1 | +1 | +1 | −1 | −1 | +1 | +1 | −1 | −1 | +1 | +1 | −1 | −1 | +1 | +1 | 0（销毁） |

两条都与**端口改后**的序列逐帧相同（§4 的 POUND/GROWL 行），也就是说这一族
的**值**现在是从真机抄下来的，不是推的。

### 1.4 同帧叠加的合成：**写在同一个字段上**

三个任务的文本都是"写 `gSprites[gBattlerSpriteIds[args[0]]].x2/y2`"，也就是
**同一只怪的几个任务共用同一个字段**，于是：

* **翻偶数次 = 不翻**：两个 `ShakeMon2` 同帧各翻一次，第二个读到的已经是第一个
  写下的值 → 又翻回去，屏幕上那只怪**停在 +amp 不动**；三支（ICICLE_SPEAR 有
  三支 `(2,1,3,0,2,1)`）等价于一支。
* **相对型 + 绝对型会互相吃**：`ShakeMonInPlace` 是 `+=`，它读到的起点包含
  Lunge/前一支任务留下的值。

端口的改法就是把这条照搬：每个 battler **一个共享的两轴 offset**
（`MoveAnim::shakes`，`[槽][轴]`），三个任务在它上面读-改-写
（`move_anim.rs:1914-2036`）。M1015 §4 说的"两处错误互相抵消"在这一层被拆开了：
抖动的值住 `shakes`，Lunge/Dip 的位移住 `battlers[].x2`，渲染时相加（§3.3）。

### 1.5 顺带量到的第三个名字：`AnimTask_ShakeMonInPlace`

`src/battle_anim_mon_movement.c:198-250`：init 是 `x2 += amp`（**相对**），
`data[5] = 2·amp`、`data[2] = 摇的次数`、`data[4] = 间隔`；`_Step` 按 `data[1]`
的**奇偶**做 `±2·amp`（不看当前值），`++data[1] >= data[2]` 时再补**半步
`±amp`** 并销毁。HORN_ATTACK 用的就是它（`(2,0,2,0,4,1)` = 攻方自摇、amp 2、
4 次）。端口原来把它当第一支处理（把"次数"当 repeats、把"间隔"当 interval），
本片按 decomp 实现；**这一支没有真机探针**（§6.1 如实记）。

## 2. 端口原来差在哪

### 2.1 一台机器接了三个名字

`cmd_createvisualtask` 原来一条分支 `name.starts_with("AnimTask_ShakeMon") ||
name == "AnimTask_ShakeMonInPlace"` 全进 `ShakeMon::new`：一个 `on: bool` 的
开关，翻到 `on` 时**一律**输出 `+amp_x/+amp_y`。于是：

* `ShakeMon2` 少了负半边（真机 ±amp，端口 0/+amp）；
* `ShakeMonInPlace` 的相对位移与半步收尾完全没有（真机 `−2 / +2 / …`，
  端口 0/+2）；
* `args[0]` 的解析只看"是不是 `ANIM_TARGET`"，**伙伴位（2/3）会被当成对面那只
  怪**去摇——真机在单打里直接销毁任务（§1.3 的 GROWL 第二支）。喂招方向反过来
  时（敌方用 GROWL）这会摇到**攻方自己**。

### 2.2 相位（一）：创建帧少跑一次，且没有 OAM 的滞后

这两笔在**同一张逐帧表**上，但**是两件事**，分开量：

| 帧（端口 k） | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 真机**写**（POUND 的 `x2` 探针） | 0 | 0 | 3 | 3 | 0 | 0 | 3 | 3 | 0 | 0 | 0 |
| 真机**画**（同批 PNG 的位移） | 0 | 0 | 0 | 3 | 3 | 0 | 0 | 3 | 3 | 0 | 0 |
| 端口改前 | 3 | 0 | 0 | 3 | 3 | 0 | 0 | 3 | 3 | 0 | 0 |

* **写那一行**：真机在创建帧跑**两次**体（init 自己调一次 + 同帧 `RunTasks`
  一次，§1.2），端口只跑一次 → 开头多出一格 1 帧的 +amp，后面整体晚一帧。
* **画那一行**：真机的 OAM 在帧末建、下一帧才扫出去（§1.2），端口是"这一帧的
  状态这一帧画" → 端口**早一帧**上屏。两笔合起来，改前的端口在**图片**上正好
  与真机同相位（除了那个多余的单帧脉冲）——**M1015 §4 说的"两处错误互相抵消"
  在这一族里是真的**，只不过是在"写/画"两个时钟上各错一帧。

### 2.3 抖动与端口自造的 dash/hit：**其实没有同帧叠**

任务书问"端口 `dash_anim`/`hit_anim` 在同一批帧上的值"。量下来的答案是
**它们在招式动画的窗口里不参与**：

* `dash_anim` 只在**没有脚本**的招式上起（`battle.rs:5967-5972`：`scripted`
  的招式走 `pending_hit`，不置 `dash_anim`）；招式动画自己的 Lunge 由
  `gHorizontalLungeSpriteTemplate`（`SpriteMachine::Lunge`）负责。
* `hit_anim` 是**动画结束那一刻**才起来的（`battle.rs` 把 `pending_hit` 交给
  `hit_anim`），招式动画期间它的值是 0。

但**账还是记错的**：渲染器把三样东西加在同一个变量上（hit + 脚本的 ShakeMon +
Lunge 的 `drawn`），而 `mon_shake` 是 live、`drawn_offsets` 是滞后快照——两个
通道用两套时钟。本片把这条账落成一个函数
（`battle.debug_mon_sprite_offsets()`，§3.2）并给出 `battle.anim.off`/`shake`/
`shake_drawn`/`drawn` 四个探针字段，于是"这一帧到底是谁挪了 sprite"再不靠猜。

### 2.4 同一批帧上的另一个位移：Lunge（TACKLE）

探针同时把攻方的位移读出来了（TACKLE，`gHorizontalLungeSpriteTemplate,0,2,4,4`）：

| 帧 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 真机写（攻方 x2） | 4 | 8 | 12 | 16 | 16 | 16 | 12 | 8 | 4 | 0 |
| 端口（`off.player`，含 drawn） | 0 | 0 | 4 | 8 | 12 | 16 | 16 | 16 | 12 | 8 |

端口的 Lunge 比真机的**图片**晚两帧（一帧是 sprite 的创建帧不回调，一帧是
`drawn_offsets` 的滞后）。这一笔**不是抖动族**，本片没动（§6.3），但它解释了
TACKLE 剩下的几千 px（§4）。

## 3. 改动

### 3.1 `crates/firered-app/src/move_anim.rs`

| 位置（改后行号） | 改了什么 |
|---|---|
| `:1883-2100` | `ShakeKind`（`Mon`/`Mon2`/`InPlace`）+ 三支共用的 `ShakeMon`：init 按 decomp 三种写法（绝对 `=` / 相对 `+=`）、`_Step` 三种翻法（0↔amp / ±amp / ±2·amp 并按 `data[1]` 奇偶选向）+ 收尾半步；`slot: Option<usize>` 表示 `GetAnimBattlerSpriteId` 取不到（伙伴位、ShakeMon2 的不可见位）→ **创建帧自毁** |
| `:2693-2700` | `MoveAnim::shakes`：每个 battler **一个共享的两轴 offset**（真机的同一个 `gSprites[].x2`）+ `drawn_shakes`（同上，滞后一帧，见下） |
| `:2465` / `:3261-3340` | `AnimCtx::shakes` 传进任务机；任务循环里 `fx_log` 记**当前写下的值** |
| `:3000-3030` | `mon_shake()`（**画面上的**，滞后一帧）与 `live_mon_shake()`（任务写下的，探针用） |
| `:3120-3145` | `shake_slot()`：`GetAnimBattlerSpriteId` + `ShakeMon2` 的位置分支（4→玩家、6→对手、5/7 与伙伴位→`None`） |
| `:3225-3240` | `tick()` 里 `drawn_shakes = shakes`（与 `drawn_offsets` 同一个快照点） |
| `:4810-4870` | `cmd_createvisualtask`：名字选支；**`new` 里的 init 自带一次 `func(taskId)`，这里再跑一次**（同帧 `RunTasks`）；第二次调用就死的任务不入队 |
| `:6285-6420` | 三支新测试：半波的**写/画两条序列**、整波的两条序列 + 伙伴位不动、InPlace 的走法 |

**没有动的**：脚本命令的时序、`waitforvisualfinish`/`end` 的判据、sprite 的
回调时机（§6.2/§6.3 都是量到但没改的账）。

### 3.2 `crates/firered-app/src/battle.rs`

| 位置 | 改了什么 |
|---|---|
| `:3808` / `:3825` | `debug_dash_offsets()` / `debug_hit_offsets()`：把原来内联的两段位移算成命名函数（**行为一字未改**，healthbox 仍读原值） |
| `:3848-3880` | `debug_mon_sprite_offsets()`：**两只 battler sprite 这一帧画在哪**（dash 的符号按 sprite 路径、hit、脚本 ShakeMon、Lunge 的 drawn），渲染器与 debug 状态**读同一个函数** |
| `:16243` 起 | 渲染器改成读这一个合计值（6 处 blit 点：影子/对手图/玩家图/球出场图/图标） |

### 3.3 `crates/firered-app/src/game.rs:14865-14895`

`battle.anim` 多四个字段：`off`（这一帧画在两只 sprite 上的合计）、`shake`
（任务的写）、`shake_drawn`（同上一帧滞后）、`drawn`（Lunge/Dip 那一半）。

### 3.4 工具与脚本

| 文件 | 改了什么 |
|---|---|
| `tools/mgba/visual.lua` | 新命令 `monsprites <count> <path>`（§1.1）+ `s16` 小工具 |
| `scripts/move_anim_sweep.py` | `--monprobe` 模式（真机 sprite 表 + 端口逐帧位移表）、`read_monprobe()`、`capture_port_move(..., states=)` |
| `scripts/visual_oracle.py` | 新场景 **`battle_move_anim_pound`**（§5.3）：`MOVE_ANIM10_*` 常量、`rom_move_anim_pound_scene_lines()`、场景分派与端口驱动 |
| `scripts/move_animation_differential.py` | 第 1 层（Python 复算）的 shake 机与 Rust 同步：三种分支、创建帧两次体、InPlace 的计数（**不改它就与 Rust 对不上**，M1015 §6.3 的提醒在这里同样成立） |

## 4. 逐招差分（27 招"抖动族"）

### 4.1 两个口径：任务**写**下的值，和画面**画**出来的值

* **写**：`tools/mgba/visual.lua` 的 `monsprites` 读真机的 `gSprites[].x2`，端口
  读 `battle.anim.shake`（任务自己写下的）——**同一帧号直接比**：

| 招 | 真机 `x2` 序列（动画自己的帧号） | 端口 `shake` |
|---|---|---|
| POUND（ShakeMon，amp 3，创建帧 4） | `4:0 5:0 6:3 7:3 8:0 9:0 10:3 11:3 12:0 13:0 14:0` | 同 |
| SCRATCH（ShakeMon，amp 3，创建帧 4） | `6:3 7:3 10:3 11:3`（其余 0，共 29 帧） | 同 |
| GROWL（ShakeMon2，amp 1，创建帧 33） | `33:-1 34:-1 35:1 36:1 … 48:1 49:0` | 同 |
| POISON_STING（ShakeMon2，amp 2，创建帧 32） | `32:-2 33:-2 34:2 35:2 … 40:0` | 从 **31** 起（§4.3） |

（`/tmp/m1017/analysis/shake_series.txt`；端口那一列由 `--monprobe` 一起落盘。）

* **画**：`mon_shake()` 给的是**滞后一帧**的值（§1.2 的 OAM 时钟），于是端口
  的**图片**与真机的**图片**同帧号对齐。POUND 的逐帧像素位移（同一个带子、
  同一个参照帧、1:1 比）：

| PNG 帧 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 真机 dx / 残差 | 0/0 | 0/271 | 0/271 | **−3/455** | **−3/455** | 0/271 | 0/271 | **−3/455** | **−3/455** | 0/271 | 0/271 |
| 端口 dx / 残差 | 0/**271** | 0/271 | 0/271 | **−3/455** | **−3/455** | 0/271 | 0/271 | **−3/455** | **−3/455** | 0/271 | 0/271 |

只有第 4 帧差 271 px——那是命中星（`gBasicHitSplatSpriteTemplate`）自己的相位，
不是抖动（§4.3）。

### 4.2 逐招表

`/tmp/m1017/sweep_final`（本片最终一跑，27 招）与 `/tmp/m1015/sweep`（改前）。
`sweep` 的默认口径是 `ALIGN = 1`（M1015 用 POISON STING/WATER GUN 的**精灵**帧
校准的），但抖动的两个通道（写/画）现在都对齐在**同帧号**上，所以下表两列都给：

* `tot(a0)` = 同帧号 1:1（oracle 场景那套口径）；
* `tot(a1)` = sweep 的 `ALIGN = 1`（`/tmp/m1017/align0_shake.txt`、`report.json`）。

| 招式 | 真机帧 | 端口帧（前→后） | 有差异帧 a0（前→后） | 差量 a0 前→后 | 差量 a1 前→后 | 备注 |
|---|---:|---:|---:|---:|---:|---|
| **POUND** | 30 | 15→15 | 6→**1** | 3906→**271** | 3906→3179 | 只剩命中星那 1 帧 |
| **SCRATCH** | 29 | 25→25 | 10→**1** | 4274→**85** | 4274→3548 | 同上 |
| **DOUBLE_SLAP** | 30 | 15→15 | 6→**1** | 3874→**254** | 3874→3150 | 同上 |
| LEER | 66 | 63→63 | 44→33 | 23154→14347 | 23154→18987 | 缩放/旋转那族 |
| SWIFT | 74 | 60→60 | 53→53 | 60118→34430 | 60118→46345 | 缺 visualtask 那族 |
| SUPERSONIC | 68 | 49→49 | 45→45 | 25286→16965 | 25286→23970 | 同上 |
| VINE_WHIP | 31 | 37→37 | 25→23 | 17044→11119 | 17044→14942 | 精灵相位 |
| GROWL | 64 | 95→94 | 43→36 | 21387→18982 | 21387→14230 | 第二支任务自毁（§2.1） |
| WATER_GUN | 123 | 117→117 | 67→104 | 7967→15248 | 7967→**4417** | §4.3 的 wait 边界 |
| POISON_STING | 109 | 103→103 | 67→87 | 15234→17335 | 15234→**12341** | 同上 |
| RAZOR_LEAF | 168 | 153→153 | 133→132 | 68243→56543 | 68243→62404 | 同上 |
| ICICLE_SPEAR | 89 | 74→74 | 60→59 | 29936→25194 | 29936→29408 | 三支叠加（§1.4） |
| LEECH_LIFE | 200 | 200→200 | 173→172 | 443742→405468 | 443742→424752 | 场地压暗那族 |
| ROCK_TOMB | 173 | 167→166 | 158→157 | 370132→369397 | 370132→368214 | 缺 visualtask 那族 |
| TACKLE | 38 | 23→23 | 14→5 | 13230→3943 | 13230→12503 | 抖动帧 0 px，剩下的是 Lunge（§2.4） |
| WATER_PULSE | 156 | 126→125 | 111→105 | 403289→324898 | 403289→402126 | 场地压暗那族 |
| KARATE_CHOP | 45 | 43→43 | 36→36 | 25130→24560 | 25130→24560 | 定格/精灵相位 |
| BITE | 37 | 35→35 | 25→25 | 27760→27890 | 27760→27760 | 同上 |
| SCREECH | 62 | 63→63 | 56→57 | 29632→29989 | 29632→28838 | 同上 |
| HORN_ATTACK | 60 | 47→47 | 39→38 | 49064→51064 | 49064→49377 | InPlace 无真机探针（§6.1） |
| QUICK_ATTACK | 29 | 29→29 | 18→18 | 28464→30994 | 28464→28994 | 缺 visualtask 那族 |
| ASTONISH | 62 | 56→56 | 34→29 | 29920→25036 | 29920→30584 | wait 边界（§4.3） |
| METAL_SOUND | 82 | 43→43 | 39→39 | 34503→35648 | 34503→**30112** | 同上 |
| GUST | 127 | 53→53 | 46→46 | 68174→68716 | 68174→69411 | 缺 visualtask 那族 |
| HYPER_FANG | 112 | 106→106 | 85→87 | 1270726→1343228 | 1270726→1270726 | 只差 1～2 帧的相位 |
| CONFUSION | 140 | 135→135 | 128→128 | 2390204→2432365 | 2390204→2390137 | 调色板/缩放那族 |
| **ABSORB** | 200 | 196→195 | 89→138 | 63134→**108916** | 63134→**104757** | §4.3 的"短一帧"（**唯一明显变差**） |

### 4.3 残差归因（三种，都不是抖动）

1. **抖动跟在 `waitforvisualfinish` 后面的招整体早一帧**（POISON_STING、
   WATER_GUN、ASTONISH、RAZOR_LEAF…）：端口的任务回调跑在脚本**之前**，任务死
   的那一刻脚本同帧就看见了，真机是下一帧才看见（§6.2）。POISON_STING 的抖动
   因此从 **31** 帧起、真机从 32 起——**值逐帧相同，落的帧号差一**。
2. **动画短一帧**（ABSORB 196→195、ROCK_TOMB 167→166、WATER_PULSE 126→125）：
   任务的寿命短一帧（改对了），而"脚本看到任务没了"仍早一帧 → 整支短一帧，
   收尾那几十帧（场地压暗、精灵相位）整体错开一帧，差量因此涨上去。**改前那
   多出来的一帧正好补在 §6.2 的缺口上**（§2.2 的另一半）。把 §6.2 一起改，
   这一笔会跟着收——本片用对照跑验过它的方向和代价（§6.2）。
3. **别的族**：命中星（POUND/SCRATCH/DOUBLE_SLAP 剩下的 1 帧）、Lunge
   （TACKLE 的 5 帧）、缺 visualtask、场地压暗、缩放旋转——都是 M1015 §3.3/§3.4
   已经记过的账，本片没有碰。

## 5. 门控

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1479 passed / 0 failed / 10 ignored**（基线 1476；本片删掉 1 支编码旧时序的测试、加 4 支钉真机序列/字段共享的） | `/tmp/m1017/logs/gates.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed** | 同上 |
| 视觉 oracle（**79** 场景，严格） | **79/79 pass**（`strict_ok`、`calibration_ok`，非零只有 `battle_transition_trainer` 2 px） | `/tmp/m1017/oracle/report.json` |
| 内容回归 | **37/37 pass** | `/tmp/m1017/content/report.json` |
| playthrough（隔离树） | **pass，14/14**（`battles: 433`、`whiteouts: 16`、1725.6 s） | `/tmp/m1017/playthrough_iso/…` |
| **电池**（21 阶段；树上已合入本片 + 并发的 M1018 全部改动） | **全部阶段 PASS**，**54 分 53 秒**（`oracle` 918 s / 79 场景严格、`playthrough` 1745 s 且 16/16 · 452 战 / 17 白屏、`move_anim` 三层自检 PASS、`blocking` 只报表不当闸门） | 证据 `/tmp/m1018/battery/`，日志 `/tmp/m1018/battery-run.log` |

### 5.1 被替换的那支测试

`shakemon_lifetime_matches_step_machine` 断言"12 帧"，编码的是**改前**的时序
（创建帧只跑一次体 → 多一格 1 帧的 +amp → 长一帧）。本片把它换成四支：
`shake_mon_half_wave_matches_the_rom`（钉真机的写/画两条序列与 11 帧）、
`shake_mon_in_place_walks_around_the_current_offset`（`-2 +2 -2 …` 与收尾半步）、
`shake_sides_without_a_partner_never_move_anything`（伙伴位自毁）、
`two_shakes_on_one_sprite_share_the_field`（共享字段 → 两个整波任务互相抵消、
停在 −amp）。**没有"放宽"任何断言**：新断言比旧的更细（逐帧值，不只是帧数）。

### 5.2 并发

树上带着**另一个会话**未提交的 `scripts/playthrough_frlg.py`（+863 行，m14 延伸）。
本片只动 `crates/firered-app/src/{move_anim,battle,game}.rs`、`tools/mgba/visual.lua`、
`scripts/{move_anim_sweep,visual_oracle,move_animation_differential}.py` 与这份
notes；`battle.rs`/`game.rs` 的两处是**纯新增**的函数与 debug 字段（既有渲染路径
换成调用同一个函数，行为等价，见 §3.2）。playthrough 照 M1013/M1015 的做法在
**隔离树**里跑（`frlg.py` 与 `playthrough_frlg.py` 换成 `git show HEAD:…`）。

### 5.3 数字

* **oracle**：`python3 scripts/visual_oracle.py --output /tmp/m1017/oracle`
  → **79/79 pass**、`strict_ok: true`、`calibration_ok: true`、
  `needs_review: []`、**900.2 s**；非零只有 `battle_transition_trainer` 的
  **2 px**（`worst_frame` 73，与 M1007–M1016 同一处、**没有变差**）；十张招式
  动画场景全 0 px，新挂的 `battle_move_anim_pound` 也是 **0 px**
  （`/tmp/m1017/oracle/report.json`）。
* **内容回归**：`python3 scripts/content_regression.py --output /tmp/m1017/content`
  → **37/37 pass**（61.2 s，`/tmp/m1017/content/report.json`）。
* **电池的 `move_anim` 阶段**（不跑 `battery.sh`，直接把那一层拉出来跑）：
  `python3 scripts/move_animation_differential.py --selftest`
  → `LAYER1 cross-check PASS: 356 moves, frames + SFX identical`、
  LAYER2/Layer3 PASS、`ALL PASS`（`/tmp/m1017/differential.log`）。
* **playthrough**（**隔离树**，见 §5.2）：**pass，14/14**
  （`battles: 433`、`whiteouts: 16`、墙钟 **1725.6 s**）——战数与白屏与基线
  **433 / 16 一模一样**（本片对掷点与轨迹零改动）。隔离树里的
  `frlg.py`/`playthrough_frlg.py` 是 `git show HEAD:` 的两份（HEAD 已经带 m14，
  见 `64a1bb89`），另一个会话在工作树上继续加的东西没有进这一跑。
  `/tmp/m1017/play_iso.log`、`/tmp/m1017/playthrough_iso/`

**一处踩到的坑（值得记）**：`move_animation_differential.py` 的 `rust_audit`
会跑一次 `cargo build --release`（**不带** `debug-server` feature），而
oracle/playthrough 用的正是同一份 release 二进制——本片第一次跑 oracle 时把它
和差分脚本**并行**跑，二进制被换成没有 debug server 的那份，oracle 在
`battle_turn` 之前就 `ConnectionRefused` 挂了（`/tmp/m1017/oracle_fail.log`）。
重编带 feature 的二进制后重跑即全绿。**这两件事不能并行。**

## 6. 遗留

### 6.1 `AnimTask_ShakeMonInPlace` 没有真机探针

它的语义是照 decomp 写的（相对位移、±2·amp 按奇偶、收尾半步），端口有逐帧
测试钉着，但**没有像 ShakeMon/ShakeMon2 那样在真机上逐帧读一遍**。要点名的招
是 HORN_ATTACK（还有 `AnimTask_ShakeMonInPlace` 的另外十几支）。做法同 §1.1：
`--monprobe --moves HORN_ATTACK`，看受招/攻方两个槽的 `x2/y2`。

### 6.2 任务回调与脚本的**帧内顺序**（本片量到，没改）

ROM：`gMain.callback1`（战斗/动画脚本）→ `BattleMainCB2`（AnimateSprites /
BuildOamBuffer / RunTasks）。端口反过来（`tick_tasks` 在脚本前）。量到的两个后果：

1. **任务死在那一帧，脚本下一帧才看见**：真机 POISON_STING 的抖动从 32 起，
   端口从 31 起（`T(k) = S(k+1)`，逐帧表在 `/tmp/m1017/analysis/shake_series.txt`）；
2. **每支动画因此短一帧**（那一帧改前被抖动的错误时序补着，见 §4.2）。

**对照跑（改过一次又撤回）**：把 `MoveAnim::tick` 的两段顺序对调、去掉创建帧
的第二次调用，`/tmp/m1017/sweep_swap` 的读数是 **POUND 271 → 0**（`ALIGN = 1`
口径下整支动画逐帧 0 px）、GROWL −4 %，但**飞行精灵整体错开**（WATER_GUN
7967 → 14719、POISON_STING 的飞行段凭空多出 40～80 px/帧）——因为那个改法同时把
**sprite 的创建帧回调**也提前了一帧，而 sprite 那一侧现在的相位是对的。
`cargo test -p firered-app --lib move_anim` 在那版下红 **20 支**。
所以正确的下一刀是**只改"任务/精灵的死亡对脚本可见的时机"**（一个"本帧
drain 过"的标记 + `waitforvisualfinish`/`end` 两处判据），**不动 sprite 的
回调时机**；代价是引擎的帧数测试与 `move_animation_differential.py` 的第 1 层
要一起重算（M1015 §6.3 的话在这里同样成立）。

### 6.3 Lunge（`gHorizontalLungeSpriteTemplate`）晚两帧

§2.4 的表：真机 `4 8 12 16 16 16 12 8 4 0`（创建帧就回调），端口 `0 0 4 8 12
16 16 16 12 8`。一帧是 sprite 的创建帧不回调，一帧是 `drawn_offsets` 的滞后
（M881 为 Earthquake 的地形/精灵双通道定的）。TACKLE 剩下的差量几乎全在这里
（同帧号 1:1 口径下 3943 px / 5 帧；`ALIGN = 1` 口径下 12503 px）。
**别只动一处**：`drawn_offsets` 是 M881 两道门
（`battle_move_anim_earthquake` / `_terrain`）的支点。

### 6.4 `ShakeMon2` 的多打位

端口的 battler 模型只有两个槽（`BattlerState` 的 player/opponent），所以
`args[0] = 5/7`（右位）与伙伴位一律按"单打里不存在"处理（§1.3）：这**符合单打**，
但双打场景里 `ShakeMon2 (5,4,6,0,38,1)` 这类（全量 356 招里有十几支）端口会
静默不摇。要收它得先有双打的 battler 模型。

## 7. 证据清单（都在 `/tmp/m1017/`）

| 路径 | 内容 |
|---|---|
| `monprobe/`、`monprobe1/`、`monprobe2/` | 真机 `monsprites` TSV（`rom/<MOVE>.sprites.tsv`）与端口逐帧位移表；`report.json` 的 `monprobe`/`monprobe_port` |
| `analysis/shake_series.txt` | §1.2/§1.3 的逐帧表（真机 S(n) 与端口 T(k) 并排） |
| `analysis/dx_series.py` | PNG 侧的逐帧位移读数（§1.2 的滞后一帧、§2.4 的 Lunge 表都由它量） |
| `sweep1/` | 6 招的中间跑（改后第一版） |
| `sweep_shake/` | 中间那一版（抖动**不滞后**）在 `ALIGN = 1` 下的 27 招读数——§6.2 的对照跑之一 |
| `sweep_swap/` | §6.2 的对照跑（帧内顺序对调的版本，已撤回） |
| `scene2/` | 场景单跑（`bedroom,battle_turn,battle_move_anim_pound,_growl,_sting` 全 0 px） |
| `monprobe3/` | SCRATCH 的真机 `x2` 序列（§4.1 的"写"那一行） |
| `shake_table.txt` | §4 那张表的原始打印 |
| `scene_pound/` | 新场景的单跑（`bedroom,battle_move_anim_pound`，两张都 0 px） |
| `oracle/`、`content/`、`playthrough_iso/` | 三道全量门的证据 |
| `sweep_final/` | §4.2 那张表（27 招、最终一跑） |
| `align0_shake.txt` | 同批 PNG 在**同帧号 1:1** 口径下的逐招读数 |
| `differential.log` | 电池 `move_anim` 阶段的三层自检 |
| `oracle_fail.log` | 二进制被并发重编那一跑（§5.3 末尾那条坑） |
| `logs/gates.log` | 四道门的完整日志 |
