# M876 — 招式动画结尾"等音效播完"（`Cmd_end` 的 SE 尾巴）按原作建模

日期：2026-09-22。范围：`crates/firered-app/src/move_anim.rs`（`IsSEPlaying` 的
两个 SE 播放器 + `sSoundAnimFramesToWait` 的 90 帧强停 + `stopsound`）、
`scripts/move_animation_differential.py`（独立实现同步：SE 尾巴 + M875 的淡入淡出
模型 + M870/M874 两条精灵生命期）、`docs/regression-m582/lifetime_audit.json`
（刷新）、`docs/regression-m876/`（证据）。

起点是 M866/M870/M875 三条 notes 里同一笔账：**动画总时长比真机短**，都归到
"`waitforvisualfinish` 不等 SE"。真凶其实是结尾的 `Cmd_end`（src/battle_anim.c:
466-500）：**脚本跑完之后还要等当前 SE 自然放完**，最多等 90 帧，超了就
`m4aMPlayStop(&gMPlayInfo_SE1/SE2)` 强停。

## 1. 原作这条尾巴的三段结构

```c
if (gAnimVisualTaskCount != 0 || gAnimSoundTaskCount != 0
 || sMonAnimTaskIdArray[0] != TASK_NONE || sMonAnimTaskIdArray[1] != TASK_NONE)
{ sSoundAnimFramesToWait = 0; sAnimFramesToWait = 1; return; }   // 还有东西在跑：计数归零

if (IsSEPlaying())
{
    if (++sSoundAnimFramesToWait <= 90) { sAnimFramesToWait = 1; return; }  // 等 SE
    else { m4aMPlayStop(&gMPlayInfo_SE1); m4aMPlayStop(&gMPlayInfo_SE2); }   // 第 91 拍强停
}
sSoundAnimFramesToWait = 0;      // 之后才做收尾（释放精灵图块等）
```

* `IsSEPlaying()`（src/sound.c:612-619）看的是 **SE1/SE2 两个 m4a 播放器的 TRACK
  位**，不是 `gAnimSoundTaskCount`：`playse`/`playsewithpan`/`panse*` 是**直接播音**
  （不计数），只有 `createsoundtask`（`SoundTask_*`）与 `panse*`/`loopsewithpan`
  的**滑音任务**才 `gAnimSoundTaskCount++`。**叫声走的是第三个播放器**
  （`IsCryPlaying` 读 `gMPlay_PokemonCry`，sound.c:539-545）——所以 `Cmd_end` 不直接
  等叫声，叫声是它的 `SoundTask_*`（那个任务自己轮询 `IsCryPlaying`）间接等到的。
* `Cmd_waitsound`（src/battle_anim.c:1526-1553）的 SE 段与 `end` **一样**，只是第一个
  条件只看 `gAnimSoundTaskCount`（不看视觉任务）。
* `Cmd_stopsound`（:1720-1725）= 立刻停两个 SE 播放器。
* `sMonAnimTaskIdArray` 那两条是 `monbg` 起的 `Task_InitUpdateMonBg`
  （:531-620），`clearmonbg` 销毁——端口把 `monbg` 建模成一条**瞬间的 fx**
  （没有对应任务），所以这两条在端口恒为"空"，见 §5。

## 2. 端口怎么落

`MoveAnim` 上加了两个字段，语义一对一：

| 字段 | 对应 |
|---|---|
| `se_until: [u32; 2]` | `gMPlayInfo_SE1`/`SE2`：每个播放器当前这条 cue 放到第几帧为止（`IsSEPlaying` = 有任何一个 `> 当前帧`） |
| `se_wait: u32` | `sSoundAnimFramesToWait`：`end`/`waitsound` 连续几拍发现"任务都完了但 SE 还在放" |

* **SE 长度从哪来**：`assets/sfx/index.json`（转换器离线渲染的 SE 表，`samples`/
  `seconds`/`rate`）——`play_se()` 查 `firered_data::sfx::se_for(id)`，取
  `player`（1 = SE1、2 = SE2，别的播放器不归 `IsSEPlaying` 管）与
  `round(seconds * 60)`（与 M585 给叫声的 60 fps 口径一致）。**`loops` 的 cue
  （表里只有 `SE_LOW_HEALTH`）永远不算放完**，只能靠 `stopsound` 或 90 帧强停——
  这正是那条上限存在的理由。
* **表里没有的 cue**（转换器只渲染了 255 条，招式脚本用到的还有些没进表）：
  `play_se` 直接返回（没有长度可等），等于不产生尾巴——如实记在 §5。
