# M872 — 命中火花按原作建模；`/tmp/vo-states` 加版本指纹

日期：2026-09-22。范围：`crates/firered-app/src/move_anim.rs`（命中火花）、
`scripts/frlg.py`（`ensure_mgba` 的失效判断）、`scripts/visual_oracle.py`
（savestate 缓存指纹）、`docs/regression-m582/lifetime_audit.json`（模型变了，
跟着刷新）、`docs/regression-m872/`（证据）。

起点是 M870 的 notes §6：impact splat 真机"脚本帧 24..33（10 帧）"，
端口是 `Fixed { total: 8 }`（8 帧）——约一百个招式共用的通用模型。

## 1. 火花模型怎么改的

原作（src/battle_anim_normal.c）：

* 模板 `gBasicHitSplatSpriteTemplate`（:168-177）：`tileTag = ANIM_TAG_IMPACT`、
  `oam = gOamData_AffineNormal_ObjBlend_32x32`、`affineAnims = sAffineAnims_HitSplat`
  （**4 个变体**，:137-163）、`callback = AnimHitSplatBasic`；
* `AnimHitSplatBasic`（:911-919）：

      StartSpriteAffineAnim(sprite, gBattleAnimArgs[3]);      // 变体 = arg3
      if (gBattleAnimArgs[2] == 0) InitSpritePosToAnimAttacker(sprite, TRUE);
      else                         InitSpritePosToAnimTarget(sprite, TRUE);
      sprite->callback = RunStoredCallbackWhenAffineAnimEnds; // 寿命 = 仿射动画
      StoreSpriteCallbackInData6(sprite, DestroyAnimSprite);

端口改动（都在 `move_anim.rs`）：

| 项 | 落点 |
|---|---|
| 变体 | `cmd_createsprite`：命中火花那一族（`gBasicHitSplatSpriteTemplate` / `gWaterHitSplatSpriteTemplate` / `gHandleInvertHitSplatSpriteTemplate`）按 `args[3]` 取 `variants[n]`（越界夹住），用 `AffineAnim::new_variant(ops, n)` 建，**并在创建当帧 tick 一次** —— 因为 `StartSpriteAffineAnim` 是 init 回调自己调的，而 `CreateSpriteAndAnimate` 紧接着跑的那次 `AnimateSprite` 才是 `BeginAffineAnim`（ROM 的仿射动画从**创建帧**开始） |
| 锚点 | `anchor_override` 早就有（`args[2] == 0` → 攻击方，否则目标）；本轮补上**初始偏移**：`init = (SetAnimSpriteInitialXOffset(args[0]), args[1])`（`InitSpritePosToAnim*(sprite, TRUE)` 的 x/y），`gHandleInvertHitSplatSpriteTemplate` 按 :937-941 对敌方攻击方取反 `args[1]` |
| 寿命 | 新机 `SpriteMachine::SplatAffine { swapped, init }`：`RunStoredCallbackWhenAffineAnimEnds`（battle_anim_mons.c:701-705）—— 到 `affineAnimEnded` 那一拍只**装**存好的 `DestroyAnimSprite`，下一拍才销毁。`SpriteMachine::step` 多收一个 `affine_ended`（`tick_tasks` 在跑回调前读 sprite 自己的仿射状态 ✓ 顺序与 ROM 的 `AnimateSprites`（回调 → `AnimateSprite`）一致）|

变体表（`sAffineAnims_HitSplat`）与寿命：0 号是一帧 `FRAME(0,0,0,8)`（**1.0 倍、8 帧**），
1/2/3 号先来一帧 `FRAME(216,216,0,0)` / `(176,…)` / `(128,…)`（**dur 0 = 直接置**缩放
0.84 / 0.69 / 0.5）再来同样的 8 帧保持 —— 多出来的那条命令就是**多一帧寿命**：
0 号 10 帧、1/2/3 号 11 帧（从创建帧算起）。三项都有单测钉住。

## 2. 真机口径怎么对的

### 2.1 dump 与探针

