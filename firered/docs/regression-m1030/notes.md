# M1030 —— `AnimTask_RotateMonSpriteToSide` 真的写旋转（DOUBLE_EDGE / FURY_ATTACK /
# LOW_KICK / SKULL_BASH / ARM_THRUST）

起点 `91f8f9f4`（M1029 的提交）。改动全部留在工作树（未提交、未 push）。

> **一句话结论**：`_Step` 那支状态机现在真的跑在端口里了 ——
> `move_anim.rs` 的 `RotateMonToSide` 同时承载 `...ToSideAndRestore`（PECK）与
> `...SpriteToSide` 两个 init，逐帧 `rot += step` 写进**每个立绘自己的**矩阵
> （新字段 `MoveAnim::sprite_rot`：矩阵属于 sprite、不属于 task，所以 mode 0 那一段
> 走人之后 tilt 留在原地，DOUBLE_EDGE/ARM_THRUST 的第二支正是从那里接着转），
> `data[7]` 决定侧向取负与 `SetBattlerSpriteYOffsetFromRotation` 的 y 补偿。
> 真机对拍（`--align 1`）逐帧核过：**FURY_ATTACK 攻方立绘那一块 `40,50,120,120` 的盒
> 在整段 tilt 上 0 px**，LOW_KICK 目标立绘从 362…639 px/帧 落到 42 px/帧（那 42 px 是
> tilt 之外本来就有的旧账）。差分：FURY_ATTACK **12919 → 9338（−3581）**、
> LOW_KICK **39388 → 35060（−4328）**、DOUBLE_EDGE **313050 → 303029（−10021）**，
> 三招全降、无一句变差。15 张冻结场景逐张仍 **0 px**，内容 37/37。

---

## 1. 真机读数（`--monprobe`，`/tmp/m1030/probe_before{,2}`）

M1029 给探针加的那六列（`affine matrixNum pa pb pc pd`）这次读的是**五个立绘自己**。
先把三件事分开（下面每一张表都要用到）：

* `struct Sprite` 的 `y2`（+0x26）与 `oam.affineMode`（+0x00 bit8..9）是**当帧的
  写**（探针在 `runFrame()` 之后读结构体）；
* OAM 里那个矩阵（`OAM+32n+6`）是 `CopyMatricesToOamBuffer` 在**上一帧**的
  `BuildOamBuffer` 里拷进去的，所以比写晚 **2** 帧（M1029 §6.4 已经量过这一条）；
* PNG（`animshots` 与 `monsprites` 同一拍 dump）于是比写晚 **1** 帧。

### 1.1 FURY_ATTACK —— `[4, 256, ANIM_ATTACKER, 2]`（攻方 = 玩家侧）

`0x020207D4`（base `02020284` slot 20 / `0202063C` slot 6，两个视图同一格）的立绘行：

| rom 帧 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---|---|---|---|---|---|---|---|---|
| `y2`（当帧写） | 1 | 2 | 3 | 2 | 1 | 0 | 0 | 0 | 0 |
| `pb,pc`（矩阵，滞后 2） | | `6,-6` | `12,-12` | `18,-18` | `25,-25` | `18,-18` | `12,-12` | `6,-6` | `0,0` |
| 反推 rot | | −256 | −512 | −768 | −1024 | −768 | −512 | −256 | 0 |
| `affine` | 3 | 3 | 3 | 3 | 3 | 3 | 1 | 1 | 1 |

`affine = 3`（`ST_OAM_AFFINE_DOUBLE`，`PrepareBattlerSpriteForRotScale`）在 f7 就立起来了
—— 也就是**任务的创建帧**，而它那一帧的矩阵还是单位阵：`_Step` 的第一次调用
（rot −256、`y2 = |6| >> 3 = 0`）也在 f7 同一帧落地（f7 的 `y2 = 0`，与"没写"不可分，
但 f8 的 `y2 = 1` 只能是第二次调用 −512 的 `|12|>>3`）。**八次调用 = 4×2，最后一次
（rot 0）在 f14 顺手 `ResetSpriteRotScale`（f14 的 `affine` 掉回 1）。**