* `se_wait_step(tasks_done)` 复刻上面三段：任务没完 → 计数归零、等一拍；任务完了而
  SE 还在 → `se_wait += 1`，`<= 90` 就继续等，**第 91 拍把 `se_until` 清成 0**
  （= `m4aMPlayStop` 两个播放器）并让命令这一拍直接过；都没在放 → 归零、过。
* 播放点四处接上：`playse` / `playsewithpan` / `panse*`（直接播）与
  `SoundTask` 排到期的那些（`loopsewithpan` 的每一次、`waitplaysewithpan`）；
  `stopsound` 清空两个槽；`end` 与 `waitsound` 都走 `se_wait_step`。
* **不动非招式动画的路径**：这条尾巴只活在 `MoveAnim` 里（战斗里别处的 SE 由
  `crate::sfx` 那条独立通道管，代码一行没碰）。

## 3. 真机自己的数字（探针）

`tools/mgba/stinger_probe.lua` 读 `gAnimScriptActive`（EWRAM 0x02037EE1）——
`anim` 从 1 变回 0 的那一拍就是"脚本 + 尾巴"走完：

| 招式 | 真机总帧数 | 端口模型 | 差 | 真机数字来源 |
|---|---:|---:|---:|---|
| JUMP KICK | **50** | 36 | −14 | `docs/regression-m876/rom_jumpkick_probe.tsv`（24121→24171） |
| EARTHQUAKE | **207** | 129 | −78 | `rom_earthquake_probe.tsv`（24129→24336） |
| STRING SHOT | **225** | 220 | −5 | docs/regression-m875（M875 的探针） |
| GRASS_WHISTLE | 220（M571 notes 的说法，未复测） | 180 | −40 | — |

两条能对得上的：

* **JUMP KICK**：真机 50 帧里，最后 12 帧屏幕完全静止（`M857_SHOT` 逐帧截图：
  第 37 帧之后到第 54 帧一个像素都不变），也就是脚本早走完了，`end` 在等 SE 排空
  —— 尾巴存在，**就是这条模型在做的事**。端口这条吃到 0 帧，因为端口自己的脚本比
  真机早约 3 帧结束、而它的两条 SE（`SE_M_JUMP_KICK` 14 帧、`SE_M_COMET_PUNCH`
  9 帧）刚好在 `end` 之前放完（§5）。
* **EARTHQUAKE**：真机 207 帧 = 那条 `SE_M_EARTHQUAKE` 的**采样长度**（3.45 s =
  207 帧），也就是说 90 帧强停**没有生效**：`end` 每帧都发现还有任务在跑
  （`AnimTask_HorizontalShake` 两个：源里 state 0 是 `tMaxTime = 50` × 2 帧一拍
  = 100 帧，state 1 是 `tHorizOffset = 13` 每次 8 帧 ≈ 96 帧，合计 ≈ 200 帧），
  计数被一路归零，SE 就自然放到完。端口只给这条任务留了 **1 帧**
  （`AnimTask_HorizontalShake` 被归进 `ShakeMon` 家族、而它的参数布局不同，
  `repeats`/`interval` 读到 0），所以端口的 `end` 在第 39 帧就碰到"任务全完、
  SE 还在放"，于是吃了 90 帧强停 → 129。**模型的形状是对的**（强停 + 任务归零），
  差的是那条摇晃任务的生命期，见 §5。

## 4. 审计表前后

```
$ ./target/release/firered-app --move-anim-lifetime-audit /tmp/m876/lifetime_final.json
wrote lifetime audit: 356 moves, 364 fallback names, 3 model-dominated (>0.5)
$ cp /tmp/m876/lifetime_final.json docs/regression-m582/lifetime_audit.json
```

* **125 / 356 条招式变长**（都是"结尾的 SE 本来就没放完"），全部明细在
  `audit_deltas.txt`；头几条：

  | 招式 | 前 | 后 | Δ |
  |---|---:|---:|---:|
  | EARTHQUAKE | 39 | 129 | +90（吃到 90 帧强停） |
  | TWISTER | 96 | 181 | +85 |
  | FEATHER_DANCE | 63 | 140 | +77 |
  | TAIL_GLOW | 123 | 199 | +76 |
  | SUNNY_DAY | 79 | 153 | +74 |
  | MINIMIZE | 71 | 125 | +54 |
  | STRING_SHOT | 195 | 220 | +25 |
  | GRASS_WHISTLE | 163 | 180 | +17 |
  | JUMP_KICK | 36 | 36 | 0（§3：两条 SE 都赶在 `end` 前放完） |
  | TELEPORT | 90 | 91 | +1（尾巴最短的一档） |