`docs/regression-m870/rom_jumpkick_impact_probe.tsv` 是 JUMP KICK 那一下的逐帧
dump；本轮为看**像素**又跑了一次带截图的探针（`M857_MOVE=26 M857_TAG=10135
M857_SHOT=/tmp/m872/rom`，探针脚本没改，用法照 M870 的）：

* 精灵在 dump 的 **143..152** 号（= 端口的帧 24..33）在册，`x=176 y=52`
  （= 目标 X_2 / Y_PIC_OFFSET，`args[0]=args[1]=0`）；
* 逐帧 PNG 里，星星的**外接框只有 28x27**（一次性样张 `f148`），小于 32x32 的
  原图 —— 与 `args[3]=1` 的 0.84 倍缩放一致（0 号变体是 1.0，会画满 32x32）；
* 真正决定寿命的是脚本自己：`Move_JUMP_KICK` 里那句是
  `createsprite gBasicHitSplatSpriteTemplate, ANIM_ATTACKER, 1, 0, 0, ANIM_TARGET, 1`
  → `args[3]=1` → 1 号变体。

### 2.2 逐帧门控（把场景的抓帧临时挪到火花上）

`MOVE_ANIM5_FRAME` 临时改成火花窗口里的帧，跑
`visual_oracle.py --scenes bedroom,battle_move_anim_jumpkick`：

| 抓帧 | 结果 | 说明 |
|---|---|---|
| 23 | **924 px**（bbox = 火花那格）| 端口这一帧画了、真机没画（见 §2.3）|
| 28 | **0 px** | 变体（0.84 倍）+ 位置（目标锚点）全对 |
| 33 | **0 px** | 真机最后一个在册帧，端口也在 |
| 34 / 35 | **0 px** | 两边都没有了 |

也就是说真机画火花的窗口是 **24..33**（10 帧），端口的窗口是 **23..33**（11 帧）：
**除创建那一帧外逐帧 0 px**。

### 2.3 那 23 帧的差：端口"早一帧创建"（既有性质，不是本轮引入）

端口的解释器是「帧首跑 sprite/task 回调，再跑脚本命令」，ROM 是「脚本回调先跑、
`AnimateSprites` 后跑」的同一帧里：JUMP KICK 的手/脚在**第 23 帧**被销毁，于是
端口在**同一帧**的脚本里就让 `waitforvisualfinish` 过、把火花 `createsprite` 出来
（当帧就画）；ROM 的脚本要看下一帧才醒，火花在**第 24 帧**才诞生。这条差对
"紧跟 `waitforvisualfinish` 的 createsprite"那一类都成立（M857 起的场景常数就是
按端口的这套时序校准的），本轮**不动**它 —— 动它等于把所有场景的 0 px 重新校一遍。

所以：火花的**模型**（变体 / 锚点 / 寿命 / 收尾两拍）是照原作的，**它的窗口与
真机逐帧对齐的部分是 24..33**；差的那一帧属于解释器的帧内顺序，已记进 §5。

## 3. 三个招式场景仍然 0 px

```
$ python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_watergun --output /tmp/m872/oracle_accept
[compare] bedroom: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_sting: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_jumpkick: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_watergun: 0.0% (0px) offset=[0, 0] bbox=None -> pass
EXIT=0
```

三个招式场景抓的分别是帧 19 / 17 / 44，都在各自火花**之前**（JUMP KICK 的火花在
23 起、POISON STING 的在它那一击之后、WATER GUN 的抓帧早于水滴落地），所以
**不需要挪抓帧**；`MOVE_ANIM5_FRAME` 已还原成 17（`visual_oracle.py:208`）。

## 4. 单测

| 单测（`move_anim.rs`）| 钉住的 |
|---|---|
| `hit_splat_lives_for_its_affine_animation`（`move_anim.rs:3837`）| 四个变体各自的**缩放**（0x100 / 216 / 176 / 128，创建帧就置好、之后不变）与**寿命**（0 号 10 帧、1/2/3 号 11 帧），以及 `spawn_end_frame`（11/12 拍）|
| `hit_splat_anchor_offsets_and_invert`（:3875）| `args[2]` 选锚点、`args[0]` 过 `SetAnimSpriteInitialXOffset`、`args[1]` 叠上去；`gHandleInvert…` 在敌方攻击方时取反 `args[1]`、玩家攻击时不取反 |
| `waitforvisualfinish_polls_until_tasks_clear`（:3906，改）| 旧断言是"8 帧寿命、SE 落在第 9 帧"，现在按 0 号变体改成 10 帧寿命、第 11 帧 |