### 1.2 LOW_KICK —— `[6, 384, ANIM_TARGET, 2]`（目标 = 敌方）

目标是敌方 ⇒ `data[7] = 0`：**不取负、也不写 y 补偿**（整段 `y2` 恒 0，`monprobe`
里那条立绘行只在 `x2/y2` 非零时才落盘，所以它压根没出现过）。矩阵那一列
（slot 22，滞后 2）从 f15 走到 f25：

| rom 帧 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `pb,pc` | `6,-6` | `18,-18` | `25,-25` | `37,-37` | `43,-43` | `56,-56` | `43,-43` | `37,-37` | `25,-25` | `18,-18` | `6,-6` |
| rot | 384 | 768 | 1152 | 1536 | 1920 | 2304 | 1920 | 1536 | 1152 | 768 | 384 |

12 次调用（6 + 6）：写落在 f13…f24，矩阵读出来就是上面 11 个非单位阵 + 第 12 次的
单位阵。

### 1.3 DOUBLE_EDGE —— `[8, -256, ANIM_ATTACKER, 0]` 然后 `[8, -256, ANIM_ATTACKER, 1]`

同一行（攻方 = 玩家侧），这一段把"矩阵属于 sprite、不属于 task"钉死了：

| rom 帧 | 80 | 81 | … | 87 | 88 … 118 | 119 | 120 | … | 126 | 127 | 128 | 129 | 130 | 131 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `y2` | 0 | 1 | … | 6 | **6（不动 31 帧）** | 7 | 7 | … | 12 | 9 | 7 | 4 | 2 | 0 |
| `affine` | 3 | 3 | | 3 | 3 | 3 | 3 | | **1** | 1 | 1 | 1 | 1 | 1 |
| 矩阵(滞后 2) | 单位 | | | `49,-49` | `49,-49`（停住） | | `56,-56` | … | `86,-86` | `92,-92` | 单位 | 单位 | 单位 | 单位 |

* mode 0 那一段（8 次调用，f80…f87）走到 **rot = +2048** 就把任务销毁掉，
  **不 reset**：tilt 与原 `y2 = 6` 原地留了 31 帧，直到第二支任务在 f119 接上；
* 第二支的任务是 mode 1，它的 init 把 `data[3]` 直接算成 `args[0]*args[1]`（= 2048，
  与上一支停的地方重合），八次调用把它推到 4096 才 `ResetSpriteRotScale`（f126）；
* 那个 `y2 = 12` 是**最后一次** `SetBattlerSpriteYOffsetFromRotation` 写的（`|sine(16)|>>3`），
  ROM 自己的收尾交给脚本紧接着的两支 `gSlideMonToOriginalPosSpriteTemplate`：
  f127…f131 的 `y2 = 9 7 4 2 0` 就是它在把 `x2` 20→0 的同时把 `y2` 拉回 0
  （`SlideMonToOriginalPos_Step` 里 `monSprite->y2 = 0`）。**端口这两支还是纯
  `Countdown`**（§6.1）。

### 1.4 SKULL_BASH / ARM_THRUST（顺带量了，两支都在这 5 招里）

* **SKULL_BASH** `[16, 96, ANIM_ATTACKER, 2]`：`affine=3` 的创建帧在 f13，
  第一次调用（rot −96）也在 f13；32 次调用（16 + 16）走到 −1536（矩阵 `37,-37`）
  再回 0，第 32 次（f44）reset。`y2` 一列 `0…6…0` 走满 —— 与端口模型逐值同源。
* **ARM_THRUST** `[8, 5, ANIM_ATTACKER, 0]` + `[8, 5, ANIM_ATTACKER, 1]`：
  步进只有 **5**（1/65536 圈的单位），所以矩阵**整段都读成同一个 `(255,6,-6,255)`**
  —— rot ∈ [−256, −1] 的高字节相同、硬件只看高字节。它同时也证实了 mode 0 → mode 1
  的接力：第二支的起点 = `args[0]*args[1]` = 40（第一支正好停在 −40）。

