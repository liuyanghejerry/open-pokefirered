# M873 — 命中火花剩下四条按原作建模

日期：2026-09-22。范围：`crates/firered-app/src/move_anim.rs`、
`docs/regression-m582/lifetime_audit.json`（模型变了，跟着刷新）、
`docs/regression-m873/`（证据）。

起点是 M872 的 §8：火花族只做了 `AnimHitSplatBasic`
（+ `gHandleInvert…` 的转调），剩下四条还挂着兜底生命期。

## 1. 四条各自怎么落的

| 模板 | 原作 | 端口落点 |
|---|---|---|
| `gPersistHitSplatSpriteTemplate` | `AnimHitSplatPersistent`（src/battle_anim_normal.c:922-933）| `SpriteMachine::SplatAffine { timer: Some(args[4]) }` |
| `gRandomPosHitSplatSpriteTemplate` | `AnimHitSplatRandom`（:944-957）| 同机 + `jitter` + 变体走 `args[1]`/RNG |
| `gMonEdgeHitSplatSpriteTemplate` | `AnimHitSplatOnMonEdge`（:959-969）| 同机 + `init` 取 battler 的实时位移 |
| `gCrossImpactSpriteTemplate` | `AnimCrossImpact`（:971-981）| 新机 `SpriteMachine::CrossImpact`（自己的 init 位移 + `WaitAnimForDuration`）|

四条共同的骨架早就在：`RunStoredCallbackWhenAffineAnimEnds`（M872 的
`SplatAffine`：到 `affineAnimEnded` 那一拍装存好的回调、下一拍才销毁）。本轮补的是：

* **Persist**：与 Basic 完全相同的前三步（变体 `args[3]`、`args[2]` 选锚点、
  `args[0]/args[1]` 走 `SetAnimSpriteInitialXOffset` + 叠加），外加
  `data[0] = args[4]` 与存好的 `DestroyAnimSpriteAfterTimer`
  （src/battle_anim_flying.c:533-545）—— `if (sprite->data[0]-- <= 0)` 才销毁，
  于是机器多一个 `timer: Option<i32>`：换完回调之后每拍先看 `<= 0`，否则减一。
  `args[4] = 0` 时正好等于 Basic 自己的最后一拍（单测钉了 0/1/8 三个值）。
* **Random**：`args[1]` 是变体，`-1` 时用 `Random() & 3` 现抽 —— 而且原作是
  **覆写** `gBattleAnimArgs[1]`，随后 `InitSpritePosToAnim…` 的 `y += args[1]`
  用的就是这个值（所以抽出来的变体也进了 y 偏移，这点踩过一次：单测一开始按
  原始 -1 算 y，差了 4 像素）。锚点按 `args[0]`（不是别的火花模板的 `args[2]`），
  而且用的是 `InitSpritePosToAnim…(sprite, FALSE)` —— **battler 中心坐标**，
  端口里要换算成图偏原点（`coord_y() - pic_offset_y_side()`，与 Endure 那条同一
  个换算）。最后两次 RNG 抽成精灵自己的 `x2/y2`：`Random() % 48 - 24` ∈ [-24, 23]、
  `% 24 - 12` ∈ [-12, 11]（`Random()` 不返回负数，模是非负的，这两条写进了单测）。
* **OnMonEdge**：`sprite->x = mon.x + mon.x2`、`y = mon.y + mon.y2`、`x2 = args[1]`、
  `y2 = args[2]` —— 即"种在**那只 battler 精灵**当下的位置上（含它自己的位移）"，
  所以端口的 `init` 取锚点当时的 `x2/y2`（快照，之后不跟着动），`offset()` 走
  `args[1]/args[2]`。锚点由 `args[0]` 名（`GetAnimBattlerSpriteId`）——和 Random
  一样，不吃家族里 `args[2]` 那条规则，两条都加了 `anchor_override` 分支。