## 5. `/tmp/vo-states` 的版本指纹（乙）

`visual_oracle.py` 新增 `rom_states_fingerprint()` 与 `ROM_STATES_STAMP`
（`/tmp/vo-states/.fingerprint`），照 `scripts/.debug-binary-sha` 的做法：

* 指纹参与项：**驱动代码**（`visual_oracle.py` 本身的字节 —— `rom_setup_states`
  与它调用的每一段都在里面）、**`tools/mgba/visual.lua`**（真机侧执行脚本那一半）、
  **ROM 与它旁边的 `.sav`** 的 size + mtime；
* `build_rom_states()` 跑完写指纹；`ensure_rom_state()` 先比指纹，对不上就
  **重造**并打一行 `[states] … 的指纹对不上（驱动或 ROM 变过），重造这套 savestate…`；
* 各脚本 `--state` 指的是调用方自己的文件（比如手头的 `/tmp/vo-082/…`），那份不归
  指纹管（用它的日志里也不会装作是缓存）。

验收（两条都实测；下面是把两次调用缩成一行看的，实际是 `python3 -c` 里调
`ensure_rom_state('battle_oaks_lab_rival.ss1')`）：

```
$ echo garbage > /tmp/vo-states/.fingerprint     # 把指纹写坏
[states] /tmp/vo-states/states 的指纹对不上（驱动或 ROM 变过），重造这套 savestate…
[setup] driving the ROM new-game intro + the Oak-lab chain (one-time, ~30s)...
-> /tmp/vo-states/states/battle_oaks_lab_rival.ss1  (29s)
stamp now: 6c3a541b9663496e   matches: True
$ # 再要一次（指纹已对上）
hit the cache: /tmp/vo-states/states/battle_oaks_lab_rival.ss1  (0.00s, 没有重造)
```

`ensure_mgba()` 的失效判断也从"只看 `headless.c`"扩到
**`headless.c` + 全部 `tools/mgba/*.lua`**（`MGBA_LUA`）：Lua 侧不编进二进制，但它
和二进制是同一套 harness，动过就该重编（多编一次两秒，少编一次就是拿旧 harness
读新脚本）。验收：

```
$ printf '\n-- M872 staleness test\n' >> tools/mgba/visual.lua
$ python3 -c "from frlg import ensure_mgba; ensure_mgba()"
[ensure_mgba] /tmp/mgba-headless 比驱动源码旧，重编：clang … headless.c -o … -lmgba
$ # visual.lua 已还原，之后 touch 了一下二进制免得每次跑都重编
```

## 6. 审计表跟着刷新

火花模型从 `Fixed { total: 8 }` 变成仿射表定寿，逐招时长会变：

```
$ ./target/release/firered-app --move-anim-lifetime-audit /tmp/m872/lifetime_after.json
wrote lifetime audit: 356 moves, 372 fallback names, 16 model-dominated (>0.5)
$ cp /tmp/m872/lifetime_after.json docs/regression-m582/lifetime_audit.json
```

* 兜底表 373 → **372**：少掉的是 `gHandleInvertHitSplatSpriteTemplate`
  （覆盖帧 2 / 1 招 / 5 个 spawn）—— 基础与水火花模板本来就不在兜底表里
  （它们早就是 `Fixed` 的"已移植"项，本轮换成真模型）；
