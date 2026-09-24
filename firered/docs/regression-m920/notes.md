# M920 — 三处送出声的**时机**修正（`PlaySE` 与换图同帧）+ `USER_FRAME_TYPE` 改线程局部（消掉一条 flake）

日期：2026-09-24。这一片起于 M918/M919 的收尾：把「送出」那条链上的**声音何时响**按原作
的调用点重新对一遍，顺手把上一次全量单测里冒出来的一条 flake 从根上拆掉；并给出下一片
（M921「整段送出逐帧场景」）需要的**逐帧量法**与读数。

## 1. 规则：`PlaySE` 是同步的，落在**换这一张图的那一帧**

原作里这三条声都是**同一个回调/任务里**紧接着换图动作的普通 `PlaySE`：

| 位置 | 原作 | 换图 | 声音 |
|---|---|---|---|
| 敌对送出开球 | `SpriteCB_ReleaseMonFromBall`（src/pokeball.c:763-770） | `StartSpriteAnim(sprite, 1)` | `AnimateBallOpenParticles` 尾上 `PlaySE(SE_BALL_OPEN)`（src/battle_anim_special.c:1427-1439） |
| 我方抛出 | `AnimTask_ThrowBallSpecial_PlaySfx`（src/battle_anim_special.c:790-799） | 训练家 sprite 的 `animCmdIndex == 1`（`sAnimCmd_Red_1` 第二条） | `PlaySE12WithPanning(SE_BALL_THROW, 0)` |
| 我方开球 | `SpriteCB_PlayerMonSendOut_2` → `SpriteCB_ReleaseMonFromBall`（同上） | `StartSpriteAnim(sprite, 1)` | 同敌对 |
| 开场 NidoranF | `SpriteCB_PokeballReleaseMon` 的 `sDelay == 0` 那一格（src/pokeball.c:1052-1075） | `StartSpriteAnim(sprite, 1)` | `AnimateBallOpenParticlesForPokeball` → 同上 |

上一版把三处都写成「换图那一帧 **+1**」，理由是「粒子那台任务的第一趟在下一帧」。那条
规则只对**任务**成立（`AnimateBallOpenParticles` 建的粒子任务、`Task_PlayCryWhenReleasedFromBall`
建的叫声任务），`PlaySE` 本身是当场调的 —— 所以三处各**挪前 1 帧**：

* `FOE_BALL_OPEN + 1` → `FOE_BALL_OPEN`（battle.rs，敌对开球）
* `SEND_OUT_RELEASE + 1` → `SEND_OUT_RELEASE`（battle.rs，我方抛出/我方开球）
* `n.particles_release()` → `Nidoran::OPEN`（game.rs，开场那一记）

原作的帧内次序也支持这一点：`BattleMainCB2` 是 `AnimateSprites(); … RunTasks();`
（src/battle_main.c）—— sprite 的动画先走、任务后跑，所以 `AnimTask_ThrowBallSpecial_PlaySfx`
看到的 `animCmdIndex == 1` 就是**这一帧刚换上去的**那张图。

### 钉住的三条单测

* `foe_send_out_is_a_static_ball_that_pops_open`：t=17 那一帧的队列里**没有**
  `SE_BALL_OPEN`，t=18 那一帧有 —— 两边都钉。
* `the_player_send_out_rings_its_cues_on_the_pose_and_the_pop`（新）：从「Go! …!」压到送出
  时钟，逐帧收 `take_sfx_requests()`，断言
  `SE_BALL_THROW` 恰好一记、落在 `SEND_OUT_THROW_SE`、`pan == Some(0)`、来源仍是
  `PannedSe`；`SE_BALL_OPEN` 恰好一记、落在 `SEND_OUT_RELEASE`。并把
  `SEND_OUT_THROW_SE == TRAINER_BACK_THROW_ANIM[0].1`、以及「它前一帧还是第 0 号姿势、
  这一帧换成第 1 号」一起钉住 —— 常量与原作动画表**互相牵制**，改一边另一边就红。
* `the_nidoran_release_walks_the_roms_chain`：整段 72 帧里 `SE_BALL_OPEN` 只有一记，且
  落在 `Nidoran::OPEN`（=32，就是 `ball[32] == Some(1)` 那一帧）。

## 2. `USER_FRAME_TYPE`：从 `AtomicU8` 改成线程局部

上一次全量单测（1389 条）里 `option_frame_row_switches_the_user_window_art` 红了一次：
`a load redraws too`，读到 0、期望 9。重跑就绿 —— 是**跨测试的竞态**：

