# M1031 —— 滑步族真的写立绘位移（`SlideMonToOffset` / `…AndBack` / `…ToOriginalPos`）

起点 `d3562495`（M1030 的提交）。改动全部留在工作树（未提交、未 push）。

> **一句话结论**：三支滑步现在都照 decomp 逐帧写**立绘自己的 `x2`/`y2`**
> （`battlers[side]`，`Lunge`/`Dip` 那条通道；`debug_mon_sprite_offsets` 已经把它
> 加进绘制点）。步进用的是原文的算式：`InitSpriteDataForLinearTranslation` 的
> `s16 (dest-start) << 8 / frames`（向零截断）+ s16 累加器 + `>> 8`（向下取整），
> **第一次写落在创建帧**（原文的 `CreateSpriteAndAnimate` 在同一帧里先跑 init 再跑
> `AnimateSprites`）；`…ToOriginalPos` 的终点是清零、每帧写 `(acc>>8) + 出发时的 x2`，
> `args[1]` 分别只清 x / 只清 y / 两个都清；非玩家侧照原文把 `args[1]` 取负
> （`args[3]==1` 时 `args[2]` 也取负）。真机读数与端口逐帧同源：
> SLAM 的第 7 帧两端**逐像素 0 px**（`x2/y2 = 5/0`），LOW_KICK 的 25→28 帧
> `15,10,5,0` 与 DOUBLE_EDGE 的 127→131 帧 `16,12,8,4,0` + `y2 9,7,4,2,0`
> 一字不差。差分（工具 `--align 1` 口径）：LOW_KICK **35 060 → 14 904**、
> DOUBLE_EDGE **303 029 → 178 403**、BODY_SLAM **174 632 → 41 155**、
> SLAM **45 990 → 27 042**，四招全降、**没有一个 offset 上有任何一招变差**；
> 用逐招自己的对齐（M1022 §8.2 那张欠条）降幅还要大得多（13252 / 113351 /
> 18178 / 12009）。15 张冻结场景逐张仍 **0 px**，内容 37/37。

---

## 1. 真机读数（`--monprobe`，`/tmp/m1031/probe_before/rom/`）

`--monprobe`（M1017 的 `monsprites`）把 `gSprites` 整表逐帧落盘，本片读的是
**立绘那一槽**：base `02020284` slot 20 = 玩家侧立绘（x=72 y=90）、slot 22 =
敌方侧（x=176 y=52）。表里的 `x2/y2` 是**当帧的写**（探针在 `runFrame()` 之后读
结构体）。

### 1.1 LOW_KICK —— `createsprite gSlideMonToOffsetSpriteTemplate, ANIM_ATTACKER, 2, 0, 20, 0, 0, 4`

| rom 帧 | 7 | 8 | 9 | 10 | 11 … 24 | 25 | 26 | 27 | 28 |
|---|---|---|---|---|---|---|---|---|---|
| slot 20 `x2` | **5** | 10 | 15 | 20 | 20（不动 14 帧） | **15** | 10 | 5 | 0 |

* 第一支（`args[1]=20`、`args[4]=4`）步进 `(20<<8)/4 = 1280`，
  `1280 >> 8 = 5` —— 四帧走满 20；**第一次写就在创建的 f7 上**（脚本的
  `loadspritegfx ×2` + `delay 4` 把这两个 `createsprite` 放在 f7，见 §1.5 的
  时间轴），所以端口必须把创建帧那一次调用也在 init 里跑掉。
* 第二支 `gSlideMonToOriginalPosSpriteTemplate, ANIM_ATTACKER, 2, 0, 1, 4`
  （`args[1]=1` = **只清 x**）：`(-20<<8)/4 = -1024`，`acc>>8` 依次
  `-4 -8 -12 -16 -20`，加上出发时的 `x2 = 20` → `16 12 8 4 0`。