---

## 2. 改了什么

| 文件 | 改动 |
|---|---|
| `crates/firered-app/src/move_anim.rs` | `RotateMonToSide` 扩成两支任务共用：新 `compensate_y`（= `data[7]`）、两个构造子 `and_restore` / `to_side`、`step()` 多收一个 `&mut [Option<i32>; 2]`（矩阵）；新字段 `MoveAnim::sprite_rot`（每个立绘一份，`drawn_rotation` 改成同一形状的快照）＋ `mon_rotation`/`drawn_mon_rotation` 返回 `(enemy, player)`；`cmd_createvisualtask` 把 `AnimTask_RotateMonSpriteToSide` 从 `Fixed` 换成这支机器；3 支新单测（PECK 那支改了断言口径） |
| `crates/firered-app/src/battle.rs` | `debug_mon_sprite_rotation` 变成 `drawn_mon_rotation` 的直通（通道本身已经是两侧一份），文档同步；M1029 那支像素测试改用新的 per-side 口径（断言一字未改） |
| `crates/firered-app/src/game.rs` | `battle.anim` 探针的 `rot`/`rot_drawn` 去掉那个把单值拆成两侧的闭包（通道已经是两侧一份） |
| `scripts/move_animation_differential.py` | 第 1 层的 Python 模型：`AnimTask_RotateMonSpriteToSide` 由 `fixed(frames*legs+1)` 改成 `calls(max(frames,1)*legs)`（创建帧自己那次调用也算在内，与 `...AndRestore` 同口径） |

### 2.1 状态机（`move_anim.rs`）

两支 init 的算术**并成一处**（这是 `_Step` 本来就共享的那一支）：

```rust
let sign = if side_is_player { -1 } else { 1 };     // 玩家侧才取负（见下）
let step = sign * g(1);
let rotation = if g(3) != 1 { 0 } else { sign * g(0) * g(1) };   // mode 1 的起点
```

为什么两支能共用：`...AndRestore` 先把 `args[1]` 按"不玩家侧"镜像一次，再因为
`data[7] = 1` 无条件取负；`...SpriteToSide` 不镜像，只在"是玩家侧"时取负 ——
**两次取负叠出来的净符号相同**（玩家侧恒负、敌方侧恒正）。差别只剩 `data[7]` 的
第二个用处：`...AndRestore` 恒 1（PECK 的目标是敌方也照样补 y），
`...SpriteToSide` 只有玩家侧才补。这句写进了两个构造子的文档里。

body 的实际走向（`step()`）：

* 每次调用 `rot += step`，写 `sprite_rot[slot] = Some(rot)`，`compensate_y` 时再写
  `shakes[slot][1] = |sin(rot>>8)| >> 3`（`SetBattlerSpriteYOffsetFromRotation`，
  M1027 已经拿 PECK 的 `2 4 7 4 2` 钉过）；
* 数到 `frames`：mode 2 → 步进取负、`mode = 1`、计数器清零（**两段帧数各自算**）；
  mode 1 → 写 `Some(0)`（`ResetSpriteRotScale` 写的就是单位阵）并销毁；
  **mode 0 → 直接销毁、什么都不复位**（矩阵与 `y2` 留在原地，§1.3）。

创建帧那次调用：两支 init 都**不**自己调 `_Step`，但 ROM 那一帧的 `RunTasks` 会跑到
刚建好的任务（`Cmd_createvisualtask` 建完任务就返回，创建者那两个 task 的下标更大），
所以端口在 dispatch 那一帧显式跑一次 —— 与 PECK 那支的老代码同一约定，也和
§1.1/§1.3/§1.4 三张表对得上（`affine=3` 与第一次写同帧）。

**帧数记账**：`max(frames,1) * legs` 次调用，最后一次销毁。老代码是
`frames*legs + 1` 次、且没有创建帧那一次 —— 也就是说这个任务的寿命**短了 2 帧**，
第一次写**早了一帧**。两处都与真机对上了（§3.1 的像素与 §1 的读数）。