* 兜底名字 **364 → 364**（不变：这次改的既不是模板数也不是兜底名单）；
  `model_dominated_gt50` **16 → 3** —— 时长普遍变长之后，"只靠猜的生命期撑起来
  的时长占比"掉下来了（这是顺带的好处，不是本轮目标）。
* 与真机的差距（§3）：JUMP KICK −14、EARTHQUAKE −78、STRING SHOT −5；上一轮
  M875 记的 STRING SHOT 差 5 帧这一笔现在**还是 5**（它的 SE 尾巴不吃：
  `SE_M_STRING_SHOT2` 在第 129 帧放、59 帧后结束，脚本到 220 才完）。

## 5. 预算与风险

* **断言一条没动**：`battle_loop` 的 `max_iters=700`、`wait(..., 600)`、
  `settle_*` 的预算都是**迭代/条件等待**，不是"按帧写死的动画长度"，所以变长的
  动画只是让每次等待多花几十帧，没有触发任何上限。唯一动过的测试期望值是
  §2 那批**合成脚本**里的 SE id（见下）。
* **单测里的合成脚本**：`move_anim.rs` 测试模块里 45 处 `playsewithpan 100`
  （= `SE_ORB`，0.2 s+ 的真 cue）之类的**帧标记**换成了 `id 0`
  （`MUS_DUMMY`，表里没有这条 → 不产生尾巴），因为那些用例钉的是**别的**模型
  （精灵/任务生命期），不该被 SE 尾巴拉长；`choosetwoturnanim` 与 `call/return`
  两条靠 SE 区分分支的用例改成用**pan** 区分。尾巴本身由 §6 的四条新单测钉住。
* 全量电池这一轮：20 个阶段里 **19 个 PASS**，只有 `oracle` 与 `move_anim` 红，
  两个都不是动画变长的锅——`oracle` 那次是**我自己**在电池跑的时候动了一次
  `cargo build --release`，把 oracle 正在拉起的端口进程打断（§7 有一次干净的
  单独复跑），`move_anim` 是 §8 那份 differential 残差 *本来就存在*、只是这次
  拿新鲜审计跑才露出来。**预算一个都没动**：
  * `playthrough` **844 s**（M875 那轮 841 s，+3 s）——动画普遍变长 30–90 帧，
    通关流程基本没变慢，因为流程里的回合大多是短动画的招式、而且 A 连打本来
    就在等前面的消息；
  * `content` 48 s、`field_move` 288 s、`dex` 13 s：与 M875 那轮同量级
    （47/292/13 s）。
* 单测的迭代预算（`battle_loop(max_iters=700)`、`wait(..., 600)`）一条没动也一条
  没爆：**断言不许动**，这里连预算都不需要抬。

## 6. 单测钉住了什么

| 单测 | 钉住的 |
|---|---|
| `end_waits_the_playing_se_out` | cue 自己的长度（`SE_M_JUMP_KICK` = 0.232 s = 14 帧）：`playse 136` 后 `end` 在第 15 帧结束；第 12 帧才播的那次在第 26 帧结束（只剩 14 帧要排） |
| `a_long_se_is_halted_after_ninety_frames` | 90 帧强停：`SE_M_EARTHQUAKE`（207 帧）下 `end` 只等 90 拍 |
| `a_running_task_restarts_the_se_countdown` | `gAnimSoundTaskCount`/视觉任务与 `IsSEPlaying` 的分工：22 帧的精灵把 90 帧的起点往后推（同一条 207 帧的 cue，总帧数 112 而不是 91） |
| `waitsound_drains_the_se_and_stopsound_ends_it` | `waitsound` 走同一条 SE 尾巴；`stopsound` = `m4aMPlayStop`，能把它切断 |
| `fade::*` / `move_anim::a_script_fade_*`（M875 既有） | 调色板淡入淡出的节拍与收尾（这轮把 `fade.rs` 的收尾从 4 拍改回 5 拍，与 `IsSoftwarePaletteFadeFinishing` 的计数器一致） |

`cargo test -p firered-app --lib`：**1335 passed / 0 failed / 10 ignored**
（1331 + 4 条新单测）。