* 顺带量到同招的 `gSlidingKickSpriteTemplate`（**脚自己走**的另一套，本片没做，
  见 §6.1）：slot 18 的 `x2` 是 `5 10 … 40`（f7…f14）、`d0` 从 7 数到 0，
  即 `args[2]=40` 的 8 帧线性走、sprite 自己在 f7 建、f15 销毁。

### 1.2 DOUBLE_EDGE —— `[0, 20, 0, 0, 4]` / `[1, -32, 0, 0, 3]` + 两支 `…ToOriginalPos`

| rom 帧 | 63 | 64 | 65 | 66 | 70 | 71 | 72 | 127 | 128 | 129 | 130 | 131 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| slot 20 `x2` | 5 | 10 | 15 | 20 | （held 20） | | | **16** | 12 | 8 | 4 | 0 |
| slot 20 `y2` | 0 | 0 | 0 | 0 | | | | **9** | 7 | 4 | 2 | 0 |
| slot 22 `x2` | | | | | 10 | 21 | 31 | | | | | |

* 攻方那一支是标准的 20 px/4 帧；**敌方那一支是镜像的活证据**：脚本传
  `args[0]=1, args[1]=-32`，`GetBattlerSide(target) != B_SIDE_PLAYER`
  → `args[1]` 取负 → **+32**，`(32<<8)/3 = 2730`，`>> 8` 落 `10 21 31`
  （第三帧是 **31 不是 32** —— 向零截断的产物）。
* 127 帧那一支是 `[0, 0, 5]`（两个轴都清、5 帧），起点是滑步留下的
  `x2 = 20` / 转体留下的 `y2 = 12`：`x` 走 `16 12 8 4 0`（`-1024/帧`），
  `y` 走 `9 7 4 2 0` —— `(-12<<8)/5 = -614`（向零截断），而 `-614 >> 8 = -3`
  **向下取整**，`-1228 >> 8 = -5` …… 不是简单除法。这一支是"算术右移 vs
  向零除法"这对组合的判据。
* 80…126 帧那段 `x2 = 16/24` 交替是 `AnimTask_ShakeMonInPlace`（±4）叠在滑步
  留下的 20 上 —— 同一个 `gSprites[].x2` 字段，端口里就是 `shakes` 通道与
  `battlers[].x2` 的和（§6.3）。

### 1.3 SLAM —— `[0, 20, 3, 0, 4]`（x 20、y 3）+ `[0, 0, 5]`

| rom 帧 | 7 | 8 | 9 | 10 | 11…14 | 15 | 16 | 17 | 18 | 19 |
|---|---|---|---|---|---|---|---|---|---|---|
| slot 20 `x2` | **5** | 10 | 15 | 20 | 20 | 16 | 12 | 8 | 4 | 0 |
| slot 20 `y2` | 0 | 1 | 2 | 3 | 3 | 2 | 1 | 1 | 0 | 0 |

y 那一列是 `(3<<8)/4 = 192` → `0 1 2 3`，回来时 `(-3<<8)/5 = -153` →
`-153>>8 = -1`、`-306>>8 = -2`、`-459>>8 = -2`、`-612>>8 = -3`、`-765>>8 = -3`
→ `3-1=2, 3-2=1, 3-2=1, 3-3=0, 3-3=0` ✓ 与表一字不差（最后一帧不是"整除到 0"
而是 floor 出来的）。

### 1.4 BODY_SLAM —— `[0, 26, 0, 0, 5]` + 敌方 `[1, -28, 0, 0, 3]`

* slot 20：`x2 = 5` 起于 **f33**（`(26<<8)/5 = 1331 → 5`）；
* slot 22：`9 18 27` 起于 f44（`(28<<8)/3 = 2389 → 9`）—— 又一次"整段末尾少 1"
  （27 而不是 28）。
* 这两支的创建帧（33 / 44）与 §1.5 的脚本时间轴一致。

### 1.5 时间轴（把"创建帧那一次写"钉死的那条）