### 2.2 矩阵属于 sprite（`sprite_rot`）

`RotateMonToSide` 的 `rotation` 字段现在是**任务自己**的；立绘上真正的那个数在
`MoveAnim::sprite_rot`：`[slot]`，0 玩家侧、1 敌方侧，初始 `None`。
`tick()` 开头照旧快照 `drawn_rotation = sprite_rot`（一帧延迟，与 x/y 同一条规则），
渲染器（`battle.rs`）读的仍是 `drawn_mon_rotation()`，只是现在返回
`(enemy, player)` 两侧 —— DOUBLE_EDGE 本来就会**同时**转攻守两个立绘（816/817 与
822/823 各一对），单值通道会丢掉一半。

`None`（从没被写过）与 `Some(0)`（被 `ResetSpriteRotScale` 写过单位阵）在绘制上
逐像素等价（`mon_affine_matrix(m, 0)` 就是 `blit_affine_mon` 老的 `pa`，M1029 §2），
所以 15 张冻结场景看不到任何差别 —— 它们一次都不会写这个字段。

### 2.3 Python 模型同步

`scripts/move_animation_differential.py` 的第 1 层解释器里，
`AnimTask_RotateMonSpriteToSide` 从 `["fixed", frames*legs + 1]` 改成
`["calls", max(frames,1)*legs]`，并在 `createvisualtask` 那一支里**创建帧先跑一次**
（`calls` 机器本来就有这个分支，与 `...AndRestore` 完全同一条路）。
第 1 层（356 招帧数 + SFX）就是这一条对不对的判据（§5）。

---

## 3. 差分（真机串行，`--align 1`，`/tmp/m1030/sweep_{before,after}`）

### 3.1 三招总分

| 招式 | rom 帧 | port 帧（前 → 后） | 总差改前 | 总差改后 | 变化 | worst（前 → 后） |
|---|---|---|---|---|---|---|
| **LOW_KICK** | 32 | 37 → 37 | 39 388 | **35 060** | **−4 328（−11.0%）** | 2322@24 → 2002@24 |
| **DOUBLE_EDGE** | 140 | 137 → 135 | 313 050 | **303 029** | **−10 021（−3.2%）** | 17814@82 → 17784@82 |
| **FURY_ATTACK** | 43 | 43 → 43 | 12 919 | **9 338** | **−3 581（−27.7%）** | 1093@12 → 973@18 |

三招**没有一句变差**（逐帧核过 `px_after > px_before` 的帧数 = 0）。

### 3.2 只看"旋转那一段"：帧对齐后的 px

总分被端口**别的**旧账压着（LOW_KICK 的 `gSlidingKick`/`gSlideMonToOffset`、
DOUBLE_EDGE 的 ±20 px 滑步都没实现，见 §6.2），所以把立绘那一块切出来单看：

| 招式 | 区域（x0,y0,x1,y1） | tilt 窗口 | `--align 1` 改前 | 改后 | 邻位对齐（align 0 / 2） |
|---|---|---|---|---|---|
| FURY_ATTACK（攻方立绘） | `40,50,120,120` | rom 6…17 | 0 / **309…360** | **0 / 0** | 309…360 / 309…360 |
| LOW_KICK（目标立绘） | `135,30,212,115` | rom 15…25 | 108 / **362…639** | **42 / 42…319** | 158…284 / 158…284 |
| DOUBLE_EDGE（攻方立绘） | `40,50,120,120` | rom 80…131 | 1629 / **~1600** | 1570 / **~1400** | 都在 1500 上下（滑步旧账压住） |

* FURY_ATTACK 那两列是**逐帧 0 px**：整个 tilt（`-256 … -1024 … -256`）连 y 补偿
  （`y2 = 1 2 3 2 1`）在内一块不差，邻位对齐立刻掉到 300+ px —— 相位也钉住了；