* **CrossImpact**：`args[2]` 选锚点、`InitSpritePosToAnim…(sprite, TRUE)` 的位移、
  `data[0] = args[3]` 交给 `WaitAnimForDuration`（端口 `Countdown` 的语义：找到 0
  的那一拍销毁）—— 但它的位移是 init 回调自己留的，`Countdown` 没有 init 槽，
  所以新开一条 `CrossImpact { left, init }`（步进与 `Countdown` 同）；模板本身没有
  `affineAnims`（`gDummySpriteAffineAnimTable`），于是它的**寿命与仿射无关**。
  另外它以前落在 `SpriteKind::Particle`（画成 mote），本轮把它归进 `HitSplat`
  （`ANIM_TAG_CROSS_IMPACT` 自己的图，sheet 里有 ✓）。

**RNG**：端口本来没有 `Random()`。`MoveAnim` 新增 `rng: u32`（`random()` =
`1103515245 * v + 24691` 取高半字，src/random.c:10-14），种子从 `turn` + 招式名
混合（固定、可复现 —— 场景重放不变）。**它不在真机的流位置上**（那要看整局历史），
所以 Random 那条只能对"形状"（范围、奇偶）保真、对不上具体像素 —— 与 M864 的
喷洒火花同理（§5 里说清楚）。

## 2. 审计表前后

```
$ ./target/release/firered-app --move-anim-lifetime-audit /tmp/m873/lifetime_after.json
wrote lifetime audit: 356 moves, 368 fallback names, 16 model-dominated (>0.5)
$ cp /tmp/m873/lifetime_after.json docs/regression-m582/lifetime_audit.json
$ python3 scripts/blocking_dependencies.py --out /tmp/m873/deps.md
```

| 模板 | 覆盖帧（前）| spawns（前）| 后 |
|---|---:|---:|---|
| `gRandomPosHitSplatSpriteTemplate` | 0 | 9 | 表里已无 |
| `gMonEdgeHitSplatSpriteTemplate` | 7 | 3 | 表里已无 |
| `gPersistHitSplatSpriteTemplate` | 0 | 2 | 表里已无 |
| `gCrossImpactSpriteTemplate` | 8 | 2 | 表里已无 |

兜底名字 **372 → 368**（正好少这四个 ✓）；`model_dominated_gt50` 不变（16）。

逐招模型时长（前 → 后，`moves[].frames`）：

| 招 | 前 | 后 | 说明 |
|---|---:|---:|---|
| `CROSS_CHOP` | 74 | 70 | CrossImpact 20 拍计数（原来吃兜底 25）；share 0.108 → **0.0** |
| `EXTREME_SPEED` | 190 | 193 | MonEdge 三条按仿射表（11 帧）＋各自 `args[1]/args[2]`；share 0.163 → 0.124 |
| `LEAF_BLADE` | 179 | 181 | CrossImpact `args[3] = 36`；share 0.0 → 0.0 |
| `LUSTER_PURGE` | 301 | 301 | Random 六条；share 0.08 → 0.047 |
| `REVENGE` | 137 | 147 | Persist 两条（仿射 11 帧 + `args[4] = 8`）；share 0.299 → 0.279 |

（`FLAIL` / `TWISTER` 的时长没变 —— 它们的 wait 不在火花上。）

## 3. 单测钉住了什么

