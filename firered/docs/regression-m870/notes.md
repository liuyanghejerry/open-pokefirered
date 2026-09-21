# M870 — 兜底表里覆盖帧最多的三条模板按原作落地，JUMP KICK 上 oracle 门控 0 px

日期：2026-09-22。范围：

* `crates/firered-app/src/move_anim.rs`（本轮唯一改的 Rust 文件）：两条新机
  `SpriteMachine::Endure` / `SpriteMachine::SlideMonBack`、三个 dispatch 分支、
  两处 `anchor_override`、`offset()`/`init_offsets()` 的新映射、三条单测；
* `scripts/visual_oracle.py`：新场景 `battle_move_anim_jumpkick`（`SCENES` 46 → 47）；
* `scripts/battery.sh` + `docs/TEST_REGRESSION.md`（场景数同步 47）；
* `docs/regression-m582/lifetime_audit.json`（用当前二进制重新生成）；
* `docs/regression-m870/`（证据：探针 dump、oracle 报文、三张图、旧审计表）。

## 1. 三条模板各自落在哪

| 模板（审计里的覆盖帧）| 原作回调 | 端口落点 | 复用了哪些机器 |
|---|---|---|---|
| `gJumpKickSpriteTemplate`（44 帧 / 2 spawns）| `AnimJumpKick`（src/battle_anim_fight.c:428-436）→ `AnimSlideHandOrFootToTarget`（:416-426）→ `AnimTravelDiagonally`（src/battle_anim_mons.c:1482-1510）| `move_anim.rs:2701` 分支 + `:2558` 的 `anchor_override` | `LinearFlight::new(speed, start, dest).spawned(init)`（`StartAnimLinearTranslation`）、`initial_x_offset`（`SetAnimSpriteInitialXOffset`）、`pic_offset_y_side`（`BATTLER_COORD_Y_PIC_OFFSET`）、`linear_delta` |
| `gEndureEnergySpriteTemplate`（40 帧 / 30 spawns）| `AnimEndureEnergy`（src/battle_anim_effects_1.c:4812-4825）+ `AnimEndureEnergy_Step`（:4827-4840），动画表 `sEndureEnergyAnimCmds`（:1652-1659）| 新机 `SpriteMachine::Endure`（枚举 `:977`、step `:1056`、`offset()` `:1971`、`init_offsets()` `:1212`）+ 分支 `:2733` + `anchor_override` `:2551` | 动画表时长从 `MoveAnimGfx` 现读（4+12+4+4）、`AnimSprite.offset()` 通道、`coord_y()`/`pic_offset_y_side()` 的坐标系换算 |
| `gSlideMonToOffsetAndBackSpriteTemplate`（32 帧 / 4 spawns）| `SlideMonToOffsetAndBack`（src/battle_anim_mon_movement.c:529-556）+ `_End`（:558-566），走 `InitSpriteDataForLinearTranslation`（src/battle_anim_mons.c:977-987）与 `TranslateSpriteLinearByIdFixedPoint`（:635-648）| 新机 `SpriteMachine::SlideMonBack`（枚举 `:993`、step `:1072`）+ 分支 `:2766` | battler 锚点的 `x2/y2` 通道（`Lunge` 那条；渲染读 `ma.mon_sprite_offsets()`），`SpriteKind::MonMove` + `battle.rs` 的 `GFX_LESS`（这条早就在里面，不会画占位 mote）|

**Endure 的 30 个 spawns 逐个对清**：`gEndureEnergySpriteTemplate` 在 decomp 里出现在
三个脚本 —— `Move_ENDURE`（data/battle_anim_scripts.s:3267/3271/3273）、
`Move_FOCUS_ENERGY`（:7502/7506/7508）、`General_FocusPunchSetUp`（:10861/10865/10867），
每处 `call EndureEffect` 里 5 个 `createsprite`，共 **45 个 spawn 点**（旧审计表那行的
`spawns: 30 / 涉及招数 2` 是它在自己跑过的招里的记账，不是全集）。端口的分支按
**模板名**匹配，所以 decomp 里这 45 个点无一例外都走新机；参数逐个核过：`args[0]` 选边
（5 个点全是 0）、`args[1]/args[2]` 是 `BATTLER_COORD_X/Y + 偏移`（-24/26、14/28、
-5/10、28/26、-12/0）、`args[3]` 是上升周期（2/1/2/3/1）—— 全部是分支里真的读了的量。
刷新后的审计表里这个名字已经**不在**兜底表上（= 没有任何一次运行再把它当兜底生成）。

三条新机都不再置 `last_sprite_default`，所以审计的 spawn 记录里它们不再是兜底项。

## 2. 真机对着读过的地方