* LOW_KICK 的 42 px 是**tilt 窗口之外一样有的常数残差**（bbox `143,70,162,74`，
  19×4 的一小条，端口自己的命中星/图层旧账），窗口内掉到它就从 400…600 落到 42；
  rom 24 那一帧还剩 319 px，是端口这一招**长度 37 对真机 32** 造成的 kick/hit-splat
  相位漂移（那一帧端口自己的相邻帧差也有 408 px，真机只有 146 px），不是 tilt；
* DOUBLE_EDGE 的 tilt 确实画出去了（攻方立绘每帧少 80…250 px），但那一招 30 万 px
  的大头是 ±20 px 滑步没实现（同一块里 1500 px 上下），所以总分只降 3.2%。

### 3.3 端口逐帧读数（真机 ↔ 端口，FURY_ATTACK）

`--align 1`：真机第 j 张 PNG ↔ 端口第 j-1 帧。

| rom 帧 | ROM 立绘行（当帧写） | ROM 矩阵（滞后 2） | port 帧 | port `rot` | port `rot_drawn` | port `y2` |
|---|---|---|---|---|---|---|
| 7 | `affine 3`，单位阵，`y2 0` | | 6 | `None` | `None` | 0 |
| 8 | `y2 1` | | 7 | −256 | `None` | 0 |
| 9 | `y2 2` | `255,6,-6,255` | 8 | −512 | −256 | 1 |
| 10 | `y2 3` | `255,12,-12,255` | 9 | −768 | −512 | 2 |
| 11 | `y2 2` | `255,18,-18,255` | 10 | −1024 | −768 | 3 |
| 12 | `y2 1` | `254,25,-25,254` | 11 | −768 | −1024 | 2 |
| 13 | `y2 0` | `255,18,-18,255` | 12 | −512 | −768 | 1 |
| 14 | `affine 1`（reset） | `255,12,-12,255` | 13 | −256 | −512 | 0 |
| 15 | | `255,6,-6,255` | 14 | 0 | −256 | 0 |
| 16 | | 单位阵 | 15 | 0 | 0 | 0 |

三列关系一次说清：**"任务自己的写"同帧对得上**（端口 `rot` 的 f7…f14 = 真机立绘行的
f7…f14，M1029 对 PECK 记的是同一条）；**屏幕上它出现的时刻差一帧** —— 端口的
`rot_drawn` 是上一帧的写，真机的 OAM 矩阵比写再晚一帧，两边合起来正好是
`--align 1`（端口第 f 帧的画 = 真机第 f+1 张 PNG）。矩阵逐值也同源：
`obj_affine_matrix(-256/-512/-768/-1024)` = `(255,6,-6,255)/(255,12,-12,255)/
(255,18,-18,255)/(254,25,-25,254)`，与真机那一列一字不差。

### 3.4 另外两招的端口逐帧读数（mode 0 → mode 1 的接力）

`probe_after` 里这两招的 `rot.player` 序列（每一条都是"值变了才打一行"）：

* **ARM_THRUST** `[8, 5, …, 0]` + `[8, 5, …, 1]`：`−5 −10 … −40`（f7…f14，mode 0 那支
  走完就销毁）→ **`−40` 原地留 31 帧**（f15…f45）→ `−45 … −75`（f46…f52，第二支从
  `args[0]*args[1]` 算出来的**同一个 −40** 接着走）→ f53 写 `0`（reset）。
  真机那一列整段都是同一个 `(255,6,-6,255)`（§1.4），相位与这里一致；
* **DOUBLE_EDGE**：`256 512 … 2048`（f77…f84，`y2 = 0 1 2 3 3 4 5 6`）→ `2048` 留
  30 帧（f85…f114，**矩阵与 `y2` 都不动**）→ `2304 … 3840`（f115…f121，
  `y2 = 7 7 8 9 10 10 11`）→ f122 reset 回 `0/0`。真机同一段（§1.3）是
  `y2 = 0 1 2 3 3 4 5 6` → 停 31 帧 → `7 7 8 9 10 10 11 12` —— **逐值相同**（只有
  最后那个 `12` 例外：§6.1 的取舍），只是端口这一招整体短 5 帧（§6.4），
  所以窗口平移了几帧。