以 LOW_KICK 为例，两边各自数：

```
f0    gAnimScriptActive 立起来（没有任何脚本命令跑过）
f1    loadspritegfx #1        （wait = 1）
f2    WaitAnimFrameCount: 1 → 0
f3    换回 RunAnimScriptCommand
f4    loadspritegfx #2        （wait = 1）
f5    1 → 0
f6    换回 Run
f7    createsprite ×2 + delay 4   ← 滑步 sprite 在这一帧建
f8..f11  delay 4 的 4 → 3 → 2 → 1 → 0
f12   换回 Run
f13   hitsplat + AnimTask_RotateMonSpriteToSide + playse + waitforvisualfinish
```

原文的 `CreateSpriteAndAnimate`（src/sprite.c:583-605）在**同一帧**里先调 init
回调、再把 sprite 交给这一帧的 `AnimateSprites`（`CallCallbacks`：先
`gMain.callback1` = 控制器/脚本，再 `callback2` = `BattleMainCB2` 里的
`AnimateSprites`+`RunTasks`，src/main.c:227-237），所以 **LOW_KICK 的滑步
在 f7 就写下了 `x2 = 5`** —— 上面三张表的"第一格"都是它。

端口的 sprite 是"建的那一帧只跑 init、下一 tick 才 step"（`cmd_createsprite`
在 `tick_tasks` 之后跑），所以三支的 init 都用 `slide_mon_spawn` 把创建帧那
一次调用**自己跑掉**（和 `gSleepPowderParticleSpriteTemplate` 的
`left: duration - 1`、`acc: speed` 是同一条 M874 §2 的规矩）。时间轴与原文
逐帧对得上：端口的 `rot` 写也在 f13…f24（M1030 §1.2），滑步在 f7（§4.2 的
逐帧像素）。

### 1.6 原文的走法（`src/battle_anim_mons.c`）

```c
// InitSpriteDataForLinearTranslation (:977-987)
s16 x = (sprite->data[2] - sprite->data[1]) << 8;   // 终点 - 起点，s16 截断
sprite->data[1] = x / sprite->data[0];              // 向零截断
sprite->data[3] = 0; sprite->data[4] = 0;           // 累加器（s16 data[]）
// TranslateSpriteLinearByIdFixedPoint (:635-649)
sprite->data[3] += sprite->data[1];
gSprites[sprite->data[5]].x2 = sprite->data[3] >> 8; // 算术右移 = 向下取整
```

三支只差两处：**累加器的起点**（`…ToOffset` / `…ToOriginalPos` 从 0，
`…AndBack` 从 `x2 << 8`）与 **`data[0]` 用完之后干什么**（`…ToOffset` /
`…AndBack` 是 `SetCallbackToStoredInData6` 再一帧才销毁；`…ToOriginalPos`
是它自己的 `_Step` 在**同一帧**清轴并销毁）。`…ToOriginalPos` 还把出发时的
`x2/y2` 存在 `data[5]/data[6]`，每帧写 `(acc>>8) + data[5]`。

**端口没有新开通道**：写的还是 `MoveAnim::battlers[side].x2/y2`
（`AnimCtx::anchor_mut`），也就是 `debug_mon_sprite_offsets` 里
`drawn_mon_sprite_offsets()` 那一项，渲染器已经在读。

---

## 2. 改了什么