## 7. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1335 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/move_animation_differential.py --selftest` | **ALL PASS / exit 0**，L1 356 条招式的帧数与 SFX 帧号逐条一致（含**删掉全部 `/tmp` 缓存后**重跑一次，见 §8.1） |
| `bash scripts/battery.sh --only move_anim,oracle` | **两个阶段都 PASS**（`battery_gate.log`：move_anim 1 s、oracle 283 s 全 48 场景） |
| 五个招式场景 oracle | **五张全 0 px，exit 0**（抓帧都在动画早段 ✓） |
| 全 48 场景 oracle（干净复跑：`bash scripts/battery.sh --only move_anim,oracle`） | **PASS，283 s，exit 0**（`battery_gate.log`） |
| `scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh --out /tmp/m876/battery`（全量，第一次） | 19 个 PASS / 2 个红（`battery.log`）：`oracle` 是被一次并发 `cargo build --release` 打断、`move_anim` 是 §8 的残差 |
| `bash scripts/battery.sh --out /tmp/m876/battery2`（**全量，收尾轮**） | **21 个阶段全绿**，28 分 8 秒（`battery2.log`：oracle 266 s 全 48 场景、playthrough 13/13 844 s、move_anim PASS） |
| `playthrough`（电池阶段） | **13/13，844 s**（M875 那轮 841 s）——变长的动画没有拖慢流程 |

## 8. differential：把"假绿"修掉，以及 11 条残差的逐条判定

### 8.1 "假绿"的根因（M876 收尾轮修的就是它）

`scripts/move_animation_differential.py` 的 Layer 1 拿 Python 独立重算一遍解释器
数学，再和 Rust 侧的审计对拍。问题是它**只在 `/tmp/move_anim_audit.json` 不存在
时才重算 Rust 审计** —— 那个文件一旦在，脚本就无条件相信它。于是：

* M875 改了淡入淡出的时长模型，却**从没同步**进 Python；
* 电池里 `move_anim` 阶段一直是 `PASS`，因为它拿的是一份 **M875 之前**的旧审计，
  两边旧数字恰好对上 —— **闸门是假绿的**，M875 的漂移就是这么溜过去的。

**修法**：审计不再是一个"路径"，而是"当前树的一个函数"：

* `rust_audit()` 每次都先 `cargo build -q -p firered-app --release`（已最新时是
  空操作），再算指纹；
* **指纹 = `crates/firered-app/src/**/*.rs` + `crates/firered-data/src/**/*.rs`
  + `assets/move_anims.json` + `assets/move_anim_sprites.json` + `Cargo.toml`
  的内容哈希**（故意 *不* 哈希 release 二进制：cargo 的产物不是位可复现的，
  哈希它会导致每次都不命中；先 build 已经保证了"源码就是全部真相"）；
* 指纹对不上 → **重算审计**写进脚本自己的缓存目录 `/tmp/move-anim-audit/`
  （`audit.json` + `.fingerprint`），对得上才复用；
* docstring 里写明了这条闸门保证什么（"对拍的 Rust 一侧永远是当前树"）。

**这条修法本身实测过**（不是只看绿）：

| 场景 | 结果 |
|---|---|
| `rm -rf /tmp/move-anim-audit /tmp/move_anim_audit.json` 后跑 | `[audit] regenerating` → **ALL PASS** |
| 再跑一次 | `[audit] cache hit (4da6137ca83c)` → **ALL PASS** |
| **故意把 `DEFAULT_SPRITE_LIFETIME` 25 改成 26**（源码真的变了） | 指纹变 `eb92dd9828f3` → **强制重算** → `LAYER1 FAIL (188)`：**旧缓存再也盖不住变化** |
| 改回 25 | 指纹回 `4da6137ca83c` → 重算 → **ALL PASS** |

### 8.2 11 条残差：每条都是 Python 侧陈旧，Rust 侧没发现错

判定口径：先看这一招的精灵/任务生命期在两端各自怎么算，再看真机脚本
（`data/battle_anim_scripts.s`）里那条 `createsprite` 的参数，最后按原作把 **Python
那份独立实现**改对（改的是它自己从资产/原作推出来的规则，不是抄 Rust 的输出）。