### 2.1 JUMP KICK：探针 dump 与端口逐帧同值

探针 `M857_MOVE=26 M857_PP=25 M857_TAG=10143`（ANIM_SPRITES_START + 143），
原始 dump 见 `docs/regression-m870/rom_jumpkick_probe.tsv`：

* 动画脚本的第一个 `anim=1` 帧是 dump index **119** —— 与 WATER GUN 同一个数
  （两个名字都是九个字母，"JUMP KICK" / "WATER GUN"）；场景常数就得用 119；
* 手/脚精灵在脚本第 **12** 帧出现，`x=144 y=68`，`x2/y2` 十次回调走
  `(3,-1) (6,-3) (9,-4) (12,-6) (15,-7) (19,-9) (22,-11) (25,-12) (28,-14) (31,-15)`，
  第 11 个 dump 帧（= 存回调的 swap 帧）停在 `(31,-15)`，下一帧销毁（脚本第 23 帧）；
* `d1/d2 = 818/409` 正是 `(|32| << 8) / 10` 与 `(|16| << 8) / 10`，端口 `linear_delta`
  同值；
* **`x=144 = 目标 X_2(176) − 32`、`y=68 = 目标 Y_PIC_OFFSET(52) + 16`** —— 也就是
  `args[0]=-16` / `args[1]=8` 各落了**两次**。这是逐行读出来的 ROM 怪癖：
  `AnimTravelDiagonally` 在末尾又无条件调了一次 `InitSpritePosToAnimTarget(sprite, r4)`
  （battle_anim_mons.c:1506），`respectMonPicOffsets=TRUE` 时它不重设 x/y，
  只把 `SetAnimSpriteInitialXOffset(args[0])` 和 `y += args[1]` 再叠一遍。
  真机的 x/y 直接证实了这一点（不叠的话应该是 160/60）。

### 2.2 JUMP KICK 的尾巴：impact splat 与 SE 排空

同一套 dump 换成 `M857_TAG=10135`（ANIM_TAG_IMPACT，见
`docs/regression-m870/rom_jumpkick_impact_probe.tsv`）：hit splat 在 dump index
**143..152**（脚本帧 24..33，10 帧），143 = 手/脚消失的下一帧。

真机 `gAnimScriptActive` 这一招跨 **50 帧**（dump 119..168），其中**可见部分**就是
手/脚 12..22 + splat 24..33 两段。端口的手/脚那段逐帧同相位（§2.1 的 x2/y2 序列与
§5 那条单测同值）。splat 则按模型读出来差两处：端口是 `Fixed { total: 8 }`（只画
8 帧，真机 10 帧），且端口在脚本那一帧就画（`battle.rs` 的渲染在 tick 之后），而真机
的 OAM 在脚本回调之前建（创建后下一帧才显形）——这两处都**没有逐帧对过**，是既有的
通用模型（~100 招共用），不是本轮三条里的东西。
尾巴 ~34..50 不是画面，是 `Cmd_waitforvisualfinish` 会等 `IsSEPlaying()`
（src/battle_anim.c:483-499，最多 90 帧）：`SE_M_COMET_PUNCH` 还在响。这条
**没有建模**（`move_anim.rs:23` 记着），所以 §4 里 JUMP KICK 的模型总帧数从 50 掉到
36 —— 旧的 50 是"把兜底生命期凑长"凑出来的巧合，不是保真。

### 2.3 Endure / Skull Bash 的数字（本轮没有真机 dump，全是逐行读出来的）

* Endure 的存活：动画表 24 帧 + `ANIMCMD_END` 那一拍 → `animEnded` 在脚本第 24 帧末
  置起，回调在**第 25 拍**才看到它 → 端口用 `sum(dur) + 1 = 25` 抽 `anim_left`，
  与端口里同类"动画表定寿"模板的既有口径（"+1 for the end-observing step"）一致；
  上升是 `++data[0] > args[3]` 时归零并把基准降一像素，再 `sprite->y -= data[0]`
  → 每三拍升 4 px（period=2 时）。
* Skull Bash 的滑行：`InitSpriteDataForLinearTranslation` 是**有符号 s16** 那一味
  （`s16 x = (dest - start) << 8; data[1] = x / data[0]`，没有 `InitAnimLinearTranslation`
  的低位方向标志），随后调用方把累加器重播种成 `x2 << 8` / `y2 << 8`；`(args[1] << 8) /
  args[4]` 一拍，`>> 8` 取回像素。脚本第一腿 `-24/10` 拍（累加器走到 -6140，`>> 8` 落
  **-24**，`args[5]=0` 不复位 → 偏移留着）；第二腿从**像素** -24 重播种（-6144）+
  614/拍 → 落到 -4，`>> 8` 是 **-1**，正是 `args[5]=1` 的
  `SlideMonToOffsetAndBack_End` 把它按回 0 —— 这一步不是装饰，是第二腿差的那一像素。

