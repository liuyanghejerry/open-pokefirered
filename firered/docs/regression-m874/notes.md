# M874 — 三种粉末粒子与 String Wrap 按原作建模

日期：2026-09-22。范围：`crates/firered-app/src/move_anim.rs`、
`crates/firered-app/src/battle.rs`（`sprite->invisible` 的渲染跳过）、
`scripts/gen_move_anim_sprites.py` + `assets/move_anim_sprites.json`（**按 tag 取色**，
见 §4）、`docs/regression-m582/lifetime_audit.json`（刷新）、
`docs/regression-m874/`（证据）。

起点是 M873 的 §7：`blocking_dependencies` 剩的 24 帧那一档里，三个粉末
（Sleep/Stun/Poison Powder）**共用** `AnimMovePowderParticle`，String Shot 的
`gStringWrapSpriteTemplate` 是单独一条。

## 1. 两条回调怎么落的

### 粉末：`AnimMovePowderParticle` / `_Step`（battle_anim_effects_1.c:2227-2261）

三条模板（`gSleepPowderParticleSpriteTemplate` :168-177、`gStunSporeParticleSpriteTemplate`
:179-188、`gPoisonPowderParticleSpriteTemplate` :190-199）共用这一个回调，
OAM 都是 `8x16`、anim 表都是 `sPowderParticlesAnimCmds`（8 帧各 5 帧时长、`ANIMCMD_JUMP(0)`
循环）。端口落成一条新机 `SpriteMachine::PowderParticle`：

* 位置：init 只把 `args[0]/args[1]` 加到 `Cmd_createsprite` 给的位置（目标那张
  createsprite 的 `ANIM_TARGET` 原点 ✓），所以 `init_offsets()` 不用覆盖（裸 argv 就是对的）；
* 下落：`y2 = data[2] >> 8`，**然后**才 `data[2] += data[1]`（args[3]，s16 子像素速度）——
  顺序重要（写 y2 用的是加之前的累加器），负速度靠 s16 的算术右移向下取整；
* 波动：`x2 = Sin(data[5], data[3])`（args[4] 是振幅，`data[5]` 是 0..255 的角度），
  之后 `data[5] = (data[5] + args[5]) & 0xFF`；振幅在**敌方攻击方**时取负
  （`GetBattlerSide(gBattleAnimAttacker)`）；
* 寿命：`data[0] = args[2]` 逐拍递减，找到 0 的那一拍 `DestroyAnimSprite`。

### 线球：`AnimStringWrap` / `_Step`（battle_anim_bug.c:283-307）

* 位置：`SetAverageBattlerPositions(gBattleAnimTarget, 0, …)` —— 单打里就是那**一只
  battler 的中心**（`BATTLER_COORD_X`/`Y`）；x 按攻击方阵营镜像（`!= B_SIDE_PLAYER` 时
  `-= args[0]`）、`y += args[1]`，目标是我方时再 `+8`。端口渲染原点是图偏原点，
  所以 `init = (±args[0], coord_y − pic_offset_y_side + args[1] + (target_is_player ? 8 : 0))`；
* 闪：`data[0]` 每三拍归零并 `invisible ^= 1`（`sprite->invisible` 不销毁、仍在 `gSprites`
  里，所以**只跳过渲染**：`MoveAnim::sprite_hidden()` + `battle.rs` 的 `continue`，
  与既有"mon 的 invisible 命令"那条通道分开）；
* 寿命：`data[1]` 数到 51 的那一拍销毁。

### 两条共同的发现：**创建帧自己就走了一拍**

真机 dump 里，粉末精灵出现的那一帧 `data[0]` 已经比 `args[2]` 少一、`data[2]` 已经
等于一个速度（`docs/regression-m874/rom_sleeppowder_probe.tsv` 的 135 号：`d0=116 d2=80`）；
String Wrap 出现的那一帧 `d0=1 d1=1`（`rom_stringshot_probe.tsv` 的 257 号）。
也就是说 `CreateSpriteAndAnimate` 的 init 之后那一次调用**确实跑到了回调**——两条
新机因此在构造时就把"创建帧那一拍"算进去（与 M872/M873 那几条由各自门控钉住的
机器不同，那几条的创建帧约定是它们自己的门控定的，本轮不动）。

## 2. 审计表前后