| # | 招式（差） | 差在哪 | 判定与改法 |
|---|---|---|---|
| 1 | `ICE_PUNCH` / `STEEL_WING` / `VITAL_THROW` / `WING_ATTACK`（+1 各一） | `gBasicHitSplatSpriteTemplate` 用了 affine 变体 **1** | Python 把命中火花写成固定 10 帧；原作的 `sAffineAnims_HitSplat` 变体 1 有 `(frame,0)` + `(frame,8)` 两条 → 多一拍。改成**读 `assets/move_anim_sprites.json` 的 affine 表**：`Σmax(dur,1)`（只数 `frame` 指令）+ 2（ending 那拍 + stored callback 的首拍） |
| 2 | `ICICLE_SPEAR` / `PIN_MISSILE` / `POISON_STING`（+1 各一） | 同上，变体 **2** | 同上（变体 2 也是两条 frame 指令 → 11 帧） |
| 3 | `ROCK_SMASH`（+1） | 同上，变体 **1** | 同上 |
| 4 | `EXTREME_SPEED`（+1） | 它 `jumpargeq` 进的那条 arm 里的命中火花（变体 ≥1） | 同上；改完连带清掉 |
| 5 | `SKULL_BASH`（+12） | `gSlideMonToOffsetAndBackSpriteTemplate` 在 Python 里落进 `MON_MOVE_TOKENS` 的兜底 9 帧；原作 `data[0] = args[4]` 走完还要 `SetCallbackToStoredInData6` 那拍和 stored callback（把 battler 弹回原位）那拍 | Python 改成 `max(args[4],1) + 1`：脚本里三处 `args[4]` 分别是 10/22/10 → 12/24/12 帧，与真机一致 |
| 6 | `STRING_SHOT`（−1，Python 反而长一拍） | `gStringWrapSpriteTemplate`：原作的 `++data[1] == 51` 销毁，但**创建帧自带一拍**（M874 的真机 dump：出现时 `d1` 已经是 1） | Python 的 `["count", 50]` 从"第一拍"起数 → 改成 `["count", 49]`，销毁提前一帧 |

改完 `LAYER1 cross-check PASS: 356 moves, frames + SFX identical`（原来的
`differential_residue.txt` 已随残差清零一并删掉，证据就是 `--selftest` 的输出与
`battery2.log`/`battery_gate.log` 的 `move_anim` 阶段）。

## 9. 还欠的 / 不确定

* **`AnimTask_HorizontalShake` 的生命期**：端口把它归进 `ShakeMon` 家族，而原作的
  参数是 `(battler, 振幅, tMaxTime)`，所以 `repeats`/`interval` 读到 0、任务只活
  1 帧。它的真实寿命 ≈ `2×tMaxTime + 8×(tInitHorizOffset−1) + 1`（EARTHQUAKE 的
  `(5, 10, 50)` 约 200 帧）。这条同时管着 EARTHQUAKE/FISSURE/MAGNITUDE 的**摇晃
  渲染**，补上之后 EARTHQUAKE 的总帧数才会从 129 走到真机的 207——本轮只把它记在
  这里（M876 的范围是尾巴本身）。
* **m4a 的收尾**：JUMP KICK 的真机尾巴看起来比 cue 的采样长度多 1–3 帧（也可能
  只是端口脚本早了几帧），本轮不建模这条常数。
* **没进 SE 表的 cue**：`play_se` 直接跳过（招式脚本用到的 SE 里有一批转换器没
  渲染），这些招式的尾巴仍然是 0。表覆盖率没有逐条统计。
* **`loopsewithpan` 的"循环"语义**：表里只有 `SE_LOW_HEALTH` 标了 `loops`，
  招式里 `loopsewithpan` 用的 cue 都是单次采样、靠任务重播；真机上如果某条 cue
  自带循环点而转换器没标出来，那条会少等（未验证）。
* **GRASS_WHISTLE 的 220**：这是 M571 notes 里的旧数字，本轮没复测（它的尾巴在
  这个模型下仍然吃不到：`panse SE_M_GRASSWHISTLE`（94 帧）在第 18 帧放，脚本到
  180 才完）。要坐实这条差 40 帧的成因，得先复测真机总长。
* `gAnimSoundTaskCount` 在端口里由 `sound_tasks` 与 `SoundTask_*` 的视觉任务
  合并承担（两者在 `end` 里等价，但 `waitsound` 只看前者），这还是 M554 时期的
  近似，本轮没动。
* **differential 的缓存指纹**覆盖 `crates/firered-app/src/**` +
  `crates/firered-data/src/**` + 两个生成资产 + `Cargo.toml` 的内容；构建脚本
  之外的东西（例如 `scripts/*.py` 里别的生成器）改了不会让指纹变——审计本身只
  依赖前者，所以这是有意的；要更保守可以把整棵树纳入指纹，代价是每次重算。
* §8.2 那 11 条里没有一条判成"Rust 侧真错"，因此**没有**因此改动 Rust 的行为；
  但 §3 的 `AnimTask_HorizontalShake` 是**已知的 Rust 侧真错**（§9 第一条），
  它不在 differential 的账上（那 356 条招式的模型对得上，是因为两边的这条任务
  都错得一样）。