* `USER_FRAME_TYPE` 是进程级 `AtomicU8`，而**每个**构造 `FireRedGame` 的测试都会
  经 `load_save` 写一次（默认存档 `frame_type = 0`）；
* 那条测试的窗口并不小：`set_user_frame_type(0)` 之后要 `FireRedGame::new("Route1")`
  （整张地图 + 事件解析）再 `load_save`，期间任何一条并行测试写 0 就把断言打断。

改法与仓库里已有的先例一致（game.rs 的 `KEYS_HELD_RAW` / `NEW_AND_REPEATED_KEYS` …）：
ROM 只有一个 `gSaveBlock2Ptr`，而这个端口的**游戏循环是单线程**（唯一 spawn 的线程是
调试服务器的 socket 循环，`run_headless_debug` 在主线程上驱动游戏），所以它做成
`thread_local! { Cell<u8> }`，测试之间再不会互相踩。

## 3. 量到、但**没有落地**的一件事：送出中按键的次序

写第 1 节那条新测试时暴露出来的：我的新测试在「敌对那台球还在飞」的窗口里按着 A，
结果收到了**两记** `SE_BALL_OPEN`（t=16 那记是敌对侧的，它旁边还有 `pan +25` 的叫声）。
查下去是*顺序*问题：

* `BattlePhase::Intro` 的按键处理里，「送出中的按键一律忽略」那段检查（注释自己写着
  "A throw's frames belong to the ROM's battle script: presses are ignored until the
  timeline has run out"）排在**两句话的下面**；
* 于是"问候语翻页 → 敌对那句 → 送出中按 A"这条路上，第 3 步会先撞上「`sendout_t.is_none()
  && !sendout_pending`」那条分支，把 **"Go! CHARMANDER!"** 顶出来 —— 两台球的时钟并行
  跑（画面上两个球同时飞），整段送出只剩一半帧数。

原作的次序是硬的：`BattleIntroPrintOpponentSendsOut` → `BattleIntroOpponentSendsOutMonAnimation`
→ `BattleIntroPrintPlayerSendsOut` → `BattleIntroPlayerSendsOutMonAnimation`
（src/battle_main.c:2744-2805），每一步都卡在 `gBattleControllerExecFlags == 0` 上；而
玩家侧那台控制器在整段送出期间是 `BattleControllerDummy`
（`PlayerHandleIntroTrainerBallThrow` 结尾，src/battle_controller_player.c:2732）——
**按键根本进不去**。

### 试过、退回来了

把那道检查**提到两句话前面**（改动本身很小），全量单测从 1389 红 3 条（三条"一路按 A
打完整场"的 400 帧预算不够：送出现在是原作那样的两段、约 320+ 帧），预算提到 900 后
1390 全绿。但**电池的 oracle 阶段红**：

```
AssertionError: rust battle not on the menu: intro
```

根因不是这次改动本身，而是**端口的这两句话还是按键驱动的**：原作里
「RIVAL sent out SQUIRTLE!」飞完之后，"Go! CHARMANDER!" 由
`BattleIntroPrintPlayerSendsOut` **自己接上**（不看按键），而端口要靠一次 A。把检查提前
之后，oracle 驱动里那一记 "foe done → 'Go!'" 的 tap（它落在敌对送出尾巴的最后十几帧里）
被吞掉，端口就再也等不到那一句，两个送出场景停在 `intro`。

> 也就是说：这条次序要真正对齐，得先把这两句话改成**自己接上**，再把喂它们的驱动时钟
> 按原作的绝对帧重标一遍（`rust_enter_rival_battle` 的 130/160/tap 与 `clock = [-66]`
> 都是按现在这套按键时序量出来的）。那是下一片的工作，不塞进这一片。

## 4. 顺手量出来的：球与立绘**各自的相位**（M921 的输入）

`battle_throw` 场景还没登记（门槛要求 0 px，现在最差帧 406 px），但 `/tmp/m919/oracle/shots`
里有 ROM / 端口逐帧对齐的 39 帧（场景 f00..f38）。用**背景中值**（取尾部帧逐像素中值，
立绘已出屏、球是过客）做差，可以稳稳地取到两个运动体的位置 —— 这是 M919 笔记里说
「还没找到可靠量法」的那件事：