```
$ ./target/release/firered-app --move-anim-lifetime-audit /tmp/m874/lifetime_final.json
wrote lifetime audit: 356 moves, 364 fallback names, 16 model-dominated (>0.5)
$ cp /tmp/m874/lifetime_final.json docs/regression-m582/lifetime_audit.json
$ python3 scripts/blocking_dependencies.py --out /tmp/m874-deps.md
```

| 模板 | 覆盖帧（前）| spawns（前）| 后 |
|---|---:|---:|---|
| `gPoisonPowderParticleSpriteTemplate` | 24 | 15 | 表里已无 |
| `gStunSporeParticleSpriteTemplate` | 24 | 15 | 表里已无 |
| `gSleepPowderParticleSpriteTemplate` | 24 | 15 | 表里已无 |
| `gStringWrapSpriteTemplate` | 24 | 3 | 表里已无 |

兜底名字 **368 → 364**（正好少这四个 ✓）；`model_dominated_gt50` 不变（16）。
依赖表里再搜 `Powder|StringWrap` = 0 条 ✓。

逐招模型时长（前 → 后）：`POISON_POWDER` 103 → **195**、`STUN_SPORE` 100 → **192**、
`SLEEP_POWDER` 100 → **192**、`STRING_SHOT` 170 → **195**，四条 `model_share`
全部 **→ 0.0**（命中火花那轮的 +1 帧差也是同一回事：粒子现在按 `args[2] = 117` 帧活）。

## 3. 单测钉住了什么

| 单测（`move_anim.rs`）| 钉住的 |
|---|---|
| `powder_particles_fall_wave_and_expire` | amp64/wave64 时 x2 走 0→64→0→−64（四分之一圈）而 y2 每拍 −2 px（512/256）；负速度经 s16 右移向下取整（−2/−4/−6）；**敌方攻击方时振幅取反**；`args[2] = 6` 的粒子第 7 帧那拍销毁；位移就是裸 `args[0]/args[1]`、锚点是脚本的 `ANIM_TARGET` |
| `string_wrap_blinks_and_expires` | 位置 = 目标**中心** + `args[0]`（攻击方为我方时取正）+ `args[1]`，并换算到图偏原点；每三拍翻一次可见（第 3、6、9… 帧为隐藏）；第 51 拍销毁 |

## 4. 顺带修掉的取色 bug：`gen_move_anim_sprites.py` 按 tag 取 palette

任务点名的那个坑是真的：四个粉末 tag（poison/sleep/stun/powder）**共用同一张
`poison_powder.png`**（`gBattleAnimSpriteGfx_PoisonPowder`），但 `gBattleAnimPaletteTable`
给它们**各自的** palette（`poison_powder.pal` / `sleep_powder.pal` / `stun_spore.pal`）。
生成器原来把 palette 抄成"PNG 自带的那份"，于是三个 tag 全变洋红（第一次跑
Sleep Powder 场景时端口画出一朵**紫**云、真机是青绿的，`frames/cmp_battle_move_anim_sleeppowder.png`）。

改成：`tag -> gBattleAnimPaletteTable 的符号 -> graphics.c 的 INCBIN -> 源 .pal（JASC）`。
受影响 **20 个 tag**（`palette_fix.txt` 有全表：粉末三个、四色光墙、蓝/紫环、红心、
slash_2 …），**模板一条没变、gfx blob 逐字节相同**。四个已门控场景改完仍 **0 px**
（下面 §6），也就是说之前靠"PNG 自带 palette"蒙对的都是那些 PNG 与 .pal 恰好一致的 tag。

## 5. 新场景：试了两条，都没能上

任务说"能上 oracle 就上一条"。两条都试过，**都没加进 `SCENES`**（保持 47 个场景）：

* **Sleep Powder**（`Move_SLEEP_POWDER`，脚本干净：`loadspritegfx` + `loopsewithpan` +
  15 个粒子 + 三个 `delay`）：探针 `M857_MOVE=79 M857_TAG=10067` 的 press offset = **131**，
  粒子窗口 135 起。逐帧对比下来**粒子的生成帧与 ROM 完全一致**（4/21/53/75 ✓），
  帧 60 的 11 个粒子里 **9 个的 x2/y2 与 dump 逐值相同**（只有速度 96 的两个差 1 px ——
  那正是"创建帧少算一拍"的 bug，修掉后 11 个全同 ✓），但像素门控最好只到
  **frame 60 = 109 px**（0.28%，verdict 是 pass 但不是 0 px）。剩下的差在两三个粒子的
  **图帧**上（渲染器按 `age` 走 8 帧循环表，真机 dump 不带 `tileNum`，一时定不了案），
  所以按"新场景必须逐像素 0"的规矩不登记。