## 3. oracle 新场景 `battle_move_anim_jumpkick`

常数（`scripts/visual_oracle.py`）：`PRESS_OFFSET = 119`、`FRAME = 17`、
`LABEL = Move_JUMP_KICK`、`MOVES = ["JUMP_KICK", "GROWL"]`（ROM 侧 fixture
`set_move 0 26 25`），抓的是手/脚飞到一半那一帧。

迭代只有一步：第一版按 tsv 的**文件行号**写成 121（比 dump index 大 2），
`1.2031% (462px) bbox=[150, 43, 182, 71]` —— bbox 正好是精灵自己 32x28 那格
（比 ROM 晚 2 帧 = 多飞 2 px）；改成 dump index **119** 后 0 px：

```
$ python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_jumpkick --out /tmp/m870/oracle2
[compare] bedroom: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_jumpkick: 0.0% (0px) offset=[0, 0] bbox=None -> pass
EXIT=0
```

三张图在 `docs/regression-m870/frames/`（rom_ / ours_ / cmp_）。`SCENES` 现在 47 个，
`scripts/battery.sh` 与 `docs/TEST_REGRESSION.md` 的"46 场景"同步改成 47。

## 4. 审计表前后对比

关键事实：`scripts/blocking_dependencies.py` 只读
`docs/regression-m582/lifetime_audit.json`（:113），所以"三条离开兜底表"必须**重新
生成**那个文件。生成方式：

```
$ ./target/release/firered-app --move-anim-lifetime-audit /tmp/m870/lifetime_audit.json
wrote lifetime audit: 356 moves, 373 fallback names, 16 model-dominated (>0.5)
$ cp /tmp/m870/lifetime_audit.json docs/regression-m582/lifetime_audit.json
$ python3 scripts/blocking_dependencies.py --out /tmp/m870-deps.md
```

（旧表 / 新表 / 生成出的依赖表都留了副本：`docs/regression-m870/lifetime_audit_before.json`、
`docs/regression-m870/blocking_dependencies.md`；审计那段口径行里的
`fallback_names: 380 → 373`、`model_dominated_gt50: 17 → 16`。）

同一张表在两份依赖报告里的位置（`blocking_dependencies_before.md` → `blocking_dependencies.md`）：

```
| 模板 | 覆盖帧 | 类型 | spawns | 涉及招数 |          ← 刷新前（第 57/59/60 行）
| `gJumpKickSpriteTemplate` | 44 | sprite | 2 | 2 |
| `gEndureEnergySpriteTemplate` | 40 | sprite | 30 | 2 |
| `gSlideMonToOffsetAndBackSpriteTemplate` | 32 | sprite | 4 | 1 |

（刷新后：三个名字在动画层表里都查不到 —— 覆盖帧归零。）
```

| 模板 | 覆盖帧（前）| 覆盖帧（后）|
|---|---:|---:|
| `gJumpKickSpriteTemplate` | 44 | 表里已无（= 0）|
| `gEndureEnergySpriteTemplate` | 40 | 表里已无（= 0）|
| `gSlideMonToOffsetAndBackSpriteTemplate` | 32 | 表里已无（= 0）|

离开表的一共 7 个名字，其中 4 个**不是**本轮的：`gLinearStingerSpriteTemplate`
（M857 移植）、`gWaterGunDropletSpriteTemplate` / `gWaterGunProjectileSpriteTemplate`
（M857/M866）、`gRoarNoiseLineSpriteTemplate` —— 这几个是提交里那份审计表一直没随
移植刷新，本次一并刷掉了。

逐招模型时长（`moves[].frames`，前 → 后）：

| 招 | 前 | 后 | 说明 |
|---|---:|---:|---|
| `JUMP_KICK` | 50 | 36 | 手/脚生命期按真机（11 帧）；share 0.4 → 0.0 |
| `HI_JUMP_KICK` | 97 | 83 | 同上（这条也 spawn 手/脚）；share 0.247 → 0.0 |
| `SKULL_BASH` | 103 | 115 | 四条滑行都换成 12 拍（10 拍滑 + swap + end）；share 0.311 → 0.0 |
| `ENDURE` | 121 | 121 | 总时长由 delay 决定；share 0.165 → 0.0 |
| `POISON_STING` | 105 | 101 | 旧表的陈旧项（M857）|
| `SPIKE_CANNON` | 59 | 55 | 同上 |
| `WATER_GUN` | 81 | 117 | 同上（M866 的 affine runner）|

JUMP KICK 的 50 → 36 在 §2.2 解释过：真机那 50 帧里有 14 帧是 SE 排空，端口不等 SE。