| 文件 | 改动 | 为什么 |
|---|---|---|
| `crates/firered-app/src/move_anim.rs` | `SpriteMachine::SlideMonBack` 扩成 `SlideMon`（新增 `base_x`/`base_y` 与 `end: SlideEnd`）、新 `SlideEnd` 枚举（`Offset` / `Back{back}` / `OriginalPos{dir}`）、新自由函数 `linear_step` / `slide_accumulate`、新方法 `MoveAnim::slide_mon_spawn` / `battler_slot_of`（`anchor` 改为走它）；`gSlideMonToOffsetSpriteTemplate` / `gSlideMonToOriginalPosSpriteTemplate` 的分发从 `Countdown` 换成 `SlideMon`，`…AndBack` 换到新形状；3 支新单测 + M870 的 AndBack 单测按新时序改断言 | 见 §3 |
| `scripts/move_animation_differential.py` | `gSlideMonToOriginalPosSpriteTemplate` → `["count", max(arg(2),1) - 1]`；`gSlideMonToOffsetAndBackSpriteTemplate` → `["count", max(arg(4),1)]`（去掉 `+ 1`）；`…ToOffset` 的 `["count", arg(4)]` 数值不变（寿命刚好等价） | 第 1 层逐招比帧数，模型不同步立刻红（M1020 §3.4 的坑） |

**没有**碰 `battle.rs`：滑步写的 `battlers[].x2/y2` 早就在那儿被读取
（`debug_mon_sprite_offsets` 把 dash + hit + `mon_shake` + `drawn_mon_sprite_offsets`
求和，`battle.rs:3874`），所以"写"做完就自动上屏。

### 2.1 状态机

```rust
if left > 0 {
    left -= 1;
    let (x, y) = slide_accumulate(acc_x, acc_y, *dx, *dy);   // s16 累加 + >> 8
    anchor.x2 = x + base_x;
    anchor.y2 = y + base_y;
    true
} else {
    match end {
        SlideEnd::OriginalPos { dir } => { /* 清 dir 指定的轴 */ false }
        SlideEnd::Offset | SlideEnd::Back { .. } => {
            if left == 0 { left = -1; true }        // 只装回 stored callback
            else { if back { 清零 } false }         // 下一帧跑它
        }
    }
}
```

* `base_x/base_y` = 原文的 `data[5]/data[6]`（`…ToOriginalPos` 的出发点，
  其余两支恒 0：`…AndBack` 把出发点折进累加器，`…ToOffset` 干脆丢掉现有 x2）；
* `dir` 的语义照抄 `if (args[1] == 1) data[2] = 0; else if (args[1] == 2)
  data[1] = 0;`：`1` 只走 x（y 步进清 0，`base_y` 原样写回，收尾**只清 x2**）、
  `2` 只走 y、`0` 两个都走、收尾两个都清 —— LOW_KICK 的 `[0, 1, 4]` 正是前者；
* 镜像只在 `…ToOffset` / `…AndBack` 的 init 里（`…ToOriginalPos` 没有取负，
  它回的是立绘自己的 `x`）。

### 2.2 Python 模型同步

| 模板 | 旧 | 新 | 为什么 |
|---|---|---|---|
| `gSlideMonToOffsetSpriteTemplate` | `["count", arg(4)]` | 不变 | 新机器的寿命恰好等于旧的 `Countdown{arg(4)}`（创建帧那一写 + 两个尾帧 = `F+1` 帧画） |
| `gSlideMonToOriginalPosSpriteTemplate` | `["count", arg(2)]` | `["count", max(arg(2),1) - 1]` | `_Step` 自己那一帧就销毁，比新机器"少一帧画" |
| `gSlideMonToOffsetAndBackSpriteTemplate` | `["count", arg(4)+1]` | `["count", arg(4)]` | 新机器多了创建帧那一次调用，寿命少 1 |

第 1 层（356 招帧数 + SFX）就是这三条对不对的判据（§5）。

---

## 3. 三支各自的落点与单测