---

## 4. 单测（app 1 499 → **1 502**）

| 测试名 | 位置 | 钉住什么 |
|---|---|---|
| `move_anim::tests::anim_task_rotate_mon_sprite_to_side_walks_low_kicks_foe` | `move_anim.rs` | mode 2 的单程：`[6, 384, ANIM_TARGET, 2]` 的 12 次调用 `384 768 1152 1536 1920 2304 1920 … 384 0`、`drawn` 恰好慢一帧、尾部 `Some(0)`（reset 的单位阵留在 sprite 上）、**敌方侧的立绘一次 `y2` 都不写**、任务占 12 帧 |
| `move_anim::tests::anim_task_rotate_mon_sprite_to_side_compensates_the_players_sprite` | `move_anim.rs` | 同一支任务在玩家侧的取负（`-256 … -1024 … -256 0`）与 y 补偿 `0 1 2 3 2 1 0 0`（真机读数就是中间那五个） |
| `move_anim::tests::rotate_mon_sprite_to_side_hands_a_mode_0_leg_to_the_next_task` | `move_anim.rs` | DOUBLE_EDGE 的两支：mode 0 那支销毁后**矩阵与 `y2` 停在原地**（中间那段无任务的帧里 `Some(2048)` / `y2 6` 不动）、第二支（mode 1）从 `args[0]*args[1]` 的 2048 接着走到 4096、`y2 = 7 7 8 9 10 10 11`（第 8 个按 §6.1 清 0）、最后一次 reset 回 `Some(0)/0` |
| `move_anim::tests::anim_task_rotate_mon_to_side_walks_pecks_rotation`（改断言） | `move_anim.rs` | M1029 的 PECK 那支：`rot`/`drawn` 改成通道的新口径 `(enemy, player)` 的两半，逐帧序列、滞后、末尾"冻结"一字未改；`mon_rotation()` 在 reset 之后从 `None` 变成 `Some(0)`（矩阵留在 sprite 上） |
| `battle::tests::the_foe_sprite_tilts_with_the_rotation_one_frame_late`（改取数） | `battle.rs` | M1029 的**像素**测试：投票式断言（从帧缓冲里数"哪个角度落点颜色对上"）保持原样，只把"读哪一半"换成新口径——`debug_mon_sprite_rotation().0` 与 `drawn_mon_rotation().0` |

**反证（两次都实测，跑完当场还原、`git diff` 与还原前逐字节相同）**：

1. 把 `step()` 里 `rots[slot] = Some(self.rotation)` 那一行去掉（tilt 照算、
   只是不落到 sprite 上）：**5 支红** —— 3 支新单测 + PECK 那支
   （`left: [None ×11, Some(0)] / right: [Some(384) …]`）+ M1029 的像素测试
   （`battle.rs:36380` 上 `Option::unwrap()` 空值）。
2. 只把 `to_side` 的 `compensate_y` 恒设成 `false`（取负照旧）：玩家侧那支红在
   `y2` 序列上 —— `left: [0, 0, 0, 0, 0, 0, 0, 0]` 对
   `right: [0, 1, 2, 3, 2, 1, 0, 0]`（真机读数的正是中间五个）。

---