* **立绘的右边缘**（每列统计「与背景差值 > 40 的行数」，取 ≥4 行的最右列）：
  ROM 在 f00..f05 是 12/9/7/4/2/0，端口是 16/14/12/9/7/4 —— **恒定差 4~5 px**，
  且两边的**列剖面形状逐列相同**（端口 x6..19 的读数与 ROM x2..15 一模一样），
  也就是说**纯平移**：按 2.4 px/帧 ≈ **端口慢了 1.8 帧**（不是速度差）。
* **球的质心**（同一套背景差），`(rom − 端口)`：

| f | 0 | 4 | 8 | 12 | 16 | 20 | 24 | 28 | 32 | 36 | 38 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| dx | +0.6 | +1.9 | +0.4 | +1.9 | +1.7 | +1.7 | +2.2 | +2.8 | +4.4 | +5.5 | +5.6 |
| dy | −2.2 | +0.1 | +3.5 | +5.4 | +4.3 | +6.9 | +6.8 | +9.2 | +14.9 | +20.8 | +20.2 |

  dy 在 f04 附近穿过零、之后一路拉开：这说明**端口的球弧线比原作「长」**（同样的
  终端速度 ~4.5 px/帧，但落点时刻晚 4 帧左右），不是单纯相位差。对照 M913 那份
  `/tmp/m912` 的读数（飞行第 3~4 帧 ≈ (49,64)/(50,62)），本场景的 f00 其实相当于
  **飞行第 3.4 帧** —— 即端口的球在这个对齐里**晚起约 3.4 帧**。
* 顺手把端口的 `ball_throw_pos` 按同一批帧号算了一遍（离线重写一遍模型）：**模型与
  端口自己渲染出来的位置是吻合的**（f36：模型 y=78、渲染质心 81.1，差的那 3 px 是球
  原画自身的偏心）；所以上表的差**全部来自「原作 vs 端口」**，不是渲染 bug。把 ROM 的
  读数按「晚 3.4 帧」平移之后再比，尾段还剩 ~5 px（原作的弧线略平、下降略早），
  即**起点差 ~3.4 帧 + 弧线形状差 ~5 px** 两件事。

**但整条时钟并不是整体晚了**：`battle_sendout` 场景（同一批口令、t=110 那一帧，
mon 上色/盒子滑完/淡出未起）现在是 **0 px**，那里每 6 帧一步的淡出与 10 帧的材质化都在
变，整体晚 3 帧不可能不露。所以差的不是「起点」，而是**球自己的起点/弧线长度**和
**立绘自己的起点**这两件事，各自要按逐帧证据重推。

下一步（M921）不再用「色块计数峰值」这类间接特征，而是**把整段送出（t0→160）做成
逐帧场景**：ROM 侧一路 `shot` 下来（现成机制，`battle_throw` 就是这么抓的），端口侧
同帧存图，于是球、立绘、burst、盒子、淡出**同时**落在可比的读数上，一次性把两处相位
连同弧线形状一起收掉；收干净了再谈登记。

> 同一个窗口里还量到第三件事（留给后面某一片）：**释放出来的那只叫声晚 5 帧**。
> `Task_PlayCryWhenReleasedFromBall`（src/pokeball.c，被 `SpriteCB_ReleaseMonFromBall`
> 建出来）先跑 `case 0`：`data[8] < 3` 时每帧 +1（三帧），第 4 帧才把 state 推到
> `wantedCry + 1`，再下一帧才 `PlayCry_ByMode` —— 也就是建任务那一帧之后**第 5 帧**
> 才出声；端口现在把 `queue_cry` 直接压在释放那一帧上（battle.rs 的
> `FOE_BALL_OPEN`/`SEND_OUT_BOX_IN` 两处）。叫声是音频侧的事，等有音频差分再动它。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1390 passed / 0 failed / 10 ignored**（基线 1389 → +1 条新测试） |
| `cargo build -p firered-app --release` | 通过（只余既有 warning） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok` / `calibration_ok` 均 true，`needs_review` 空（非零仍是老几张：battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2） |
| playthrough | **13/13 里程碑**，592 战 / 5 白屏，1166.7s（与 M919 基线同形） |
| 电池 21 阶段 | **全部 PASS**，41 分 36 秒（证据 `/tmp/m920/battery/`） |

> 中途试过把「送出中按键一律忽略」那道检查提到两句话前面（§3）：全量单测能修绿，但
> oracle 的 `battle_sendout`/`battle_throw` 驱动会停在 `intro`（`AssertionError: rust
> battle not on the menu: intro`），所以那一项**整片回退**，只留这一段记录与下一步的打算。