| 单测（`move_anim.rs`）| 钉住的 |
|---|---|
| `random_pos_splat_variant_anchor_and_jitter` | 六条 splat 的抖动**全落在** `[-24, 23]` ∩ `[-12, 11]`（覆盖多个抽样）、同脚本重放**逐值一致**（确定性）、`args[1] = 2` → 第三变体（缩放 176）、`args[1] = -1` → `Random() & 3`（0..=3）、`args[0]` 选锚点、y 用**中心坐标**且偏移是抽出来的变体 |
| `mon_edge_splat_follows_the_battler` | 两次 Lunge 把攻击方锚点推开后，splat 的 `sp.x` **等于** battler 当时的 `x2`、`offset() = args[1]/args[2]`、变体取 `args[3]` |
| `persistent_splat_stays_up_for_args4` | `args[4] = 0/1/8` 时整段寿命 = 11/12/19 拍（仿射 10 + 换回调 1 + 逗留 `args[4]`）；位移与锚点同 Basic |
| `cross_impact_frames_and_placement` | `args[3] = 20` → 精灵在第 1..21 拍在册、第 22 拍（找到计数器 0 的那一拍）销毁；`args[2]` 选锚点；`kind = HitSplat`（真图不是 mote）；`affine` 为 None |

## 4. 有没有撞到已门控的场景

**没有**。把四条的使用点按"所在标签"归了一遍（`data/battle_anim_scripts.s`）：

| 模板 | 使用的招式 |
|---|---|
| Random | `Move_FLAIL`（1）、`Move_LUSTER_PURGE`（6）、`Move_TWISTER`（2）|
| MonEdge | `ExtremeSpeedContinue`（3，归 `Move_EXTREME_SPEED`）|
| CrossImpact | `Move_LEAF_BLADE`（1）、`Move_CROSS_CHOP`（1）|
| Persist | `Move_REVENGE`（2）|

七个门控场景跑的招式是 SCRATCH / GROWL / POISON_STING / WATER_GUN / JUMP_KICK /
用道具 / 进化 —— **一个都不沾**。实测：

```
$ python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_watergun --output /tmp/m873/oracle_accept
[compare] bedroom: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_sting: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_jumpkick: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_watergun: 0.0% (0px) offset=[0, 0] bbox=None -> pass
EXIT=0
```

## 5. 为什么这轮没加常驻场景

任务说"能上 oracle 更好，做不了就说明为什么"。试了两条,都不成：

* **Persist（`Move_REVENGE`）**：脚本里两条 splat 前后是
  `gRevengeSmallScratchSpriteTemplate` / `gRevengeBigScratchSpriteTemplate`
  —— 端口里都是兜底，而且前者更麻烦：脚本只给了两个参数
  （`... ANIM_ATTACKER, 2, 10, -10`），`AnimRevengeScratch` 却要读
  `gBattleAnimArgs[2]` **判断锚点**（battle_anim_fight.c:908-920）—— 读到的是上一
  个 createsprite 留下的脏值。寿命也走 `RunStoredCallbackWhenAnimEnds`（它自己的
  anim 表），不是仿射。抓帧一定红。
* **CrossImpact（`Move_CROSS_CHOP`）**：`gCrossChopHandSpriteTemplate` 两只手
  （`AnimCrossChopHand`：30 帧飞 + 11 拍 + 8 帧飞，端口兜底 25 帧就没了）＋
  `gComplexPaletteBlendSpriteTemplate`（整屏白→黑 10+10 帧，端口只记 fx 不
  渲染屏幕色）—— 火花的窗口（约脚本 49..70 帧）正好压在这段调色板轮播里。

再加一条实测上的疑点（留给下轮）：用 `tools/mgba/stinger_probe.lua` 按 tag 找这
两招的精灵时，**一个都没在册** —— REVENGE 的动画 `anim=1` 跑了 127..281（155 帧），
期间按 `ANIM_TAG_PURPLE_SCRATCH`(10245)、`ANIM_TAG_PURPLE_SWIPE`(10246)、
`ANIM_TAG_IMPACT`(10135) 三个 tag 各跑一遍，全是 0 个样本；CROSS_CHOP 按
`ANIM_TAG_CROSS_IMPACT`(10285) 同样是 0。同一套探针、同一份存档，JUMP KICK 按
`ANIM_TAG_HANDS_AND_FEET`(10143) 是正常命中的（M870 的记录），所以不是探针本身
坏了。原始 dump 留在 `docs/regression-m873/probe_*.tsv`，那一轮里 REVENGE
（脚本第 48 帧左右）的截图在 `frames/revenge_f0055.png` —— 画面里只有
`monbg` 的环在动，没有任何抓痕/冲击图。**没查到底**：怀疑这两条
招式在这个教学战里进的是另一条路（脚本与实战不一致），下轮先弄明白这个再加场景。