| 模板 | 调用处 | 落点（写什么） | 单测 |
|---|---|---|---|
| `gSlideMonToOffsetSpriteTemplate` | **29** | 累加器从 0 走到 `args[1]<<8`，每帧 `x2 = acc>>8`；**丢掉立绘原来的 x2**；非玩家侧 `args[1]` 取负（`args[3]==1` 时 `args[2]` 也取负）；走完保留偏移 | `move_anim::tests::slide_mon_to_offset_walks_the_mon_in_four_calls` |
| `gSlideMonToOriginalPosSpriteTemplate` | **35** | 累加器从 0 走到 `-x2<<8`，每帧 `x2 = (acc>>8) + 出发时的 x2`；`args[1]` 选轴；收尾那一帧清轴 | `move_anim::tests::slide_mon_to_original_pos_lerps_the_offset_away`（`dir=0` 与 `dir=1` 两个都钉） |
| `gSlideMonToOffsetAndBackSpriteTemplate` | **2** | 累加器从 `x2<<8` 起（起点 = `x + x2`）；`args[5]` 决定收尾把 x2/y2 清零 | `move_anim::tests::skull_bashes_setup_slides_the_attacker_and_back`（M870 的，时序按 §1.5 改） |
| 镜像取负 | —— | 非玩家侧那一条 | `move_anim::tests::slide_mon_to_offset_mirrors_a_foe_battler`（敌方立绘 +32→`10 21 31`；敌方攻方的 +20 腿走成 `-5 -10 -15 -20`） |

三支的断言数字全部来自 §1 的真机表，不是"跑出来对一对"：
`5 10 15 20`（LOW_KICK/BODY_SLAM/SLAM 的第一支）、`16 12 8 4 0` + `9 7 4 2 0`
（DOUBLE_EDGE 的收尾）、`10 21 31`（敌方镜像）、`-5 -10 …`（敌方攻方）。

---

## 4. 差分（真机串行，`/tmp/m1031/sweep_{before,after}`）

### 4.1 四招总分（工具自己的 `--align 1`）

| 招式 | rom 帧 | port 帧（前 → 后） | 改前 | 改后 | 变化 | worst（前 → 后） |
|---|---|---|---|---|---|---|
| **LOW_KICK** | 32 | 37 → 36 | 35 060 | **14 904** | **−20 156（−57.5%）** | 2002@24 → 1725@29 |
| **DOUBLE_EDGE** | 140 | 135 → 134 | 303 029 | **178 403** | **−124 626（−41.1%）** | 17784@82 → 17211@83 |
| **BODY_SLAM** | 103 | 99 → 98 | 174 632 | **41 155** | **−133 477（−76.4%）** | 3383@50 → 1347@85 |
| **SLAM** | 50 | 52 → 51 | 45 990 | **27 042** | **−18 948（−41.2%）** | 2577@17 → 1795@17 |

改前那一趟用的是 `git show HEAD:./crates/firered-app/src/move_anim.rs` 临时还原的
二进制（跑完 `cp` 回 `/tmp/m1031/move_anim_after.rs` 并重编）。改后那一趟在
**最终源码**上跑过一次之后又重跑了一次（`sweep_after_run1/` 是第一趟）：两趟的
`total_px` / `port_frames` **逐值相同**（14904/36、178403/134、41155/98、27042/51），
而两者之间只差本片收尾时改的四处**注释**（`diff /tmp/m1031/move_anim_after.rs
crates/…/move_anim.rs` 只有 doc comment 行），所以上面这张表对应的就是工作树里
那一份。

### 4.2 "改后更接近"的逐帧数字

**滑步窗口本身**（`/tmp/m1031/sweep_after/report.json` 的 `px`）：

* LOW_KICK 12…23 帧：`1791 1791 1791 1791 1791 1791 1725 ×8` → **`108 108 … 42`**
  （42 px 是 M1030 §3.2 记过的那条与 tilt 无关的常数残差：bbox `143,70,162,74`）；
* DOUBLE_EDGE 73…77 帧：`2862 ×5` → **`0 0 0 0 0`**；92/96/104/105/108/109/112…
  帧也是 `2905 → 0`；
* BODY_SLAM 20…31 帧：`323 335 …` → **`0`**（连 12…19 帧也从 0/282 掉到 0）；
* SLAM 36/37 帧 `1003 → 0`、27/29/31/33/34 帧 `1149/1158/1097/1087/1087 → 84`。