* **String Shot**（`Move_STRING_SHOT`）：探针 `M857_MOVE=81 M857_TAG=10179` 的
  press offset = **127**，第一个线球在脚本第 130 帧（`x=176 y=50` ✓ 与端口模型一致）。
  抓帧 140 的结果是 **19087 px** —— 差的全是**屏幕亮度**：脚本开头那句
  `createsprite gSimplePaletteBlendSpriteTemplate, ANIM_ATTACKER, 5, F_PAL_BG, 2, 0, 9, RGB_BLACK`
  在真机把整屏压暗（一直到结尾的反向 blend 才恢复），端口只记 `fx`、**不渲染调色板
  淡出**（`setalpha` 那条 BLDALPHA 是另一回事）。线球/蛛网精灵本身两边是一致的
  （`frames/cmp_battle_move_anim_stringshot.png` 里只剩亮度差）。这是既有缺口，
  不在本轮范围。

两条的证据（dump、report.json、对比图）都在 `docs/regression-m874/`。

## 6. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1326 passed / 0 failed / 10 ignored**（1324 + 本轮两条新单测）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_watergun` | **exit 0**（四张都 0 px；改了 20 个 tag 的 palette 之后仍然 ✓）|
| `python3 scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh`（全量）| **全绿**，27 分 58 秒（`docs/regression-m874/battery.log`）|

全量电池汇总（21 个阶段，含 47 场景 oracle、13/13 通关）：

```
阶段              结果      耗时  说明
app_tests          PASS      45s  firered-app 单测（0 failed 是硬要求）
data_tests         PASS       6s  firered-data 单测（0 failed 是硬要求）
web_check          PASS       4s  firered-web 编译检查
content            PASS      47s  内容回归（37/37）
oracle             PASS     264s  视觉 oracle：全 47 场景，严格模式
playthrough        PASS     841s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      69s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      39s  主菜单对照（no_save 报表层不门控）
field_move         PASS     287s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      21s  进化过场逐帧对照（M864 全场景）
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       0s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 27 分 58 秒
PASS: 全部阶段通过（证据在 /tmp/m874/battery/）
```

（电池那次 `app_tests` 的日志里是 **1327** passed：跑的时候 `move_anim.rs` 里还留着一个
临时的 `tmp_powder_frame60` 诊断测试，收工前删掉了 —— 收工后单独重跑是 **1326**
（见上表），删的是测试代码，release 二进制与其余阶段不受影响。）

## 7. 还欠的 / 不确定

* **Sleep Powder 的 109 px**：粒子的位置/生成帧都对上了（§5），差的是两三个粒子的
  **anim 图帧**。渲染器按 `age % 40` 走 8 帧表，真机 dump 没有 `tileNum`，需要用
  另一种口径（比如给探针加一个 `tileNum` 字段，或对 `--move-anim` 的逐帧截图做同样的
  图帧匹配）才能定案。修完就能把这条场景按 0 px 登记。
* **`gSimplePaletteBlendSpriteTemplate` 的调色板淡出不渲染**（§5 第二条）：它挡住的不止
  String Shot，任何"整屏调色板"招式的抓帧都会差在亮度上。这是 M862 那套 `PaletteFade`
  渲染的延伸（战斗屏的淡入淡出有，动画脚本里的 `BeginNormalPaletteFade` 没有）。
* 粉末的 `Sin` 波动只被单测覆盖：场景抓的那一帧（60）里 x2 的值很小（振幅 5/7 像素），
  真机帧对照到的也只是这些值；更大的振幅（FLAIL 那种）没测。
* String Wrap 的 **51 拍寿命**与三拍闪是照源码落的，真机帧只对到"创建帧那一拍已计入"
  （`d0=1 d1=1` ✓），闪的相位没有真机帧对照（§5 的亮度差挡住了）。
* `SpriteMachine::sprite_hidden()` 目前只认 `StringWrap`；M872 的
  `AnimFlashingHitSplat_Step`（`invisible ^= 1`）仍是 `Fixed { total: 13 }` 的老模型，
  没有闪 —— 记在这里，免得以后当成"String Wrap 的特例"。