## 5. 补的三条单测

| 单测（`move_anim.rs`）| 钉住的 |
|---|---|
| `jump_kicks_hand_and_foot_flies_onto_the_target`（:4507）| `sp.x/y = (-32, 16)`（args 落两次）、`variant=1`、`anchor_override = ANIM_TARGET`、`x2/y2` 十拍序列与 dump **逐值相同**、第 12 拍销毁、`spawn_end_frame == 12` |
| `endure_sparks_rise_for_their_anim_table`（:4546）| init `(-24, 18)`（`BATTLER_COORD_Y` → 画面原点的换算）、`(0,0)` 起步、24 拍的上升序列（每 3 拍 -4）、第 25 拍照旧存活、第 26 拍才走（= END 那一拍）、`spawn_end_frame == 26` |
| `skull_bashes_setup_slides_the_attacker_and_back`（:4584）| 脚本两腿（-24 不复位 / +24 复位）的整条 `mon_sprite_offsets().x2` 轨迹（含 swap 帧）、第二腿落在 -1、end 拍按回 0；另一条 `100 / 7` 的腿落 99 再被按回 0，`spawn_end_frame == 10` |

## 6. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1318 passed / 0 failed / 10 ignored**（基线 1315 + 新增 3）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过（只有既有 warning）|
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_jumpkick` | **exit 0**（两张都 0 px）|
| `python3 scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh`（全量）| **全绿**（25 分 40 秒，`PASS: 全部阶段通过`）|

全量电池（`bash scripts/battery.sh --out /tmp/m870-battery2 --rom-sav /private/tmp/m851b/rom.sav`，
全文见 `docs/regression-m870/battery.log`）：

```
阶段              结果      耗时  说明
app_tests          PASS      50s  firered-app 单测（0 failed 是硬要求）
data_tests         PASS       2s  firered-data 单测（0 failed 是硬要求）
web_check          PASS       1s  firered-web 编译检查
content            PASS      41s  内容回归（37/37）
oracle             PASS     270s  视觉 oracle：全 47 场景，严格模式
playthrough        PASS     678s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      69s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      41s  主菜单对照（no_save 报表层不门控）
field_move         PASS     310s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      22s  进化过场逐帧对照（M864 全场景）
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     1s  阻塞依赖报表（只产出，不当闸门）

总时长 25 分 40 秒
PASS: 全部阶段通过（证据在 /tmp/m870-battery2/）
```

`level_up` 这一格第一次跑是 FAIL，不是本轮改动引起的：那个阶段读的是固定路径的
savestate `/tmp/vo-082/states/battle_oaks_lab_rival.ss1`，本轮环境里那个目录是**空的**
（mtime 是当天 00:00），于是 ROM 侧抓帧一张没出、脚本在
`Image.open(rom_27000-ish)` 上 `FileNotFoundError`。把本轮 oracle 自己刚驱动出来的
同名 savestate（`/tmp/m870-battery/oracle/states/battle_oaks_lab_rival.ss1`，同一条
驱动链）拷回去后，单跑 `--only level_up` 立刻 PASS，第二次全量也全绿。

## 7. 还欠的 / 不确定

* **impact splat 的生命期**：真机这条招里是脚本帧 24..33（10 帧，见 §2.2），端口是
  `Fixed { total: 8 }`（8 帧，而且是创建同帧就画）。这是既有的通用模型（~100 招共用），
  本轮没动；要修得照 §2.2 的探针口径先量几条招。
* **`waitforvisualfinish` 不等 SE**（`move_anim.rs:23` 的已知缺口）：所以任何带长尾 SE
  的招，端口的模型总帧数都会比真机 `gAnimScriptActive` 短（JUMP KICK 短 14 帧）。
  补齐它得给每条 SE 接时长（`assets/sfx` 里有 samples 数），会动到所有招的总帧数与
  一部分钉住帧数的单测 —— 单独一轮做。
* Endure 的 `init` 用了 `coord_y() - pic_offset_y_side()` 把 `BATTLER_COORD_Y` 换到
  端口精灵的图偏原点，**没有上 oracle**（ENDURE 的两条精灵只是上升、没有别的运动，
  抓帧收益低）；Skull Bash 的滑行数字也是代码推导，没有真机 dump 对照（tag 0 的
  dummy 精灵在探针里按 tag 取不到，要读的是 mon 精灵的 x2/y2，得给探针加一个"按
  `data[5]` 反查 mon 精灵"的口径）。
* `SkullBashAttack` 那一半（`AnimTask_SkullBashPosition` + `gFlashingHitSplatSpriteTemplate`）
  本轮没碰，仍按既有模型跑。