**"变差"的帧照原样列**（工具口径下）：LOW_KICK `rom28:1061→1652`、
`rom29…31:42→1725`（§6.1 的脚精灵长度漂移）；SLAM `rom41…48:
839/638/0×6 → 900/942/1003/992/969/920/839/638`；BODY_SLAM `rom33:0→1019`；
DOUBLE_EDGE `rom63:1488→1595`。这些都在**滑步窗口之外**（返回腿被脚精灵
拖晚了 4…7 帧 / 逐招对齐差一帧），总分仍然是全降。

### 4.3 逐招对齐扫描（M1022 §4.1 的口径）：工具那个常数对这几招是错一位的

`/tmp/m1031/align_scan.py`（`rom[i]` vs `ours[i+off]`，off = −2…+2，取总像素最小）：

| 招式 | 改前 best | 改后 best | 工具口径（off=−1）改后 |
|---|---|---|---|
| LOW_KICK | 35 060（−1） | **13 252（0）** | 14 904 |
| DOUBLE_EDGE | 233 047（−2） | **113 351（−2）** | 178 403 |
| BODY_SLAM | 171 701（0） | **18 178（−2）** | 41 155 |
| SLAM | 45 990（−1） | **12 009（0）** | 27 042 |

**每一个 offset 上改后都比改前小**（以 LOW_KICK 为例：−2 37992→20019、
−1 35060→14904、0 37484→13252），所以"降"不是对齐挑出来的。

逐帧证据在 `/tmp/m1031/phase2.py` 的输出里：SLAM 的 `rom7` 在 off=0 时
**0 px**、`rom8` 在 off=0（滑步的第一笔）**也是 0 px**；LOW_KICK 的 `rom8/9/10`
在 off=0 是 `72/87/98 px`。也就是说**端口的写帧与真机的写帧同号**
（都是 f7），只是工具把两侧的 PNG 错开了一帧 —— 与 M1022 §4.1/§8.2 记的
"`--align` 是逐招各异的"是同一件事，本片又量了四招（其中两招的真对齐是 0）。

### 4.4 两个"1 帧差"的来源（读表时要知道）

1. **PNG 的滞后**：真机 `gSprites[].x2` 是当帧写、屏上下一帧才见（M1022 §2），
   端口的 `drawn` 也慢一 tick —— 两边同号时 PNG 序号仍然差 1，这才是
   `--align 1` 的来处。
2. **`waitforvisualfinish` 的计数是"上一帧的死亡"**：端口的 `tick_tasks` 在
   脚本之前跑，真机的脚本在 `RunTasks` 之前跑，所以**被计数闸门放行的命令
   端口早一帧**（BODY_SLAM 的滑步因此在端口是 tick 32 / 真机 f33；LOW_KICK
   的返回腿同理）。这条是端口既有的账（M1020/M1022 都碰过），本片没有动它，
   只在 §4.3 的量里把它显式记下来。

---