* **19 招**的模型时长变了（+1..+3 帧，火花的寿命 8 → 10/11 帧）：
  AEROBLAST 209→211、BODY_SLAM 96→98、POISON_STING 101→103、TAKE_DOWN 89→91、
  TWINEEDLE 40→43、WING_ATTACK 72→75、VITAL_THROW 108→111、STEEL_WING 168→171、
  ICICLE_SPEAR / PIN_MISSILE 71→74、ROCK_SMASH 37→39、TWISTER 93→96、
  WATERFALL/CLAMP/VICE_GRIP/BONE_RUSH/MEGAHORN 等（完整 diff 见
  `docs/regression-m872/`）。

## 7. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1320 passed / 0 failed / 10 ignored**（1318 + 本轮两条新单测）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_watergun` | **exit 0**（四张都 0 px，§3）|
| 同上，把 `MOVE_ANIM5_FRAME` 临时改成 23/28/33/34/35 | 23 红（§2.3 的既有差），**28/33/34/35 全 0 px** |
| `python3 scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh`（全量）| **全绿**，27 分 20 秒（`docs/regression-m872/battery.log`）|

全量电池汇总（21 个阶段，含 47 场景 oracle、13/13 通关）：

```
阶段              结果      耗时  说明
app_tests          PASS      48s  firered-app 单测（0 failed 是硬要求）
data_tests         PASS       2s  firered-data 单测（0 failed 是硬要求）
web_check          PASS       4s  firered-web 编译检查
content            PASS      47s  内容回归（37/37）
oracle             PASS     268s  视觉 oracle：全 47 场景，严格模式
playthrough        PASS     800s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      68s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      40s  主菜单对照（no_save 报表层不门控）
field_move         PASS     287s  野外招式对照
level_up           PASS       9s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      21s  进化过场逐帧对照（M864 全场景）
coverage           PASS       2s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       6s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       1s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 27 分 20 秒
PASS: 全部阶段通过（证据在 /tmp/m872/battery/）
```

（`move_anim` 那层自检是 Rust↔Python 双实现：两边读同一份 `assets/move_anims.json`
的模型，火花寿命一起变，所以仍然 PASS ✓。）

## 8. 还欠的 / 不确定

* **创建帧早一帧**（§2.3）：端口在"`waitforvisualfinish` 被某个精灵的死亡满足"的
  那一帧就把后续 `createsprite` 跑出来（真机要等下一帧）。所有场景常数都是按端口的
  这套时序校准的，所以本轮不动；要动就是一次全场景重校（记在这里，免得下轮又当成
  "火花算错了"）。
* **命中火花那一族的其余模板**没做：`gRandomPosHitSplatSpriteTemplate`
  （`AnimHitSplatRandom`：`args[1] == -1` 时随机选变体、再随机 ±24/±12 的偏移）、
  `gMonEdgeHitSplatSpriteTemplate`（`AnimHitSplatOnMonEdge`）、
  `gPersistHitSplatSpriteTemplate`（多一个 `args[4]` 的逗留时长，
  `DestroyAnimSpriteAfterTimer`）、`gCrossImpactSpriteTemplate`
  （`AnimCrossImpact`）。`gFlashingHitSplatSpriteTemplate` 已有自己的模型
  （`Fixed { total: 13 }`）。它们仍在兜底表上。
* **没有常驻场景盖住火花**：本轮的逐帧证据是把 `MOVE_ANIM5_FRAME` 临时改成
  23/28/33/34/35 跑出来的（§2.2），不是常驻门控。要常驻就得加一个只抓火花窗口的
  场景（SCENES 47 → 48，电池与 `docs/TEST_REGRESSION.md` 的场景数要一起动），
  而且 23 那一帧会红（§2.3）——留给下轮决定抓哪一帧。
* 变体的**渲染**（0.84/0.69/0.5 的矩阵采样）只被 28 那一帧的 0 px 间接验证；
  另外三个变体没有真机帧对照（只钉了缩放值本身）。
* `AnimHitSplatBasic` 的 `InitSpritePosToAnimAttacker/Target(sprite, TRUE)` 在本轮
  之前端口用的是**裸 argv**，现在换成 `SetAnimSpriteInitialXOffset` —— 当攻击方站在
  目标右边（镜像侧）且 `args[0] != 0` 时行为会变；本轮的四个场景没有这种帧，
  影响面记在这里。