## 5. 门控（全部在改后重跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1 502 / 0 / 10**（基线 1 499 + 本片 3 支） | `/tmp/m1030/unit_tests.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 / 0** | 同上 |
| 招式差分 | `move_anim_sweep.py --moves LOW_KICK,DOUBLE_EDGE,FURY_ATTACK --frames 240` | §3.1（39 388→35 060 / 313 050→303 029 / 12 919→9 338） | `/tmp/m1030/sweep_{before,after}/` |
| 真机对拍 | `move_anim_sweep.py --monprobe --moves LOW_KICK,DOUBLE_EDGE,FURY_ATTACK,ARM_THRUST --frames 150` | §1、§3.3 | `/tmp/m1030/probe_{before2,after}/`（`rom/*.sprites.tsv` 全列 + `report.json`） |
| 视觉 oracle（15 场景） | `visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim{,_pound,_sting,_watergun,_growl,_jumpkick,_stringshot,_earthquake,_earthquake_terrain,_fissure},battle_throw,battle_oak_page,battle_transition` | **15/15 逐张 0 px**、`strict_ok`/`calibration_ok` 都 true，188.5 s | `/tmp/m1030/oracle/report.json` |
| 四层自检 | `move_animation_differential.py --selftest` | **四层全 PASS**；第 1 层 `356 moves, frames + SFX identical`；第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（与 M1027/M1029 同一组数字，基线文件未改），并打出 `6 name(s) since implemented: …` | `/tmp/m1030/selftest.log` |
| 内容回归 | `content_regression.py --output /tmp/m1030/content` | **37/37 pass** | `/tmp/m1030/content/report.json` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1030/battery` | **全部阶段 PASS、30 分 51 秒**；`oracle` 912 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 327 s / **16/16**、`move_anim` 四层 PASS | 证据 `/tmp/m1030/battery/`，日志 `/tmp/m1030/battery-run.log` |

阈值/断言一个都没放宽；本片**没有**跑 `scripts/battery.sh`（作业单边界）。

### 5.1 四层自检的两处读法

* **第 1 层**就是 §2.3 那条模型同步的判据：356 招的帧数与 SFX 逐条相同，
  说明 `AnimTask_RotateMonSpriteToSide` 的新 `calls` 机器与 Rust 侧逐帧一致
  （这一层**只有**在两边同时改对时才绿，所以它同时也是那段 `+1 → max(frames,1)*legs`
  改动的回归网）。
* **第 4 层**没变（576 / 155 / 109，`6 name(s) since implemented` 还是 M1027–M1029
  那六个名字）：这一层只问"`cmd_createvisualtask` 认不认得这个名字"，本片改的是
  一个**早就认得**的名字（`AnimTask_RotateMonSpriteToSide` 一直在表里，只是落在
  `Fixed` 的帧数账上）—— 这正是 M1019 记下的那一层看不见的缺口，也是本片存在的
  理由：名字在、帧数对、画面什么都没有。
* `--selftest` 跑在最后（它会把 release 二进制打回无 feature 版，M1025 §7.2），
  所以上面所有差分/探针/oracle 用的都是带 `debug-server` 的 release 二进制，
  源码与最终工作树一致。

---

## 6. 坑 / 与作业单预期不符的地方

### 6.1 `y2` 在 mode 1 的 reset 上是端口**故意**与 `_Step` 的字面不同

`ResetSpriteRotScale` 不碰 `y2`，所以真机最后一次 `SetBattlerSpriteYOffsetFromRotation`
写的那个值会留下 —— DOUBLE_EDGE 的第二支收在 rot 4096，`y2 = |sine(16)| >> 3 = 12`，
真机带着这个 12 过到 f126，再由脚本紧接着的
`gSlideMonToOriginalPosSpriteTemplate` 在 f127…f131 把它拉回 `9 7 4 2 0`（§1.3）。
端口那一族滑步 sprite 还是**纯 `Countdown`**（`move_anim.rs:5048` 一带，一个字段都不写），
所以本片选择：reset 那一帧**连 `y2` 一起清 0**。代价是 f127…f130 这 4 帧端口比真机
矮 0…9 px；不这么做的话端口会在剩下的十几帧里一直低 12 px（真机已经回 0）。
两条路都不是字面忠实，取像素更近的那条，并把"欠的是滑步那一族"记在这里。

### 6.2 这 5 招的差分大头**不是**旋转：`gSlideMonToOffset*` / `gSlidingKick`

* LOW_KICK 的 `gSlideMonToOffsetSpriteTemplate`（攻方 +20 px）与
  `gSlidingKickSpriteTemplate` 在端口都没有写立绘的位移（`off.player` 整段恒 0，
  §3.1 那些 1700 px/帧 的底噪就是它）；
* DOUBLE_EDGE 的 ±20 px 滑步同理，30 万 px 的大头在这里；
* 真机那一列 `0x020207D4` 的 `x2` 在 DOUBLE_EDGE 是 `20 → … → 4 → 0`
  （`SlideMonToOriginalPos_Step` 的 lerp），端口一分不动。
  下一批要做"立绘位移"的话，这一族（`SlideMonToOffset` / `…AndBack` /
  `…OriginalPos` 三支 + `gSlidingKick`）是一处，且必须与 §6.1 一起做。

### 6.3 ARM_THRUST 的旋转在屏幕上看不见

步进 5（1/65536 圈）→ 整段 rot ∈ [−256, −1]，硬件只读高字节，矩阵恒
`(255,6,-6,255)`；`y2` 也恒 0（`|6|>>3`）。所以它在这片里是"接通了但像素上无感"，
差分表里没有它（作业单也只点名它属于这 5 招）。

### 6.4 端口 LOW_KICK / DOUBLE_EDGE 的长度与真机还差几帧

LOW_KICK 端口 37 帧对真机 32、DOUBLE_EDGE 端口 135 对真机 140（本片把 DOUBLE_EDGE
从 137 缩到 135：rotate 任务寿命短了 2 帧）。这两处的长度差是**别的** sprite/task
的记账，不是这一支；逐帧对齐比对不受影响（两侧都从动画第一帧起编号），但尾部
几帧会被 sweep 记成 `px_vs_port_last`。

### 6.5 竞赛分支没建

`AnimTask_RotateMonSpriteToSide` 在 contest 里 `data[7] = 1` 且**跳过**那次取负
（`if (data[7] && !IsContest())`）。端口没有竞赛，`to_side` 只建了战斗那一段，
文档里写明了。

---

## 7. 怎么复核（父代理用）

```
cd firered
git diff --stat                      # move_anim.rs / battle.rs / game.rs / move_animation_differential.py
cargo test -p firered-app --lib      # 1502 / 0 / 10
cargo test -p firered-data --lib     # 321 / 0
python3 scripts/move_anim_sweep.py --moves LOW_KICK,DOUBLE_EDGE,FURY_ATTACK --frames 240 \
    --states /tmp/m1027/sweep_before/states --output /tmp/x-sweep   # 35060 / 303029 / 9338