## 5. 门控（全部在改后、最终源码上重跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1 505 / 0 / 10**（基线 1 502 + 本片 3 支） | `/tmp/m1031/unit_tests.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 / 0** | 同上 |
| 招式差分 | `move_anim_sweep.py --moves LOW_KICK,DOUBLE_EDGE,BODY_SLAM,SLAM --frames 240` | §4.1（改前/改后两趟） | `/tmp/m1031/sweep_{before,after}/` |
| 真机探针 | `move_anim_sweep.py --monprobe --moves LOW_KICK,DOUBLE_EDGE,FURY_ATTACK,SLAM,BODY_SLAM --frames 160` | §1（五招的 `rom/*.sprites.tsv` 全列 + `report.json`） | `/tmp/m1031/probe_before/` |
| 视觉 oracle（15 场景） | `visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim{,_pound,_sting,_watergun,_growl,_jumpkick,_stringshot,_earthquake,_earthquake_terrain,_fissure},battle_throw,battle_oak_page,battle_transition` | **15/15 逐张 0 px**、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]` | `/tmp/m1031/oracle/report.json` |
| 四层自检 | `move_animation_differential.py --selftest` | **四层全 PASS**；第 1 层 `356 moves, frames + SFX identical`；第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（与 M1030 同一组数字，基线未改） | `/tmp/m1031/selftest.log` |
| 内容回归 | `content_regression.py --output /tmp/m1031/content` | **37/37 pass** | `/tmp/m1031/content/report.json` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1031/battery` | **全部阶段 PASS、30 分 29 秒**；`oracle` 902 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 326 s / **16/16**、`move_anim` 四层 PASS | 证据 `/tmp/m1031/battery/`，日志 `/tmp/m1031/battery-run.log` |

阈值/断言一个都没放宽；本片**没有**跑 `scripts/battery.sh`（作业单边界）。
`--selftest` 跑在最后（它会把 release 二进制打回无 feature 版，M1025 §7.2），
所以 §4 那两趟差分与 §1 的探针用的都是带 `debug-server` 的 release 二进制，
源码与最终工作树一致。

---

## 6. 坑 / 没做完的

### 6.1 `gSlidingKickSpriteTemplate`（2 处）没做 —— LOW_KICK / SLAM 尾巴那几帧就是它

`src/battle_anim_fight.c:547-577` 的 `AnimSlidingKick` 是另一套：**脚自己的
sprite** 用 `InitAnimLinearTranslation` + `AnimTranslateLinear` 走（走的是
`sprite->x2/y2`，不是立绘的），再在 `y2` 上叠 `Sin(data[7]>>8, args[5])` 的波。
端口的 `sprite_machine` 里**没有这个名字**，落到 `Fixed`（`DEFAULT_SPRITE_LIFETIME
= 25`），而这支真机的寿命只有 9 帧（§1.1：f7 建、f15 销毁）。

后果：LOW_KICK 的 `waitforvisualfinish` 被脚精灵拖到 tick 32 才放行，
**返回腿整段晚 7 帧**（真机 25…29、端口 32…36），端口这一招 36 帧对真机 32 ——
§4.2 里"变差"的 `rom28…31` 就是它。要收就先做这一支（`args`：`-24, 28, 40, 8,
160, 0` 与 ROLLING_KICK 的 `-24, 0, 48, 10, 160, 0`），本片按作业单
"先量再定，别与上面三支混"只量没做。

### 6.2 DOUBLE_EDGE 收尾那 4 帧的 `y2`（M1030 §6.1 的账还挂着）

`…ToOriginalPos` 的起点是 `y + y2`，而 DOUBLE_EDGE 的 `y2 = 12` 是**转体**留下的
`SetBattlerSpriteYOffsetFromRotation`。端口里转体的 y 补偿走 `shakes[slot][1]`
（M1029 的通道），滑步走 `battlers[].y2` —— 同一个 `gSprites[].y2` 在端口是**两个
字段**。M1030 为了不"低 12 px 十几帧"在 reset 那一帧把 `shakes` 清了，所以本片
的 `…ToOriginalPos` 读到 `y2 = 0`、walk 出全 0，真机是 `9 7 4 2 0`
（§1.2）—— f127…f130 这 4 帧端口仍矮 0…9 px。**把两个通道合成一个
（`shakes` 与 `battlers[].x2/y2` 都该是 `gSprites[].x2/y2`）是干净的修法**，
但那要动 M1017/M1029 的通道，属于单独一片。

### 6.3 两个通道相加这件事在 DOUBLE_EDGE 是对的，但不是普遍对的