Random / MonEdge 那两条按设计只能"只报"：随机数流位置不同（§1 末），
和 M864 的喷洒火花同理。

## 6. 跑过的检查与结果

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1324 passed / 0 failed / 10 ignored**（1320 + 本轮四条新单测）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `cargo build -p firered-app --release` | 通过 |
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_sting,battle_move_anim_jumpkick,battle_move_anim_watergun` | **exit 0**（四张都 0 px，§4）|
| `python3 scripts/content_regression.py` | **37/37** |
| `bash scripts/battery.sh`（全量）| **全绿**，27 分 38 秒（`docs/regression-m873/battery.log`）|

全量电池汇总（21 个阶段，含 47 场景 oracle、13/13 通关）：

```
阶段              结果      耗时  说明
app_tests          PASS      48s  firered-app 单测（0 failed 是硬要求）
data_tests         PASS       2s  firered-data 单测（0 failed 是硬要求）
web_check          PASS       3s  firered-web 编译检查
content            PASS      63s  内容回归（37/37）
oracle             PASS     265s  视觉 oracle：全 47 场景，严格模式
playthrough        PASS     801s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      68s  标题屏对照（settled/settled_single_frame 是报表，不门控）
menu               PASS      40s  主菜单对照（no_save 报表层不门控）
field_move         PASS     291s  野外招式对照
level_up           PASS      10s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      21s  进化过场逐帧对照（M864 全场景）
coverage           PASS       1s  语料覆盖核对（verify_script_coverage.py）
coverage_calibrate PASS       7s  语料覆盖核对 --calibrate（注入缺口必须被检出）
story_text         PASS       0s  剧情文本核对
pokemon_data       PASS       0s  宝可梦数据核对
trainers_data      PASS       0s  训练家数据核对
field_moves_table  PASS       1s  野外招式表核对
move_anim          PASS       0s  招式动画差分自检（三层）
blocking           REPORT     0s  阻塞依赖报表（只产出，不当闸门）

总时长 27 分 38 秒
PASS: 全部阶段通过（证据在 /tmp/m873/battery/）
```

（`move_anim` 那层是 Rust↔Python 双实现、读同一份模型，火花寿命一起变，仍 PASS ✓。）

## 7. 还欠的 / 不确定

* §5 的探针疑点（REVENGE / CROSS_CHOP 找不到精灵）没查到底，加场景卡在这里。
* 火花族附近仍未建模的邻居（这些是下轮"按原作做掉"的候选）：
  `gCrossChopHandSpriteTemplate`（`AnimCrossChopHand`）、
  `gRevengeSmallScratchSpriteTemplate` / `gRevengeBigScratchSpriteTemplate`
  （`AnimRevengeScratch`，含脏参数那一条）、`gLeafBladeSpriteTemplate` 那一串
  （`AnimTask_LeafBlade` 造的）、以及 EXTREME_SPEED 的整套任务。
* Random 的 `args[1] == -1` 分支在零售脚本里**没人用**（FLAIL/LUSTER_PURGE/
  TWISTER 都给了明确变体），所以那条只被单测覆盖，没有真机帧。
* `gCrossImpactSpriteTemplate` 的单测里 `args[2]` 两种取值都测了，但真机帧
  （LEAF_BLADE/CROSS_CHOP）没抓；两条招式的抓帧窗口都被 §5 的邻居挡住。
* 端口 `random()` 的种子是"turn + 招式名"，同一场战斗里同一招的抖动固定 ——
  与真机的"每次施放都不同"不同（这是流位置问题的必然结果，不是 bug）。