python3 scripts/move_anim_sweep.py --monprobe --moves FURY_ATTACK --frames 150 \
    --states /tmp/m1027/sweep_before/states --output /tmp/x-probe   # 端口 rot 与真机立绘行同帧
python3 scripts/visual_oracle.py --scenes bedroom,battle_turn,battle_move_anim,... --output /tmp/x-oracle
python3 scripts/move_animation_differential.py --selftest           # 四层（单独跑！）
python3 scripts/content_regression.py --output /tmp/x-content       # 37/37
```

## 8. 证据清单（`/tmp/m1030/`）

| 路径 | 内容 |
|---|---|
| `probe_before2/`、`probe_after/` | 真机立绘行（TSV 全列，含 `affine/matrixNum/pa..pd`）与端口逐帧 `battle.anim`（`rot`/`rot_drawn`/`shake`），5 招 |
| `probe_before/` | LOW_KICK/DOUBLE_EDGE 的第一批 60 帧读数（LOW_KICK 的矩阵窗口就是从这一份读出） |
| `sweep_before/`、`sweep_after/` | 三招 240 帧逐帧差分（改前/改后同一批真机帧） |
| `sweep_after2/` | §4 的反证跑完、源码还原之后**原样重跑**的一次（35 060 / 303 029 / 9 338，逐值相同）—— 证明 §3 那批证据对应的就是最终工作树 |
| `unit_tests.log` | 1 502 / 321 |
| `oracle/`、`oracle.log`（并入 `gates.log`） | 15 场景视觉 oracle |
| `selftest.log`、`content/` | 四层自检 / 内容回归 |
| `cmp.py` | 逐招 before/after 对比脚本（含"哪些帧变差"） |