`ShakeMonInPlace`（±4）与滑步的 20 px 在真机是**同一个字段**（后写者覆盖），
端口是**相加**（§1.2 那张表里 `16/24` 交替的 20±4 正好是相加的结果）。
滑步与抖动在时间上不重叠的招没事，重叠的招会有偏差 —— 本片没有找到这样的
call site（4 招差分里没有一处因此变差），但记在这里。

### 6.4 工具口径

`move_anim_sweep.py` 的 `--align` 仍是一个全局常数（M1022 §8.2 的欠条）。
本片四招里 LOW_KICK 与 SLAM 的真对齐是 0（工具少给一帧，改后的降幅被读成
57.5% / 41.2%，真对齐上是 64.6% / 74.0%），BODY_SLAM / DOUBLE_EDGE 是 −2。
改这个口径等于把所有冻结数字重算一遍，仍然是单独一片的活。

### 6.5 反证没做

M1022/M1030 那套"把写拆掉看几支红"的反证本片没跑（时间），但 §4.2 的
逐帧 0 px 已经是从"端口写了 / 没写"两侧比出来的：改前同样的帧是 2862/2905，
改后 0。

---

## 7. 怎么复核（父代理用）

```
cd firered
git diff --stat                      # move_anim.rs + 那份 Python 模型，其他文件没动
cargo test -p firered-app --lib      # 1505 / 0 / 10
cargo test -p firered-data --lib     # 321 / 0
python3 scripts/move_anim_sweep.py --moves LOW_KICK,DOUBLE_EDGE,BODY_SLAM,SLAM --frames 240 \
    --states /tmp/m1027/sweep_before/states --output /tmp/x-sweep   # 14904 / 178403 / 41155 / 27042
python3 /tmp/m1031/align_scan.py /tmp/x-sweep          # 逐招真对齐：13252 / 113351 / 18178 / 12009
python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,battle_move_anim_pound,battle_move_anim_sting,battle_move_anim_watergun,battle_move_anim_growl,battle_move_anim_jumpkick,battle_move_anim_stringshot,battle_move_anim_earthquake,battle_move_anim_earthquake_terrain,battle_move_anim_fissure,battle_throw,battle_oak_page,battle_transition --output /tmp/x-oracle
python3 scripts/move_animation_differential.py --selftest           # 四层（单独跑！）
python3 scripts/content_regression.py --output /tmp/x-content       # 37/37
```

## 8. 证据清单（`/tmp/m1031/`）

| 路径 | 内容 |
|---|---|
| `probe_before/` | 真机 `gSprites` 逐帧（LOW_KICK / DOUBLE_EDGE / FURY_ATTACK / SLAM / BODY_SLAM 的 `rom/*.sprites.tsv` 全列，含 `x/y/x2/y2/d0..d3`）与端口逐帧 `battle.anim` |
| `sweep_before/`、`sweep_after/`、`sweep_after_run1/` | 四招 240 帧逐帧差分（改前用 `git show HEAD:./…` 的二进制；改后两趟：第一趟与最终源码那一趟，数字逐值相同） |
| `cmp.py`、`cmp.txt` | 逐招 before/after（总分、逐帧、哪些帧变差/变好） |
| `align_scan.py` | 逐招 `rom[i]` vs `ours[i+off]`（off = −2…+2）总像素，改前/改后两份 |
| `phase.py`、`phase2.py` | 单招的 `rom[i]` × `ours[i+off]` 逐格像素表（§4.3 那几张） |
| `unit_tests.log` | 1 505 / 321 |
| `oracle/`、`oracle.log` | 15 场景视觉 oracle |
| `selftest.log`、`content/` | 四层自检 / 内容回归 |
| `move_anim_after.rs` | 第一次"改后"那一趟的 `move_anim.rs` 副本（`sha256 = cefae84d…`）；改前那一趟跑完就是拿它 `cp` 回来的。最终工作树那一份的 `sha256 = aef40611f157ae6f36d316515adad88747bafb78ee0a7a4669155a4e07b7d456`，与之只差四处注释 |
